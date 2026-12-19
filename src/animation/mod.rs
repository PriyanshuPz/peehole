pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

pub fn spring_out(t: f32) -> f32 {
    let overshoot = 1.15;
    let t = t - 1.0;

    1.0 + (overshoot + 1.0) * t.powi(3) + overshoot * t.powi(2)
}
