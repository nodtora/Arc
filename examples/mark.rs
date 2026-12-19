use image::{Rgba, RgbaImage};

fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0., 1.)) as u8)
}
fn main() {
    let mut src = RgbaImage::new(1024, 1024);
    // The two branches share a start and converge on a single destination.
    let nodes = [
        (17., 66., 6.8, [133, 171, 255]),
        (36., 29., 8.5, [168, 201, 255]),
        (63., 78., 9.2, [199, 224, 255]),
        (80., 30., 13., [255, 255, 255]),
    ];
    for (x, y, p) in src.enumerate_pixels_mut() {
        let (u, v) = (x as f32 / 10.24, y as f32 / 10.24);
        let d = ((u - 50.).abs() - 27.)
            .max(0.)
            .hypot(((v - 50.).abs() - 27.).max(0.));
        if d > 22. {
            continue;
        }
        let mut rgb = blend([46, 78, 255], [24, 44, 196], ((v - u) / 100.).max(0.));
        if d > 20.7 {
            rgb = [46, 78, 255]
        }
        for (i, j) in [(0, 1), (0, 2), (1, 3), (2, 3)] {
            let (a, b, _, l) = nodes[i];
            let (c, e, _, r) = nodes[j];
            let (dx, dy) = (c - a, e - b);
            let t = (((u - a) * dx + (v - b) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            if (u - a - t * dx).hypot(v - b - t * dy) < 2.65 {
                rgb = blend(l, r, t)
            }
        }
        for (a, b, r, col) in nodes {
            let distance = (u - a).hypot(v - b);
            if distance <= r {
                rgb = blend(col, [255, 255, 255], 0.19 * ((b - v) / r).max(0.));
            }
        }
        *p = Rgba([rgb[0], rgb[1], rgb[2], 255])
    }

    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let header = 6 + 16 * sizes.len() as u32;
    let mut payload = vec![];
    for n in sizes {
        let im = image::imageops::resize(&src, n, n, image::imageops::FilterType::Lanczos3);

        let mut png = std::io::Cursor::new(Vec::new());
        im.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let bytes = png.into_inner();
        if n == 256 {
            std::fs::write("icon.png", &bytes).unwrap();
        }
        ico.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((bytes.len() as u32).to_le_bytes());
        ico.extend((header + payload.len() as u32).to_le_bytes());
        payload.extend(bytes);
    }
    ico.extend(payload);
    std::fs::write("Arc.ico", ico).unwrap();
}
