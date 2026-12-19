mod art;
mod diagnostics;
mod interface;
mod printer;
mod storage;
mod usb;
use eframe::egui::*;
use image::{GrayImage, RgbaImage};
use printer::{Driver, Model};
use std::{
    cell::RefCell,
    collections::VecDeque,
    ffi::{c_char, CStr, CString},
    path::{Path, PathBuf},
    time::Duration,
};
const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PLUGIN: &str = "Оттиск — печать из буфера.workflow";
extern "C" {
    fn install_application() -> i32;
    fn bluetooth_bundle_ready() -> i32;
    fn scan_radio();
    fn stop_radio();
    fn release_radio();
    fn connect_radio(key: *const c_char, printer_name: i32);
    fn send_radio(p: *const u8, n: usize) -> i32;
    fn paste_art();
    fn pick(kind: i32);
    fn decode_pdf(p: *const u8, n: usize);
}
type Message = (i32, String, Vec<u8>);
thread_local! {static EVENTS:RefCell<Vec<Message>>=const{RefCell::new(Vec::new())};}
#[no_mangle]
unsafe extern "C" fn notice(k: i32, s: *const c_char, p: *const u8, n: usize) {
    let data = if n == 0 {
        vec![]
    } else {
        std::slice::from_raw_parts(p, n).to_vec()
    };
    EVENTS.with(|q| {
        q.borrow_mut()
            .push((k, CStr::from_ptr(s).to_string_lossy().to_string(), data))
    });
}
fn pdf(bytes: &[u8]) -> Option<Vec<u8>> {
    unsafe { decode_pdf(bytes.as_ptr(), bytes.len()) };
    EVENTS.with(|q| {
        let mut v = q.borrow_mut();
        let i = v.iter().position(|m| m.0 == 9)?;
        Some(v.remove(i).2)
    })
}
fn texture(c: &Context, pic: &RgbaImage) -> TextureHandle {
    c.load_texture(
        "art",
        ColorImage::from_rgba_unmultiplied([pic.width() as _, pic.height() as _], pic.as_raw()),
        TextureOptions::LINEAR,
    )
}
struct Item {
    name: String,
    thumb: TextureHandle,
    file: Option<PathBuf>,
}
#[derive(Default, PartialEq, Eq, Clone, Copy)]
enum Popup {
    #[default]
    None,
    Printer,
    Edit,
    Plugin,
    Transfer,
    Print,
    Profile,
    Size,
    Media,
    Alert,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BluetoothBlock {
    Denied,
    SettingsUnavailable,
    Restricted,
}
struct Desk {
    usb: usb::Usb,
    diag: diagnostics::Diagnostics,
    probe: Option<std::time::Instant>,
    shot: Option<PathBuf>,
    show_install: bool,
    frame: u32,
    gallery: Vec<Item>,
    current: usize,
    custom: bool,
    search: String,
    a: String,
    b: String,
    src: RgbaImage,
    output: GrayImage,
    tex: Option<TextureHandle>,
    dirty: bool,
    w: u32,
    h: u32,
    turn: u8,
    flip: bool,
    invert: bool,
    cut: u8,
    zoom: f32,
    scale: f32,
    profile: Model,
    density: u8,
    media: usize,
    copies: u16,
    dialog: Popup,
    info: String,
    driver: Driver,
    scanning: bool,
    bluetooth_block: Option<BluetoothBlock>,
    queue: VecDeque<(PathBuf, bool)>,
    failed: usize,
}
fn cached_bitmap(p: &Path) -> bool {
    use std::io::Read;
    let mut b = [0; 12];
    if !std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() <= 64 << 20) {
        return false;
    }
    if std::fs::File::open(p)
        .and_then(|mut f| f.read_exact(&mut b))
        .is_err()
    {
        return false;
    }
    b.starts_with(b"\x89PNG\r\n\x1a\n")
        || b.starts_with(&[255, 216, 255])
        || b.starts_with(b"GIF8")
        || (&b[..4] == b"RIFF" && &b[8..] == b"WEBP")
}
fn library() -> PathBuf {
    storage::data_dir().join("gallery")
}
impl Desk {
    fn new(c: &Context, shot: Option<PathBuf>, args: Vec<String>) -> Self {
        let mut fonts = FontDefinitions::default();
        for (name, file) in [("plain", "Arial"), ("bold", "Arial Bold")] {
            let data =
                std::fs::read(format!("/System/Library/Fonts/Supplemental/{file}.ttf")).unwrap();
            fonts
                .font_data
                .insert(name.into(), FontData::from_owned(data).into());
            let fam = if name == "plain" {
                FontFamily::Proportional
            } else {
                FontFamily::Name("bold".into())
            };
            fonts
                .families
                .insert(fam, vec![name.into(), "Ubuntu-Light".into()]);
        }
        c.set_fonts(fonts);
        c.set_visuals(Visuals::light());
        c.style_mut(|s| {
            s.visuals.selection.bg_fill = Color32::from_rgb(180, 188, 255);
            s.visuals.override_text_color = Some(interface::INK);
            s.spacing.interact_size.y = 30.;
            s.spacing.button_padding = vec2(12., 6.);
            s.visuals.window_corner_radius = 14.into();
        });
        let mut gallery = vec![];
        let mut src = RgbaImage::new(1, 1);
        for (i, &(name, a, b)) in art::SAMPLES.iter().enumerate() {
            let im = art::sample(i, a, b);
            gallery.push(Item {
                name: name.into(),
                thumb: texture(c, &image::imageops::thumbnail(&im, 256, 160)),
                file: None,
            });
            if i == 0 {
                src = im
            }
        }
        let mut d = Self {
            usb: usb::Usb::default(),
            diag: diagnostics::Diagnostics::new(),
            probe: None,
            shot,
            show_install: !Path::new("/Applications/Оттиск.app").exists(),
            frame: 0,
            gallery,
            current: 0,
            custom: false,
            search: String::new(),
            a: art::SAMPLES[0].1.into(),
            b: art::SAMPLES[0].2.into(),
            src,
            output: GrayImage::default(),
            tex: None,
            dirty: true,
            w: 48,
            h: 30,
            turn: 0,
            flip: false,
            invert: false,
            cut: 150,
            zoom: 1.,
            scale: 0.92,
            profile: Model::B1,
            density: 3,
            media: 0,
            copies: 1,
            dialog: Popup::None,
            info: String::new(),
            driver: Driver::default(),
            scanning: false,
            bluetooth_block: None,
            queue: VecDeque::new(),
            failed: 0,
        };
        if !cfg!(test) && d.shot.is_none() && storage::prepare().is_err() {
            d.alert("Не удалось перенести галерею. Исходные рисунки сохранены в проекте.");
        }
        if library().exists() {
            d.enqueue(library(), false)
        }
        if d.shot.is_none() {
            for a in args {
                if a == "--diagnose-printer" {
                    d.dialog = Popup::Printer;
                    d.probe = Some(std::time::Instant::now());
                    d.search_printers()
                } else if a == "--paste" {
                    unsafe { paste_art() }
                } else if !a.starts_with('-') {
                    d.enqueue(a.into(), true)
                }
            }
        }
        d
    }
    fn enqueue(&mut self, path: PathBuf, save: bool) {
        if path.is_symlink() || (save && path.starts_with(library())) {
            return;
        }
        if path.is_dir() {
            if let Ok(rd) = std::fs::read_dir(path) {
                for f in rd.flatten() {
                    let p = f.path();
                    if p.is_dir()
                        || matches!(
                            p.extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("")
                                .to_lowercase()
                                .as_str(),
                            "png"
                                | "jpg"
                                | "jpeg"
                                | "bmp"
                                | "gif"
                                | "svg"
                                | "webp"
                                | "pdf"
                                | "tif"
                                | "tiff"
                        )
                        || (save && !p.is_symlink() && cached_bitmap(&p))
                    {
                        self.enqueue(p, save)
                    }
                }
            } else {
                self.alert("Не удалось открыть папку.")
            }
        } else {
            self.queue.push_back((path, save))
        }
    }
    fn alert(&mut self, msg: &str) {
        self.info = msg.into();
        self.dialog = Popup::Alert
    }
    fn reset(&mut self) {
        self.turn = if self.profile == Model::D && self.src.width() > self.src.height() {
            1
        } else {
            0
        };
        self.flip = false;
        self.invert = false;
        self.cut = 150;
        self.zoom = 1.;
        self.scale = 0.92;
        self.dirty = true
    }
    fn select(&mut self, i: usize) {
        if let Some(path) = &self.gallery[i].file {
            if let Some(pic) = std::fs::read(path).ok().and_then(|b| art::decode(&b)) {
                self.src = pic
            } else {
                self.alert("Не удалось открыть изображение.");
                return;
            }
        } else {
            let (_, a, b) = art::SAMPLES[i];
            self.a = a.into();
            self.b = b.into();
            self.src = art::sample(i, a, b)
        }
        self.current = i;
        self.reset()
    }
    fn import(&mut self, c: &Context, pic: RgbaImage, path: PathBuf, save: bool) {
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let file = if save {
            use std::hash::{Hash, Hasher};
            let mut hash = std::collections::hash_map::DefaultHasher::new();
            pic.as_raw().hash(&mut hash);
            pic.dimensions().hash(&mut hash);
            let dir = library().join(format!("{:016x}", hash.finish()));
            let dst = dir.join(format!("{}.png", name.chars().take(64).collect::<String>()));
            if std::fs::create_dir_all(dir).is_err() || (!dst.exists() && pic.save(&dst).is_err()) {
                self.alert("Не удалось сохранить рисунок в галерее.");
                return;
            }
            dst
        } else {
            path
        };
        let i = if let Some(i) = self
            .gallery
            .iter()
            .position(|it| it.file.as_ref() == Some(&file))
        {
            i
        } else {
            let thumb = texture(
                c,
                &image::DynamicImage::ImageRgba8(pic.clone())
                    .thumbnail(256, 160)
                    .to_rgba8(),
            );
            self.gallery.push(Item {
                name,
                thumb,
                file: Some(file),
            });
            self.gallery.len() - 1
        };
        if save {
            self.current = i;
            self.src = pic;
            self.search.clear();
            self.custom = true;
            self.reset()
        }
    }
    fn search_printers(&mut self) {
        self.diag.begin();
        self.bluetooth_block = None;
        self.driver.devices.clear();
        self.driver.message.clear();
        self.scanning = true;
        unsafe { scan_radio() }
    }

    fn events(&mut self, c: &Context) {
        if !self.driver.busy && self.dialog == Popup::None {
            let (files, paste, open) = c.input(|i| {
                (
                    i.raw.dropped_files.clone(),
                    (i.key_pressed(Key::V) && i.modifiers.command)
                        || i.events.iter().any(|e| matches!(e, Event::Paste(_))),
                    i.key_pressed(Key::O) && i.modifiers.command,
                )
            });
            for f in files {
                if let Some(p) = f.path {
                    self.enqueue(p, true)
                }
            }
            if !c.wants_keyboard_input() {
                if paste {
                    unsafe { paste_art() }
                }
                if open {
                    unsafe { pick(0) }
                }
            }
        }
        let busy = self.driver.busy;
        for (k, s, b) in EVENTS.with(|q| q.take()) {
            // A disconnected manager may already have queued a final
            // notification. Keep the permission warning until a fresh scan.
            if (self.usb.selected && matches!(k,1..=5|10..=12))
                || (self.bluetooth_block.is_some() && (1..=5).contains(&k))
            {
                continue;
            }
            match k {
                10 | 11 => {
                    unsafe { release_radio() };
                    self.scanning = false;
                    self.driver.reset("Нужны права на Bluetooth");
                    self.driver.devices.clear();
                    self.bluetooth_block = Some(if k == 11 {
                        BluetoothBlock::Restricted
                    } else {
                        BluetoothBlock::Denied
                    });
                    self.dialog = Popup::Printer;
                }
                1 => {
                    if let Some((id, name)) = s.split_once('\t') {
                        self.driver.devices.push((id.into(), name.into()))
                    }
                }
                12 => {
                    self.diag.record(&s);
                    if s.starts_with("BLE:") {
                        self.driver.message = "Bluetooth подключён. Ищем канал обмена…".into();
                    }
                }
                2 => {
                    self.diag.record("Уведомления включены");
                    self.driver.ready()
                }
                3 => {
                    if self.diag.active && self.driver.busy && !self.driver.connected {
                        self.diag
                            .record(&format!("RX {:02X?}", &b[..b.len().min(64)]));
                    }
                    self.driver.input(&b)
                }
                4 => {
                    self.diag.record(&s);
                    unsafe { stop_radio() };
                    self.driver.reset(&s);
                    self.scanning = false;
                    self.dialog = Popup::Printer
                }
                5 => {
                    self.scanning = false;
                    if self.driver.devices.is_empty() {
                        self.driver.message =
                            "Устройства не найдены. Проверьте Bluetooth и повторите поиск.".into();
                    }
                }
                6 => {
                    let path = PathBuf::from(s);
                    let n = self.queue.len();
                    self.enqueue(path, true);
                    if self.queue.len() == n {
                        self.alert("В папке не найдено изображений.")
                    }
                }
                7 => {
                    if let Some(pic) = art::decode(&b) {
                        self.import(c, pic, "Из буфера".into(), true)
                    } else {
                        self.alert("В буфере нет рисунка. Скопируйте изображение или откройте PNG, SVG или PDF.")
                    }
                }
                8 => {
                    let f = PathBuf::from(s);
                    if self
                        .output
                        .save_with_format(f, image::ImageFormat::Png)
                        .is_err()
                    {
                        self.alert("Не удалось записать PNG.")
                    }
                }
                _ => {}
            }
        }
        if let Some((path, save)) = self
            .queue
            .pop_front_if(|_| self.dialog == Popup::None && !self.driver.busy)
        {
            if let Some(pic) = std::fs::metadata(&path)
                .ok()
                .filter(|m| m.len() <= 64 << 20)
                .and_then(|_| std::fs::read(&path).ok())
                .and_then(|b| art::decode(&b))
            {
                self.import(c, pic, path, save)
            } else if save {
                self.failed += 1
            }
            if self.queue.is_empty() && self.failed > 0 {
                self.alert(&format!(
                    "Не удалось прочитать файлов: {}. Проверьте формат и размер до 64 МБ.",
                    self.failed
                ));
                self.failed = 0;
            }
            c.request_repaint();
        }

        if let Some(link) = &mut self.usb.link {
            let mut buf = [0; 512];
            match link.receive(&mut buf) {
                Ok(0) => (),
                Ok(n) => {
                    if self.diag.active {
                        self.diag.record(&format!("RX {:02X?}", &buf[..n.min(64)]));
                    }
                    self.driver.input(&buf[..n]);
                }
                Err(e) => {
                    self.usb_error(e);
                    return;
                }
            }
        }
        let diag = &mut self.diag;
        let mut usb_error = None;
        self.driver.tick(|p| {
            let sent = if self.usb.selected {
                let Some(link) = &mut self.usb.link else {
                    return false;
                };
                match link.send(p) {
                    Ok(sent) => sent,
                    Err(e) => {
                        usb_error = Some(e);
                        false
                    }
                }
            } else {
                unsafe { send_radio(p.as_ptr(), p.len()) != 0 }
            };
            if sent && diag.active && p.len() <= 9 && matches!(p[2], 0x55 | 0xc1 | 0x40 | 0xdc) {
                diag.record(&format!("TX {:02X?}", p))
            }
            sent
        });
        if let Some(error) = usb_error {
            self.usb_error(error);
            return;
        }
        if busy && !self.driver.busy {
            self.diag.record(&self.driver.message);
            self.diag.active = false;
            if self.driver.connected {
                self.dialog = Popup::None
            } else {
                if self.usb.selected {
                    self.usb.link = None
                } else {
                    unsafe { stop_radio() }
                };
                self.dialog = Popup::Printer
            }
        }
        if self.driver.busy || self.scanning {
            c.request_repaint_after(Duration::from_millis(10))
        } else if self.driver.connected {
            c.request_repaint_after(Duration::from_millis(250))
        }
    }
    fn refresh(&mut self, c: &Context) {
        if !self.dirty {
            return;
        }
        let w = ((self.w as f32 * 203. / 25.4).round() as u32).div_ceil(8) * 8;
        let h = (self.h as f32 * 203. / 25.4).round() as u32;
        self.output = art::mono(
            &self.src,
            w,
            h,
            self.turn,
            self.flip,
            self.invert,
            self.cut,
            self.scale,
        );
        self.tex = Some(c.load_texture(
            "preview",
            ColorImage::from_gray([w as _, h as _], self.output.as_raw()),
            TextureOptions::NEAREST,
        ));
        self.dirty = false
    }
}
impl eframe::App for Desk {
    fn update(&mut self, c: &Context, _: &mut eframe::Frame) {
        self.events(c);
        self.advance_probe(c);
        self.refresh(c);
        self.paint(c);
        if self.dirty {
            c.request_repaint()
        }
        if let Some(path) = &self.shot {
            self.frame += 1;
            c.request_repaint();
            if self.frame == 120 || self.frame % 240 == 0 {
                c.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
            }
            c.input(|i| {
                for e in &i.events {
                    if let Event::Screenshot { image, .. } = e {
                        let data: Vec<u8> =
                            image.pixels.iter().flat_map(|p| p.to_array()).collect();
                        image::save_buffer(
                            path,
                            &data,
                            image.width() as _,
                            image.height() as _,
                            image::ColorType::Rgba8,
                        )
                        .unwrap();
                        std::process::exit(0);
                    }
                }
            });
        }
    }
}
// Craft Anything runs the Cargo binary directly. LaunchServices must launch
// the signed app so macOS can attribute Bluetooth permission to Оттиск.
fn launch_app(args: &[String], shot: Option<&Path>) -> std::io::Result<()> {
    let mut launch = std::process::Command::new("/usr/bin/open");
    launch.args(["-n", "-W"]);
    if shot.is_some() || args.iter().any(|a| a == "--diagnose-printer") {
        launch.arg("-g");
    }
    launch.arg(Path::new(ROOT).join("Оттиск.app")).arg("--args");
    if let Some(path) = shot {
        launch.arg("--screenshot").arg(std::path::absolute(path)?);
    } else {
        for arg in args {
            if arg.starts_with('-') {
                launch.arg(arg);
            } else {
                launch.arg(std::path::absolute(arg)?);
            }
        }
    }
    if !launch.status()?.success() {
        return Err(std::io::Error::other("Не удалось открыть «Оттиск»"));
    }
    Ok(())
}
fn main() -> eframe::Result {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let shot = args
        .iter()
        .position(|s| s == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);
    let bundled = std::env::current_exe().is_ok_and(|p| p.ends_with("Contents/MacOS/labeldesk"));
    if bundled && args == ["--paste"] && storage::forward_old_action() {
        return Ok(());
    }
    if !bundled {
        match launch_app(&args, shot.as_deref()) {
            Ok(()) => return Ok(()),
            Err(error) => eprintln!("{error}"),
        }
    }
    let ready = unsafe { bluetooth_bundle_ready() } != 0;
    if (shot.is_some() || args.iter().any(|a| a == "--diagnose-printer")) && !ready {
        // A screenshot check must exercise the same signed bundle as a normal launch.
        eprintln!("Не удалось проверить описание доступа к Bluetooth в приложении.");
        std::process::exit(1);
    }
    if shot.is_some() {
        args.clear()
    }
    let mut options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1216., 792.])
            .with_min_inner_size([1000., 696.]),
        ..Default::default()
    };
    if shot.is_some() {
        options.viewport = options.viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            options.viewport = options
                .viewport
                .with_window_level(WindowLevel::AlwaysOnBottom);
        }
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            options.event_loop_builder = Some(Box::new(|b| {
                b.with_activate_ignoring_other_apps(false);
            }));
        }
    }
    eframe::run_native(
        "Оттиск",
        options,
        Box::new(move |cc| {
            let mut desk = Desk::new(&cc.egui_ctx, shot, args);
            if !ready {
                desk.alert("Не удалось открыть «Оттиск» с поддержкой Bluetooth. Можно подключить принтер по USB или сохранить этикетку в PNG.");
            }
            Ok(Box::new(desk))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standalone_search_reports_error_without_accessing_bluetooth() {
        assert_eq!(unsafe { bluetooth_bundle_ready() }, 0);
        unsafe { scan_radio() };
        let events = EVENTS.with(|q| q.take());
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].0, 4);
        assert!(events[0].1.contains("Bluetooth"));
    }
    #[test]
    fn permission_errors_stop_search_and_keep_the_label_editable() {
        let ctx = Context::default();
        let mut desk = Desk::new(&ctx, None, vec![]);
        let render = |desk: &mut Desk| {
            let _ = ctx.run(RawInput::default(), |ctx| {
                desk.events(ctx);
                desk.refresh(ctx);
                desk.paint(ctx);
            });
        };
        render(&mut desk);
        let before = desk.output.clone();
        for (code, block) in [
            (10, BluetoothBlock::Denied),
            (11, BluetoothBlock::Restricted),
        ] {
            desk.driver.devices.push(("test".into(), "printer".into()));
            if code == 11 {
                desk.driver.connect("printer".into());
            } else {
                desk.scanning = true;
            }
            EVENTS.with(|q| {
                let mut events = q.borrow_mut();
                events.push((code, String::new(), vec![]));
                events.push((5, String::new(), vec![]));
            });
            render(&mut desk);
            assert!(desk.dialog == Popup::Printer);
            assert_eq!(desk.bluetooth_block, Some(block));
            assert_eq!(desk.driver.message, "Нужны права на Bluetooth");
            assert!(!desk.scanning && !desk.driver.busy && !desk.driver.connected);
            assert!(desk.driver.devices.is_empty());
            assert_eq!(desk.output, before);
            // The test executable has no app bundle, so retry safely takes
            // the configuration-error path without asking for real access.
            desk.search_printers();
            assert_eq!(desk.bluetooth_block, None);
            assert!(desk.scanning);
            render(&mut desk);
            assert!(!desk.scanning);
        }
        desk.dialog = Popup::None;
        desk.invert = true;
        desk.dirty = true;
        render(&mut desk);
        assert_ne!(desk.output, before);
    }
    #[test]
    fn svg_to_paper() {
        let pic=art::decode(br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="50" height="100"/></svg>"#).unwrap();
        let output = art::mono(&pic, 96, 96, 0, false, false, 150, 1.);
        assert_eq!(output[(12, 45)][0], 0);
        assert_eq!(output[(81, 45)][0], 255);
        let rotated = art::mono(&pic, 96, 96, 1, false, true, 150, 1.);
        assert_eq!(rotated[(40, 12)][0], 255);
        assert_eq!(rotated[(40, 81)][0], 0);
    }
    #[test]
    fn gallery_and_dialogs() {
        let ctx = Context::default();
        let mut d = Desk::new(&ctx, None, vec![]);
        let tick = |d: &mut Desk, events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1216., 792.))),
                events,
                ..Default::default()
            };
            let output = ctx.run(input, |c| {
                d.events(c);
                d.refresh(c);
                d.paint(c);
            });
            assert!(output.shapes.len() > 100);
        };
        tick(&mut d, vec![]);
        let old = d.output.clone();
        assert!(old.as_raw().contains(&0));
        let click = |d: &mut Desk, pos: Pos2| {
            tick(d, vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                tick(
                    d,
                    vec![Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    }],
                );
            }
            tick(d, vec![]);
        };
        click(&mut d, pos2(182., 267.));
        assert_eq!(d.current, 1);
        assert_ne!(old, d.output);
        click(&mut d, pos2(588., 115.));
        assert_eq!(d.turn, 1);
        click(&mut d, pos2(1096., 708.));
        assert!(d.dialog == Popup::Printer);
        d.bluetooth_block = Some(BluetoothBlock::Denied);
        d.use_usb(true);
        tick(&mut d, vec![]);
        assert!(d.usb.selected && d.usb.link.is_none() && !d.scanning);
        d.use_usb(false);
        tick(&mut d, vec![]);
        assert_eq!(d.bluetooth_block, Some(BluetoothBlock::Denied));
        d.dialog = Popup::None;
        for modal in [
            Popup::Edit,
            Popup::Plugin,
            Popup::Profile,
            Popup::Transfer,
            Popup::Size,
            Popup::Media,
            Popup::Print,
        ] {
            d.dialog = modal;
            tick(&mut d, vec![]);
        }
    }
}
