// Render the two labels from the window header at each Finder resolution.
use resvg::{tiny_skia, usvg};
fn main() {
    let mut icon = b"icns0000".to_vec();
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024">
    <defs>
      <linearGradient id="base" x2="0.35" y2="1"><stop stop-color="#808aff"/><stop offset="1" stop-color="#3b38be"/></linearGradient>
      <linearGradient id="paper" x2="0.4" y2="1"><stop stop-color="white"/><stop offset="1" stop-color="#e1e9ff"/></linearGradient>
    </defs>
    <rect x="98" y="106" width="828" height="828" rx="188" fill="#222554" opacity=".18"/>
    <rect x="100" y="100" width="824" height="824" rx="186" fill="url(#base)"/>
    <g stroke-linejoin="round" stroke-width="54">
      <path d="M259 505 463 365 765 505V618L560 758 259 618Z" fill="#a5bbff" stroke="#a5bbff"/>
      <path d="M259 394 463 254 765 394V507L560 647 259 507Z" fill="url(#paper)" stroke="#fff"/>
    </g>
    <circle cx="392" cy="413" r="44" fill="#5354d9"/>
    <path d="M516 471 655 535" stroke="#5354d9" stroke-width="42" stroke-linecap="round"/>
    </svg>"##;
    let tree = usvg::Tree::from_str(svg, &Default::default()).unwrap();
    for (tag, n) in [
        ("icp4", 16),
        ("icp5", 32),
        ("ic07", 128),
        ("ic08", 256),
        ("ic09", 512),
        ("ic11", 32),
        ("ic12", 64),
        ("ic13", 256),
        ("ic14", 512),
        ("ic10", 1024),
    ] {
        let mut map = tiny_skia::Pixmap::new(n, n).unwrap();
        let factor = n as f32 / 1024.;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(factor, factor),
            &mut map.as_mut(),
        );
        let png = map.encode_png().unwrap();
        icon.extend_from_slice(tag.as_bytes());
        icon.extend_from_slice(&(8 + png.len() as u32).to_be_bytes());
        icon.extend_from_slice(&png);
    }
    let size = icon.len() as u32;
    icon[4..8].copy_from_slice(&size.to_be_bytes());
    std::fs::write("AppIcon.icns", icon).unwrap();
}
