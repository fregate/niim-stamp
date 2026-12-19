use super::*;
type C = Color32;
pub const INK: C = C::from_rgb(30, 34, 49);
const BLUE: C = C::from_rgb(76, 80, 224);
const DIM: C = C::from_rgb(103, 111, 132);
const LINE: C = C::from_rgb(223, 226, 235);
const LIGHT: C = C::from_rgb(239, 240, 255);
const BG: C = C::from_rgb(244, 245, 249);
const WHITE: C = C::WHITE;
const TYPES: [&str; 4] = ["С зазором", "Чёрная метка", "Непрерывная", "Прозрачная"];
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn boxy(p: &Painter, r: Rect, rad: u8, color: C, border: C) {
    p.rect(
        r,
        rad,
        color,
        Stroke::new(1_f32, border),
        StrokeKind::Inside,
    );
}
fn font(s: f32) -> FontId {
    if s < 0. {
        FontId::new(-s, FontFamily::Name("bold".into()))
    } else {
        FontId::proportional(s)
    }
}
fn label(p: &Painter, x: f32, y: f32, s: &str, size: f32, col: C) {
    p.text(pos2(x, y), Align2::LEFT_CENTER, s, font(size), col);
}
fn centered(p: &Painter, v: Pos2, s: &str, size: f32, col: C) {
    p.text(v, Align2::CENTER_CENTER, s, font(size), col);
}
fn rule(p: &Painter, x: f32, y: f32, w: f32) {
    p.line_segment([pos2(x, y), pos2(x + w, y)], (1., LINE));
}
fn icon(p: &Painter, v: Pos2, key: &str, col: C) {
    let at = |x: i8, y: i8| v + vec2(x as f32, y as f32);
    let lines = |a: &[(i8, i8)]| {
        p.add(Shape::line(
            a.iter().map(|(x, y)| at(*x, *y)).collect(),
            Stroke::new(1.65_f32, col),
        ));
    };
    let ring = |x, y, s| {
        p.circle_stroke(at(x, y), s, (1.6, col));
    };
    match key {
        "printer" => {
            lines(&[(-5, -4), (-5, -9), (5, -9), (5, -4)]);
            lines(&[(-5, 5), (-9, 5), (-9, -4), (9, -4), (9, 5), (5, 5)]);
            lines(&[(-5, 9), (-5, 2), (5, 2), (5, 9), (-5, 9)]);
            p.circle_filled(at(5, -1), 1., col);
        }
        "folder" => {
            lines(&[(-9, 6), (-9, -7), (-3, -7), (0, -4), (8, -4), (8, -1)]);
            lines(&[(-9, 7), (-6, -1), (10, -1), (7, 7), (-9, 7)])
        }
        "paste" => {
            lines(&[(-3, -6), (-7, -6), (-7, 9), (7, 9), (7, -6), (3, -6)]);
            lines(&[(-3, -4), (-3, -8), (3, -8), (3, -4), (-3, -4)]);
            lines(&[(-3, 0), (3, 0)]);
            lines(&[(-3, 4), (1, 4)])
        }
        "bt" => lines(&[(-6, -5), (5, 5), (-1, 10), (-1, -10), (5, -5), (-6, 5)]),
        "search" => {
            ring(-2, -2, 5.8);
            lines(&[(2, 2), (8, 8)])
        }
        "plus" => {
            lines(&[(-6, 0), (6, 0)]);
            lines(&[(0, -6), (0, 6)])
        }
        "minus" => lines(&[(-6, 0), (6, 0)]),
        "down" => lines(&[(-4, -2), (0, 2), (4, -2)]),
        "save" => {
            lines(&[(0, -8), (0, 3)]);
            lines(&[(-5, -1), (0, 4), (5, -1)]);
            lines(&[(-8, 3), (-8, 8), (8, 8), (8, 3)])
        }
        "rotate" | "undo" => {
            let side = if key == "rotate" { 1. } else { -1. };
            p.add(Shape::line(
                (0..30)
                    .map(|i| {
                        let a = i as f32 * 0.18;
                        v + vec2(side * a.cos(), a.sin()) * 7.5
                    })
                    .collect(),
                (1.7, col),
            ));
            if side > 0. {
                lines(&[(5, -10), (6, -4), (0, -4)])
            } else {
                lines(&[(-5, -10), (-6, -4), (0, -4)])
            }
        }
        "flip" => {
            lines(&[(-3, -6), (-9, 6), (-3, 6), (-3, -6)]);
            lines(&[(3, -6), (9, 6), (3, 6), (3, -6)]);
            p.line_segment([at(0, -9), at(0, 9)], (1., col));
        }
        "invert" => {
            ring(0, 0, 8.);
            p.add(Shape::convex_polygon(
                (0..19)
                    .map(|k| v + Vec2::angled(k as f32 * std::f32::consts::PI / 18. - 1.57) * 8.)
                    .collect(),
                col,
                Stroke::NONE,
            ));
        }
        "pen" => lines(&[(-8, 8), (-7, 3), (5, -9), (9, -5), (-3, 7), (-8, 8)]),
        "fit" => {
            for a in [-1, 1] {
                for b in [-1, 1] {
                    lines(&[(a * 3, b * 7), (a * 7, b * 7), (a * 7, b * 3)])
                }
            }
        }
        "check" => lines(&[(-5, 0), (-1, 4), (6, -4)]),
        "plug" => {
            lines(&[(-5, -8), (-5, -3), (5, -3), (5, -8)]);
            lines(&[(-8, -3), (8, -3)]);
            lines(&[(-6, -3), (-5, 3), (0, 6), (5, 3), (6, -3)]);
            lines(&[(0, 6), (0, 10)])
        }
        _ => (),
    }
}
fn hit(ui: &Ui, r: Rect) -> Response {
    ui.interact(
        r,
        ui.id().with((r.min.x as i32, r.min.y as i32)),
        Sense::click(),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}
fn btn(ui: &Ui, r: Rect, key: &str, title: &str, style: u8) -> Response {
    let resp = hit(ui, r);
    let p = ui.painter();
    let over = resp.hovered();
    let (bg, fg, br) = match style {
        1 => (
            if over { C::from_rgb(60, 63, 194) } else { BLUE },
            WHITE,
            C::TRANSPARENT,
        ),
        2 => (LIGHT, BLUE, C::TRANSPARENT),
        3 => (if over { BG } else { WHITE }, INK, LINE),
        _ => (
            if over { LIGHT } else { C::TRANSPARENT },
            if over { BLUE } else { INK },
            C::TRANSPARENT,
        ),
    };
    boxy(p, r, 9, bg, br);
    let sz = if style == 1 { -16. } else { -14. };
    if !key.is_empty() {
        let w = if title.is_empty() {
            0.
        } else {
            p.layout_no_wrap(title.into(), font(sz), fg).size().x + 10.
        };
        icon(p, r.center() - vec2(w / 2., 0.), key, fg)
    }
    centered(
        p,
        r.center() + vec2(if key.is_empty() { 0. } else { 14. }, 0.),
        title,
        sz,
        fg,
    );
    resp
}
fn field(ui: &Ui, r: Rect, s: &str) -> bool {
    let resp = hit(ui, r);
    let p = ui.painter();
    boxy(p, r, 8, WHITE, if resp.hovered() { BLUE } else { LINE });
    label(p, r.min.x + 12., r.center().y, s, 15., INK);
    icon(p, r.right_center() - vec2(18., 0.), "down", DIM);
    resp.clicked()
}
fn stepper(ui: &Ui, r: Rect, val: &mut u32, max: u32) -> bool {
    let old = *val;
    boxy(ui.painter(), r, 8, WHITE, LINE);
    if btn(
        ui,
        rect(r.left() + 2., r.top() + 2., 29., r.height() - 4.),
        "minus",
        "",
        0,
    )
    .clicked()
    {
        *val = val.saturating_sub(1).max(1)
    }
    if btn(
        ui,
        rect(r.right() - 31., r.top() + 2., 29., r.height() - 4.),
        "plus",
        "",
        0,
    )
    .clicked()
    {
        *val = (*val + 1).min(max)
    }
    centered(ui.painter(), r.center(), &val.to_string(), -15., INK);
    old != *val
}
fn slider(ui: &Ui, x: f32, y: f32, w: f32, name: &str, val: &mut f32) -> bool {
    let r = rect(x, y + 13., w, 24.);
    let resp = ui
        .interact(r, ui.id().with(y as i32), Sense::click_and_drag())
        .on_hover_cursor(CursorIcon::PointingHand);
    let old = *val;
    if let Some(m) = resp.interact_pointer_pos() {
        *val = ((m.x - x) / w).clamp(0., 1.);
    }
    let p = ui.painter();
    label(p, x, y, name, 14., DIM);
    p.text(
        pos2(x + w, y),
        Align2::RIGHT_CENTER,
        format!("{} %", (*val * 100.).round()),
        font(-14.),
        INK,
    );
    let y = y + 25.;
    let cx = x + w * *val;
    p.rect_filled(rect(x, y - 2., w, 4.), 3, LINE);
    p.rect_filled(rect(x, y - 2., cx - x, 4.), 3, BLUE);
    p.circle_filled(pos2(cx, y), 7.5, BLUE);
    p.circle_filled(pos2(cx, y), 4.8, WHITE);
    old != *val
}
impl Desk {
    pub fn paint(&mut self, c: &Context) {
        CentralPanel::default()
            .frame(Frame::NONE.fill(WHITE))
            .show(c, |ui| {
                let w = ui.max_rect().width();
                let h = ui.max_rect().height();
                let left = if w < 1100. { 232. } else { 264. };
                let right = w - 286.;
                let p = ui.painter().clone();
                p.rect_filled(rect(0., 0., w, 68.), 0, WHITE);
                for t in [6., 0.] {
                    let center = pos2(40., 31. + t);
                    let shape = vec![
                        (-17., -6.),
                        (-4., -15.),
                        (17., -6.),
                        (17., 5.),
                        (4., 14.),
                        (-17., 5.),
                    ];
                    p.add(Shape::convex_polygon(
                        shape.iter().map(|(a, b)| center + vec2(*a, *b)).collect(),
                        if t == 0. {
                            BLUE
                        } else {
                            C::from_rgb(158, 161, 248)
                        },
                        (2., WHITE),
                    ));
                }
                p.circle_filled(pos2(32., 29.), 2.6, WHITE);
                p.line_segment([pos2(39., 32.), pos2(49., 36.)], (2.4, WHITE));
                label(&p, 68., 34., "Оттиск", -23., INK);
                p.line_segment([pos2(183., 19.), pos2(183., 49.)], (1., LINE));
                if btn(ui, rect(201., 15., 122., 38.), "folder", "Открыть", 0)
                    .on_hover_text("Открыть рисунок  ⌘O")
                    .clicked()
                {
                    unsafe { pick(0) }
                }
                if btn(ui, rect(329., 15., 125., 38.), "paste", "Вставить", 0)
                    .on_hover_text("Из буфера обмена  ⌘V")
                    .clicked()
                {
                    unsafe { paste_art() }
                }
                if self.show_install {
                    let (width, caption) = if w >= 1120. {
                        (216., "Установить в «Программы»")
                    } else {
                        (106., "Установить")
                    };
                    if btn(ui, rect(w - 434. - width, 15., width, 38.), "", caption, 2)
                        .on_hover_text("Скопировать «Оттиск» в папку «Программы» на этом Mac")
                        .clicked()
                    {
                        let result = unsafe { install_application() };
                        self.show_install = result < 0;
                        self.alert(match result {
                            1 => "«Оттиск» установлен. Теперь его можно запускать из папки «Программы».",
                            0 => "В папке «Программы» уже есть «Оттиск». Существующая копия сохранена.",
                            _ => "Не удалось скопировать приложение. Перетащите «Оттиск» из Finder в «Программы» вручную.",
                        });
                    }
                }
                if btn(ui, rect(w - 422., 15., 146., 38.), "plug", "Интеграции", 0).clicked()
                {
                    self.dialog = Popup::Plugin
                }
                let status = if self.driver.connected && self.usb.selected {
                    "Подключено · USB"
                } else if self.driver.connected {
                    "Подключено"
                } else {
                    "Подключить принтер"
                };
                if btn(
                    ui,
                    rect(w - 253., 14., 230., 40.),
                    if self.usb.selected {
                        "plug"
                    } else if self.driver.connected {
                        "bt"
                    } else {
                        "printer"
                    },
                    status,
                    2,
                )
                .clicked()
                {
                    self.dialog = Popup::Printer
                }
                self.left(ui, left, h);
                self.canvas(ui, left, right, h);
                self.settings(ui, right, h);
                rule(&p, 0., 68., w);
                for x in [left, right] {
                    p.line_segment([pos2(x, 68.), pos2(x, h)], (1., LINE));
                }
            });
        self.popup(c)
    }
    fn left(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let p = ui.painter().clone();
        let x = 19.;
        let wid = w - 2. * x;
        label(&p, x, 103., "Галерея", -20., INK);
        if btn(ui, rect(w - 54., 87., 34., 32.), "plus", "", 2)
            .on_hover_text("Добавить папку в галерею")
            .clicked()
        {
            unsafe { pick(1) }
        }
        boxy(&p, rect(x, 135., wid, 37.), 8, BG, C::TRANSPARENT);
        icon(&p, pos2(x + 18., 153.), "search", DIM);
        ui.put(
            rect(x + 36., 139., wid - 42., 29.),
            TextEdit::singleline(&mut self.search)
                .font(font(14.))
                .hint_text("Поиск")
                .frame(false)
                .vertical_align(Align::Center),
        );
        for (i, t) in ["Шаблоны", "Мои"].iter().enumerate() {
            let r = rect(x + wid / 2. * i as f32, 183., wid / 2., 40.);
            let active = (i == 1) == self.custom;
            if hit(ui, r).clicked() {
                self.custom = i == 1;
                self.search.clear()
            }
            centered(&p, r.center(), t, -14., if active { BLUE } else { DIM });
            p.rect_filled(
                rect(r.left(), 221., r.width(), if active { 2. } else { 1. }),
                1,
                if active { BLUE } else { LINE },
            );
        }
        let mut next = None;
        ui.scope_builder(
            UiBuilder::new().max_rect(rect(x - 3., 234., wid + 10., h - 312.)),
            |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let cw = (wid - 12.) / 2.;
                        let top = ui.min_rect().min;
                        let dy = (cw * 0.74 + 40.).min((h - 313.) / 4.).max(101.);
                        let mut n = 0;
                        for (i, it) in self.gallery.iter().enumerate().filter(|(_, v)| {
                            v.file.is_some() == self.custom
                                && v.name.to_lowercase().contains(&self.search.to_lowercase())
                        }) {
                            let r = Rect::from_min_size(
                                top + vec2(
                                    3. + (n % 2) as f32 * (cw + 12.),
                                    4. + (n / 2) as f32 * dy,
                                ),
                                vec2(cw, dy - 36.),
                            );
                            n += 1;
                            if !ui.is_rect_visible(r.expand(22.)) {
                                continue;
                            }
                            let resp = ui
                                .interact(r.expand2(vec2(0., 3.)), ui.id().with(i), Sense::click())
                                .on_hover_cursor(CursorIcon::PointingHand);
                            let sel = i == self.current;
                            let p = ui.painter();
                            boxy(
                                p,
                                r,
                                10,
                                if sel || resp.hovered() { LIGHT } else { BG },
                                if sel { BLUE } else { C::TRANSPARENT },
                            );
                            if sel {
                                p.rect_stroke(r, 10, (2., BLUE), StrokeKind::Inside);
                            }
                            let size = it.thumb.size_vec2();
                            let factor = ((cw - 16.) / size.x).min((r.height() - 14.) / size.y);
                            let rr = Rect::from_center_size(r.center(), size * factor);
                            p.rect_filled(rr, 3, WHITE);
                            p.image(it.thumb.id(), rr, rect(0., 0., 1., 1.), WHITE);
                            let title = if it.name.chars().count() > 13 {
                                it.name.chars().take(11).collect::<String>() + "…"
                            } else {
                                it.name.clone()
                            };
                            centered(
                                p,
                                r.center_bottom() + vec2(0., 15.),
                                &title,
                                if sel { -13. } else { 13. },
                                if sel { BLUE } else { INK },
                            );
                            if resp.clicked() {
                                next = Some(i)
                            }
                        }
                        if n == 0 {
                            ui.add_space(24.);
                            ui.label(if self.search.is_empty() {
                                "Добавьте папку с рисунками или перетащите файл в окно."
                            } else {
                                "Ничего не найдено"
                            });
                        }
                        ui.allocate_space(vec2(wid, ((n + 1) / 2) as f32 * dy));
                    });
            },
        );
        if let Some(i) = next {
            self.select(i)
        }
        rule(&p, 0., h - 73., w);
        if btn(
            ui,
            rect(x, h - 56., wid, 39.),
            "folder",
            "Перенос галереи",
            3,
        )
        .clicked()
        {
            self.dialog = Popup::Transfer
        }
    }
    fn canvas(&mut self, ui: &Ui, l: f32, r: f32, h: f32) {
        let p = ui.painter();
        let mid = (l + r) / 2.;
        p.rect_filled(rect(l, 68., r - l, h - 68.), 0, C::from_rgb(240, 242, 248));
        for x in (l as i32 + 12..r as i32 - 5).step_by(20) {
            for y in (80..h as i32 - 4).step_by(20) {
                p.circle_filled(pos2(x as f32, y as f32), 1., C::from_rgb(213, 217, 230));
            }
        }
        let center = pos2(mid, (h + 72.) / 2.);
        let ratio = self.w as f32 / self.h as f32;
        let size = (r - l - 118.).min((h - 310.) * ratio);
        let rr = Rect::from_center_size(center, vec2(size, size / ratio) * self.zoom);
        let mat = rect(l + 1., 153., r - l - 2., h - 242.);
        let q = p.with_clip_rect(mat);
        for j in (1..=16).rev() {
            q.rect_filled(
                rr.translate(vec2(0., 6.)).expand(j as f32),
                10 + j,
                C::from_black_alpha(1 + (16 - j) / 5),
            );
        }
        q.rect_filled(rr, 12, WHITE);
        if let Some(t) = &self.tex {
            q.image(t.id(), rr.shrink(1.), rect(0., 0., 1., 1.), WHITE);
        }
        let y = rr.top() - 24.;
        let x = rr.left() - 25.;
        let edge = C::from_rgb(159, 166, 187);
        for a in [-1., 1.] {
            let xx = mid + a * rr.width() / 2.;
            let yy = center.y + a * rr.height() / 2.;
            q.line_segment([pos2(xx, y - 5.), pos2(xx, y + 5.)], (1., edge));
            if rr.width() > 62. {
                q.line_segment([pos2(xx, y), pos2(mid + a * 32., y)], (1., edge));
            }
            q.line_segment([pos2(x - 5., yy), pos2(x + 5., yy)], (1., edge));
            if rr.height() > 52. {
                q.line_segment([pos2(x, yy), pos2(x, center.y + 22. * a)], (1., edge));
            }
        }
        centered(&q, pos2(mid, y), &format!("{} мм", self.w), 13., DIM);
        centered(&q, pos2(x, center.y), &format!("{} мм", self.h), 13., DIM);
        let edit = self.current < art::SAMPLES.len();
        let wide = if edit { 334. } else { 204. };
        let mut x = mid - wide / 2.;
        let bar = rect(x, 91., wide, 48.);
        boxy(p, bar, 12, WHITE, LINE);
        if edit {
            if btn(ui, rect(x + 5., 96., 122., 38.), "pen", "Изменить", 0).clicked() {
                self.dialog = Popup::Edit
            }
            x += 130.;
            p.line_segment([pos2(x, 103.), pos2(x, 127.)], (1., LINE));
        }
        for (i, (k, tip)) in [
            ("rotate", "Повернуть на 90°"),
            ("flip", "Отразить по горизонтали"),
            ("invert", "Инверсия"),
            ("undo", "Сбросить изменения"),
        ]
        .iter()
        .enumerate()
        {
            if btn(
                ui,
                rect(x + 7. + 48. * i as f32, 96., 42., 38.),
                k,
                "",
                if (i == 1 && self.flip) || (i == 2 && self.invert) {
                    2
                } else {
                    0
                },
            )
            .on_hover_text(*tip)
            .clicked()
            {
                match i {
                    0 => self.turn = (self.turn + 1) % 4,
                    1 => self.flip = !self.flip,
                    2 => self.invert = !self.invert,
                    _ => self.reset(),
                }
                self.dirty = true
            }
        }
        let y = h - 69.;
        boxy(p, rect(mid - 100., y, 200., 44.), 11, WHITE, LINE);
        if btn(ui, rect(mid - 95., y + 4., 36., 36.), "minus", "", 0).clicked() {
            self.zoom = (self.zoom - 0.1).max(0.3)
        }
        if btn(ui, rect(mid + 13., y + 4., 36., 36.), "plus", "", 0).clicked() {
            self.zoom = (self.zoom + 0.1).min(2.)
        }
        centered(
            p,
            pos2(mid - 22., y + 22.),
            &format!("{:.0} %", self.zoom * 100.),
            -14.,
            INK,
        );
        if btn(ui, rect(mid + 56., y + 4., 39., 36.), "fit", "", 0)
            .on_hover_text("Вписать в окно")
            .clicked()
        {
            self.zoom = 1.
        }
        p.line_segment(
            [pos2(mid + 52., y + 10.), pos2(mid + 52., y + 34.)],
            (1., LINE),
        );
        if !self.driver.message.is_empty() || !self.queue.is_empty() {
            let msg = if self.queue.is_empty() {
                self.driver.message.clone()
            } else {
                format!("Загрузка галереи · осталось {}", self.queue.len())
            };
            let r = Rect::from_center_size(pos2(mid, h - 97.), vec2((r - l - 24.).min(404.), 30.));
            boxy(p, r, 10, LIGHT, LINE);
            centered(p, r.center(), &msg, 13., BLUE);
        }
    }
    fn settings(&mut self, ui: &Ui, l: f32, h: f32) {
        let x = l + 21.;
        let w = 244.;
        let p = ui.painter();
        label(p, x, 103., "Настройки печати", -20., INK);
        let d = ((h - 696.) / 96.).clamp(0., 1.);
        label(p, x, 143., "Модель принтера", 14., DIM);
        if field(
            ui,
            rect(x, 159., w, 37.),
            &format!(
                "{}     ·     203 dpi",
                self.profile.name().trim_end_matches(" · 203 dpi")
            ),
        ) {
            self.dialog = Popup::Profile
        }
        let y = 219. + 9. * d;
        label(p, x, y, "Этикетка, мм", 14., DIM);
        if field(
            ui,
            rect(x, y + 15., w, 37.),
            &format!("{}  ×  {}", self.w, self.h),
        ) {
            self.dialog = Popup::Size
        }
        label(p, x, y + 73. + 9. * d, "Тип ленты", 14., DIM);
        if field(ui, rect(x, y + 88. + 9. * d, w, 37.), TYPES[self.media]) {
            self.dialog = Popup::Media
        }
        let y = y + 144. + 21. * d;
        rule(p, x, y, w);
        let mut v = self.scale;
        if slider(ui, x, y + 24. + 6. * d, w, "Размер рисунка", &mut v) {
            self.scale = v.max(0.1);
            self.dirty = true
        }
        let mut v = self.cut as f32 / 255.;
        if slider(ui, x, y + 78. + 14. * d, w, "Порог чёрного", &mut v) {
            self.cut = (255. * v) as u8;
            self.dirty = true
        }
        let y = y + 128. + 24. * d;
        label(p, x, y, "Плотность печати", 14., DIM);
        let max = if self.profile == Model::D { 3 } else { 5 };
        for i in 1..=max {
            let width = (w + 6.) / max as f32;
            let r = rect(x + (i - 1) as f32 * width, y + 14., width - 6., 33.);
            if btn(
                ui,
                r,
                "",
                &i.to_string(),
                if i == self.density { 2 } else { 3 },
            )
            .clicked()
            {
                self.density = i
            }
            if i == self.density {
                p.rect_stroke(r, 9, (1.2, BLUE), StrokeKind::Inside);
            }
        }
        let y = y + 75. + 9. * d;
        label(p, x, y, "Копии", 15., INK);
        let mut n = self.copies as u32;
        if stepper(ui, rect(x + w - 120., y - 17., 120., 35.), &mut n, 99) {
            self.copies = n as u16
        }
        rule(p, l, h - 117., 286.);
        if self.driver.busy {
            if btn(ui, rect(x, h - 100., w, 46.), "", "Отключиться", 2).clicked() {
                self.disconnect("Связь прервана вручную");
            }
        } else if btn(ui, rect(x, h - 100., w, 46.), "printer", "Печать", 1).clicked() {
            if self.driver.connected {
                self.dialog = Popup::Print
            } else {
                self.dialog = Popup::Printer
            }
        }
        if btn(ui, rect(x, h - 48., w, 39.), "save", "Сохранить PNG", 0).clicked() {
            unsafe { pick(2) }
        }
    }
    fn bluetooth_help(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Нужны права на Bluetooth").font(font(-17.)));
        if self.bluetooth_block == Some(BluetoothBlock::Restricted) {
            ui.label("На этом Mac доступ к Bluetooth ограничен. Обратитесь к администратору, чтобы разрешить его для приложения «Оттиск».");
        } else {
            ui.label("Чтобы найти принтер, включите доступ для «Оттиска» в разделе «Системные настройки» → «Конфиденциальность и безопасность» → Bluetooth.");
            let settings = Button::new(RichText::new("Открыть настройки").color(WHITE).size(15.))
                .fill(BLUE)
                .corner_radius(8.);
            if ui.add_sized([374., 38.], settings).clicked() {
                let opened = std::process::Command::new("/usr/bin/open")
                    .arg("x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Bluetooth")
                    .status()
                    .is_ok_and(|s| s.success());
                if !opened {
                    self.bluetooth_block = Some(BluetoothBlock::SettingsUnavailable);
                }
            }
            if self.bluetooth_block == Some(BluetoothBlock::SettingsUnavailable) {
                ui.label(
                    "Не удалось открыть настройки автоматически. Откройте их через меню Apple.",
                );
            }
        }
        if ui
            .add_sized([374., 36.], Button::new("Повторить поиск"))
            .clicked()
        {
            self.search_printers();
        }
    }

    fn printer_dialog(&mut self, ui: &mut Ui) {
        let locked = self.driver.connected || self.driver.busy || self.probe.is_some();
        ui.add_enabled_ui(!locked, |ui| {
            ui.horizontal(|ui| {
                for (usb, label) in [(false, "Bluetooth"), (true, "USB · Кабель")] {
                    let selected = self.usb.selected == usb;
                    let button =
                        Button::new(RichText::new(label).font(font(-14.)).color(if selected {
                            BLUE
                        } else {
                            INK
                        }))
                        .fill(if selected { LIGHT } else { BG })
                        .corner_radius(8.)
                        .stroke(Stroke::NONE);
                    if ui.add_sized([182., 36.], button).clicked() {
                        self.use_usb(usb);
                    }
                }
            });
        });
        if !self.usb.selected && self.bluetooth_block.is_some() {
            self.bluetooth_help(ui);
            return;
        }
        if !self.driver.message.is_empty() {
            ui.label(&self.driver.message);
        }
        if self.driver.connected || self.driver.busy {
            ui.label(&self.driver.name);
            if ui
                .add_sized([374., 36.], Button::new("Отключиться"))
                .clicked()
            {
                self.disconnect("");
            }
        } else if self.usb.selected {
            self.usb.refresh(false);
            ui.ctx().request_repaint_after(Duration::from_millis(500));
            if self.usb.scan_failed {
                ui.label("Не удалось получить список портов USB в macOS.");
            } else if self.usb.ports.is_empty() {
                if self.usb.printer_visible {
                    ui.label(
                        RichText::new("Устройство найдено, но порт печати недоступен").strong(),
                    );
                    ui.label("Mac видит USB-устройство принтера. Проверьте, поддерживает ли эта модель печать с компьютера по кабелю.");
                } else {
                    ui.label(RichText::new("Порт USB пока не найден").strong());
                    ui.label("Включите принтер и подключите его к Mac. Если в инструкции указан комплектный кабель, используйте его. Для печати нужна передача данных.");
                }
                ui.label(RichText::new("Список обновляется автоматически.").color(DIM));
            } else {
                ui.label("Выберите порт принтера. Если сомневаетесь, отключите кабель и посмотрите, какой порт исчезнет.");
                ScrollArea::vertical()
                    .id_salt("usb-ports")
                    .max_height(170.)
                    .show(ui, |ui| {
                        for port in self.usb.ports.clone() {
                            if ui
                                .add_sized([370., 36.], Button::new(port.label()))
                                .clicked()
                            {
                                self.choose_usb(port);
                                break;
                            }
                        }
                    });
            }
        } else {
            ui.label(
                "Включите принтер, закройте другие программы печати и выберите своё устройство.",
            );
            if self.scanning {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Идёт поиск…");
                });
            } else if ui
                .add_sized(
                    [374., 38.],
                    Button::new(RichText::new("Найти принтер").color(WHITE).size(15.))
                        .fill(BLUE)
                        .corner_radius(8.),
                )
                .clicked()
            {
                self.search_printers()
            }
            ScrollArea::vertical()
                .id_salt("ble-ports")
                .max_height(185.)
                .show(ui, |ui| {
                    for (id, name) in self.driver.devices.clone() {
                        if ui
                            .add_sized(
                                [370., 32.],
                                Button::new(format!("{}   ·   {}", name, &id[..6])),
                            )
                            .clicked()
                        {
                            self.choose_printer(id, name);
                            break;
                        }
                    }
                });
        }
        if !self.diag.log.is_empty() {
            ui.collapsing("Журнал подключения", |ui| {
                if ui.button("Скопировать журнал").clicked() {
                    ui.ctx().copy_text(self.diag.log.clone());
                }
                ScrollArea::vertical()
                    .id_salt("diagnostics")
                    .max_height(105.)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.label(&self.diag.log);
                    });
            });
        }
    }

    fn popup(&mut self, c: &Context) {
        if self.dialog == Popup::None {
            return;
        }
        let mut done = false;
        let response=Modal::new(Id::new("popup")).frame(Frame::window(&c.style()).inner_margin(22).fill(WHITE)).show(c,|ui|{
 ui.set_width(374.);ui.spacing_mut().item_spacing=vec2(8.,10.);
 let title=match self.dialog{Popup::Transfer=>"Перенос галереи",Popup::Printer=>"Подключение принтера",Popup::Edit=>"Текст на этикетке",Popup::Plugin=>"PhotoCraft и VectorCraft",Popup::Print=>"Печать этикетки",Popup::Profile=>"Профиль принтера",Popup::Size=>"Размер этикетки",Popup::Media=>"Тип ленты",_=>"Оттиск"};
 ui.horizontal(|ui|{ui.label(RichText::new(title).font(font(-20.)));ui.with_layout(Layout::right_to_left(Align::Center),|ui|{if ui.button("Закрыть").clicked(){done=true}});});ui.separator();
 let action=|ui:&mut Ui,s:&str|ui.add_sized([374.,38.],Button::new(RichText::new(s).color(WHITE).size(15.)).fill(BLUE).corner_radius(8.)).clicked();
 match self.dialog{
 Popup::Printer=>self.printer_dialog(ui),
 Popup::Profile=>{ui.label("Выберите протокол своей модели. Профиль V3 предназначен для совместимых устройств с головкой до 48 мм.");for m in [Model::B1,Model::B21,Model::D,Model::V3]{
 if ui.selectable_label(m==self.profile,m.name()).clicked(){if m==Model::D{self.w=12;self.h=40;self.turn=1;self.density=2;}else if self.profile==Model::D{self.w=48;self.h=30;self.turn=0;self.density=3}
 self.profile=m;self.dirty=true;done=true}
 }},
 Popup::Media=>{for(i,s)in TYPES.iter().enumerate(){if ui.selectable_label(self.media==i,*s).clicked(){self.media=i;done=true}}},
 Popup::Size=>{
 let max=(self.profile.head()/8)as u32;
 ui.horizontal_wrapped(|ui|{for (w,h) in [(12,30),(12,40),(30,20),(40,30),(48,30),(48,40),(48,50)]{if w<=max&&ui.button(format!("{w} × {h}")).clicked(){self.w=w;self.h=h;self.dirty=true}}});
 ui.horizontal(|ui|{ui.label("Ширина");self.dirty|=ui.add(DragValue::new(&mut self.w).range(5..=max).suffix(" мм")).changed();ui.label("Высота");self.dirty|=ui.add(DragValue::new(&mut self.h).range(5..=150).suffix(" мм")).changed();});
 if action(ui,"Готово"){done=true}
 },
 Popup::Transfer=>{
 ui.label("Выберите папку с вашими изображениями или экспортом. Для локальных материалов исходной программы можно открыть её папку данных и выбрать каталог с рисунками.");
 ui.label("Все распознанные изображения из выбранной папки и вложенных папок будут сохранены в разделе «Мои». Исходные файлы останутся на месте. Переносите только материалы, которые разрешено использовать.");
 ui.label("Облачные шаблоны и редактируемые слои не загружаются.");
 if action(ui,"Выбрать папку с экспортом"){unsafe{pick(1)}done=true}
 if ui.button("Открыть папку данных оригинала…").clicked(){unsafe{pick(3)}done=true}
 },
 Popup::Plugin=>{
 ui.label("1. Установите быстрое действие для меню «Службы» macOS.");
 ui.label("2. В редакторе скопируйте готовый рисунок. Для нескольких слоёв используйте копирование совмещённых данных.");
 ui.label("3. В меню редактора откройте «Службы» и выберите «Оттиск — печать из буфера». Проверьте макет и нажмите «Печать».");
 ui.label("Можно также вставить рисунок здесь с помощью ⌘V или перетащить PNG, SVG либо PDF. Для PDF берётся первая страница.");
 if action(ui,"Установить быстрое действие"){
 if storage::install_service().is_err(){self.alert("Не удалось открыть установщик службы.")}else{done=true}}
 },
 Popup::Edit=>{
 ui.label("Заголовок");ui.add(TextEdit::singleline(&mut self.a).char_limit(24).desired_width(368.));
 ui.label("Подпись");ui.add(TextEdit::singleline(&mut self.b).char_limit(30).desired_width(368.));
 if action(ui,"Применить"){self.src=art::sample(self.current,&self.a,&self.b);self.dirty=true;done=true}},
 Popup::Print=>{
 ui.label(format!("{}   ·   {}   ·   {} × {} мм   ·   {} шт.",self.driver.name,self.profile.name(),self.w,self.h,self.copies));
 ui.label("Проверьте модель и установленную ленту. Задание будет отправлено сразу.");
 if action(ui,"Отправить на печать"){self.driver.start(&self.output,self.profile,self.density,[1,2,3,5][self.media],self.copies);done=true}},
 _=>{ui.label(&self.info);}
 }
 });
        if done || response.should_close() {
            if self.scanning {
                unsafe { stop_radio() };
                self.scanning = false
            }
            self.dialog = Popup::None;
        }
    }
}
