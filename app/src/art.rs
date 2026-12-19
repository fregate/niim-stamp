use image::{imageops::*, GrayImage, RgbaImage};
use resvg::{tiny_skia, usvg};
use std::sync::OnceLock;
pub const SAMPLES: [(&str, &str, &str); 8] = [
    ("Кофе", "ЭФИОПИЯ", "АРАБИКА  •  250 Г"),
    ("Чай", "ЗЕЛЁНЫЙ ЧАЙ", "ЖАСМИН  •  100 Г"),
    ("Мёд", "МЁД", "ЦВЕТОЧНЫЙ"),
    ("Посылка", "ХРУПКОЕ", "НЕ БРОСАТЬ"),
    ("Подарок", "Спасибо!", "СДЕЛАНО С ЛЮБОВЬЮ"),
    ("Растения", "БАЗИЛИК", "ЗЕЛЁНЫЙ"),
    ("Хранение", "АРХИВ", "ДОКУМЕНТЫ"),
    ("Космос", "ОРИОН", "ЗВЁЗДНАЯ СЕРИЯ"),
];
pub fn svg(bytes: &[u8], limit: f32) -> Option<RgbaImage> {
    static OPT: OnceLock<usvg::Options> = OnceLock::new();
    let opt = OPT.get_or_init(|| {
        let mut o = usvg::Options::default();
        let db = o.fontdb_mut();
        for name in [
            "Georgia",
            "Georgia Bold",
            "Georgia Italic",
            "Arial",
            "Arial Bold",
        ] {
            let _ = db.load_font_file(format!("/System/Library/Fonts/Supplemental/{name}.ttf"));
        }
        db.set_sans_serif_family("Arial");
        db.set_serif_family("Georgia");
        o.font_family = "Arial".into();
        o.image_href_resolver.resolve_string = Box::new(|_, _| None);
        o
    });
    let tree = usvg::Tree::from_data(bytes, opt).ok()?;
    let sz = tree.size();
    let k = limit / sz.width().max(sz.height());
    let mut map = tiny_skia::Pixmap::new(
        (sz.width() * k).ceil() as u32,
        (sz.height() * k).ceil() as u32,
    )?;
    map.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(k, k),
        &mut map.as_mut(),
    );
    RgbaImage::from_raw(map.width(), map.height(), map.take())
}
fn mountain() -> String {
    let mut s = String::from(
        r#"<g fill="black" stroke="black" stroke-linejoin="round"><circle cx="318" cy="170" r="44"/>"#,
    );
    for i in -19..=19 {
        let a = i as f64 * 0.078;
        let d = if i % 2 == 0 { 106. } else { 91. };
        s += &format!(
            r#"<path stroke-width="2.6" d="M{} {}L{} {}"/>"#,
            318. + a.sin() * 54.,
            170. - a.cos() * 54.,
            318. + a.sin() * d,
            170. - a.cos() * d
        );
    }
    s += r#"<path fill="white" stroke-width="5" d="M80 240L160 186 194 198 263 121 292 147 304 145 351 187 413 136 431 160 441 158 502 211 552 240Z"/>
 <path d="M81 240L161 185 147 210 184 197 130 240ZM263 121L194 198 133 240H177L231 185 218 210 255 163 246 189 269 153 300 181 282 151 298 155ZM413 136L352 187 280 240H320L389 188 370 216 410 168 406 193 420 166 457 188 431 160Z"/>
 <path fill="white" stroke-width="4" d="M135 240Q275 178 357 215Q434 171 546 239Z"/>
 <path d="M134 240Q244 194 357 215L245 219 301 227 215 240ZM310 240L426 200 392 222 530 240Z"/>"#;
    for i in 0..15 {
        let x = 189 + i * 11;
        let y = 213 - (i * 5) % 27;
        s += &format!(r#"<path d="M{x} {y}l24 -24" stroke-width="2"/>"#)
    }
    for i in 0..24 {
        let x = 70 + i * 21;
        let t = (i as f32 - 11.5).abs();
        let h = if t < 5. {
            12.
        } else {
            t * 7. + (i * 17 % 51) as f32
        };
        s += &format!(
            r#"<path transform="translate({x} 244) scale({})" d="M-19 0L-8 -21 -16 -18 -6 -42 -13 -39 -4 -65 -9 -60 0 -99 9 -60 4 -65 13 -39 6 -42 16 -18 8 -21 19 0Z"/>"#,
            h / 100.
        );
    }
    s += r#"<path stroke-width="6" d="M62 243H538"/><path d="M147 133q12 -3 21 5q6 -13 21 -13l-21 20Z M467 114q10 -4 17 2q6 -11 18 -10l-18 17Z"/></g>"#;
    s
}
fn sprig() -> String {
    let mut s = String::from(
        r#"<path d="M300 236Q312 123 280 60" fill="none" stroke="black" stroke-width="6"/>"#,
    );
    for i in 0..3 {
        for j in [-1, 1] {
            s += &format!(
                r#"<g transform="translate({} {}) scale({j} 1) rotate({})"><path d="M0 0Q15 -76 125 -43Q95 18 0 0Z"/><path stroke="white" stroke-width="3" d="M4 -2Q57 -30 103 -38" fill="none"/></g>"#,
                301 - i * i * 3,
                223 - i * 54,
                -i * 14
            )
        }
    }
    s
}
fn drawing(i: usize) -> String {
    match i{
 0=>mountain(),1=>sprig(),
 2=>r#"<g stroke="black" stroke-width="7" fill="none"><path d="M283 142C137 173 189 32 251 91ZM317 142C463 173 411 32 349 91Z"/><path d="M283 116L258 69M317 116L342 69"/><ellipse cx="300" cy="169" rx="50" ry="64" fill="black"/><path stroke="white" stroke-width="15" d="M251 150Q300 163 349 150M251 186Q300 199 349 186"/><path d="M95 160l26 -15 26 15v30l-26 15 -26 -15Z M453 160l26 -15 26 15v30l-26 15 -26 -15Z"/></g>"#.into(),
 3=>r#"<path d="M227 53H373L356 150Q345 179 310 184V213H361V232H239V213H290V184Q254 177 244 150Z"/><path fill="white" d="M292 50L266 113 305 105 283 166 337 84 295 91 319 51Z"/><path d="M116 230V98H88L130 49 172 98H144V230ZM456 230V98H428L470 49 512 98H484V230Z"/>"#.into(),
 4=>r#"<path d="M300 233C273 199 183 161 201 99Q231 32 300 93Q369 32 399 99C417 161 327 199 300 233Z"/><path stroke="black" stroke-width="8" d="M163 145H77M169 112L111 85M169 178L111 205M437 145H523M431 112L489 85M431 178L489 205"/>"#.into(),
 5=>r#"<path d="M241 152H359L339 234H261ZM296 145Q209 144 202 68Q302 70 296 145ZM304 141Q292 54 407 50Q394 139 304 141Z"/>"#.into(),
 6=>(0..73).map(|k|format!(r#"<rect x="{}" y="72" width="{}" height="152"/>"#,81+6*k,1+k*k%5)).collect(),
 _=>r#"<path fill-rule="evenodd" d="M300 54A93 93 0 1 1 299 54ZM300 65A82 82 0 1 1 299 65Z"/><ellipse transform="rotate(-18 300 147)" cx="300" cy="147" rx="175" ry="28" stroke="black" stroke-width="12" fill="none"/><path d="M143 55L152 82 180 89 152 98 143 124 134 98 106 89 134 82Z M455 169L462 193 488 200 462 207 455 231 448 207 422 200 448 193Z"/>"#.into()
 }
}
pub fn sample(i: usize, a: &str, b: &str) -> RgbaImage {
    let (family, style) = if i == 4 {
        ("Georgia", "italic")
    } else if [3, 6, 7].contains(&i) {
        ("Arial", "normal")
    } else {
        ("Georgia", "normal")
    };
    let (r, sw) = match i {
        2 | 4 => (155, 5),
        3 | 6 => (4, 12),
        _ => (22, 5),
    };
    let mut body = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="375"><rect x="12" y="12" width="576" height="351" rx="{r}" fill="none" stroke="black" stroke-width="{sw}"/>"#
    );
    if i % 2 == 0 {
        body += &format!(
            r#"<rect x="23" y="23" width="554" height="329" rx="{}" fill="none" stroke="black" stroke-width="2.5"/>"#,
            r - 10
        );
    }
    body += &format!(
        r#"<g transform="translate(36 -4) scale(.88 .78)">{}</g>"#,
        drawing(i)
    );
    let clean = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let size = (546 / (a.chars().count().max(1))).min(66);
    let small = (490 / b.chars().count().max(1)).min(23);
    body += &format!(
        r#"<text x="300" y="266" text-anchor="middle" font-family="{family}" font-style="{style}" letter-spacing="2" font-weight="bold" font-size="{size}">{}</text><text x="300" y="317" text-anchor="middle" font-family="Arial" font-weight="bold" font-size="{small}" letter-spacing="3">{}</text>"#,
        clean(a),
        clean(b)
    );
    if b.chars().count() < 18 && i != 2 && i != 4 {
        body += r#"<path d="M65 309H135 M465 309H535" stroke="black" stroke-width="3"/>"#
    }
    body += "</svg>";
    svg(body.as_bytes(), 1200.).unwrap()
}
pub fn decode(bytes: &[u8]) -> Option<RgbaImage> {
    if bytes.starts_with(b"%PDF") {
        return crate::pdf(bytes)
            .and_then(|b| image::load_from_memory(&b).ok().map(|x| x.to_rgba8()));
    }
    if bytes.starts_with(b"<")
        || std::str::from_utf8(bytes.get(..bytes.len().min(512))?).is_ok_and(|s| s.contains("<svg"))
    {
        return svg(bytes, 1800.);
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut lim = image::Limits::default();
    lim.max_alloc = Some(256 << 20);
    reader.limits(lim);
    let mut im = reader.decode().ok()?;
    if im.width().max(im.height()) > 2400 {
        im = im.thumbnail(2400, 2400)
    }
    Some(im.to_rgba8())
}
pub fn mono(
    src: &RgbaImage,
    w: u32,
    h: u32,
    turn: u8,
    flip: bool,
    invert: bool,
    cut: u8,
    scale: f32,
) -> GrayImage {
    let mut im = match turn % 4 {
        1 => rotate90(src),
        2 => rotate180(src),
        3 => rotate270(src),
        _ => src.clone(),
    };
    if flip {
        flip_horizontal_in_place(&mut im)
    }
    let k = (w as f32 / im.width() as f32).min(h as f32 / im.height() as f32) * scale;
    let mut opaque = GrayImage::new(im.width(), im.height());
    for (p, s) in opaque.pixels_mut().zip(im.pixels()) {
        let [r, g, b, a] = s.0.map(u32::from);
        p[0] = (255 - ((255 - (r * 299 + g * 587 + b * 114) / 1000) * a / 255)) as u8;
    }
    let small = resize(
        &opaque,
        (im.width() as f32 * k).round().max(1.) as u32,
        (im.height() as f32 * k).round().max(1.) as u32,
        FilterType::Lanczos3,
    );
    let mut out = GrayImage::from_pixel(w, h, image::Luma([255]));
    overlay(
        &mut out,
        &small,
        (w - small.width()) as i64 / 2,
        (h - small.height()) as i64 / 2,
    );
    for p in out.pixels_mut() {
        p[0] = if (p[0] < cut) ^ invert { 0 } else { 255 }
    }
    out
}
