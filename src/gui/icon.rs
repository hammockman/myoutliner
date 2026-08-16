pub fn create_app_icon() -> eframe::egui::IconData {
    let width = 128u32;
    let height = 128u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    // 3 vertically stacked dots
    let dots_y = [32.0f32, 64.0f32, 96.0f32];
    let cx = 64.0f32;
    let radius = 9.0f32;

    for y in 0..height {
        for x in 0..width {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;

            let mut min_dist = f32::MAX;
            for &cy in &dots_y {
                let dx = px - cx;
                let dy = py - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < min_dist {
                    min_dist = dist;
                }
            }

            if min_dist <= radius + 1.0 {
                let alpha = if min_dist <= radius - 0.5 {
                    1.0
                } else {
                    ((radius + 1.0 - min_dist) / 1.5).clamp(0.0, 1.0)
                };

                let idx = ((y * width + x) * 4) as usize;
                let a_byte = (alpha * 255.0) as u8;
                rgba[idx] = 18;         // Dark black R
                rgba[idx + 1] = 18;     // Dark black G
                rgba[idx + 2] = 18;     // Dark black B
                rgba[idx + 3] = a_byte; // Transparent alpha
            }
        }
    }

    // Save PNG asset to disk if possible
    if let Some(img) = image::RgbaImage::from_raw(width, height, rgba.clone()) {
        std::fs::create_dir_all("assets").ok();
        img.save("assets/icon.png").ok();
    }

    eframe::egui::IconData {
        rgba,
        width,
        height,
    }
}
