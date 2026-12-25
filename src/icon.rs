pub fn pixels() -> Vec<u8> {
    let mut rgba = vec![];
    for y in 0..64 {
        for x in 0..64 {
            let r = ((x as f32 - 31.5).powi(2) + (y as f32 - 31.5).powi(2)).sqrt();
            let c = if r >= 31. {
                [0, 0, 0, 0]
            } else if y > 11
                && y < 48
                && (x as f32 - 31.5).abs() < (y - 11) as f32 * 0.57
                && y < 49 - ((x as f32 - 31.5).abs() * 0.55) as i32
            {
                [29, 48, 82, 255]
            } else {
                [206 - y as u8, 236 - y as u8 / 2, 255, 255]
            };
            rgba.extend(c)
        }
    }
    rgba
}
