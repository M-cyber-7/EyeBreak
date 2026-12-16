pub fn pixels() -> Vec<u8> {
    let mut rgba = vec![];
    for y in -32..32i32 {
        for x in -32..32i32 {
            let d = x * x + y * y;
            let pixel = if d > 990 {
                [0, 0, 0, 0]
            } else if d < 81 || y.abs() > 15 - x * x / 34 {
                [26, 83, 68, 255]
            } else {
                [215, 246, 196, 255]
            };
            rgba.extend(pixel)
        }
    }
    rgba
}
