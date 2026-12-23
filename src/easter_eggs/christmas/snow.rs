use std::time::Duration;

use gpui::{IntoElement, Styled, canvas, fill, point, px, rgb, size};

const PARTICLE_COUNT: usize = 48;

const MIN_RADIUS: f32 = 0.8;
const MAX_RADIUS: f32 = 2.8;

const MIN_SPEED: f32 = 20.0;
const MAX_SPEED: f32 = 65.0;

const MIN_OPACITY: f32 = 0.25;
const MAX_OPACITY: f32 = 0.85;

#[derive(Debug, Clone, Copy)]
struct Snowflake {
    x: f32,
    y: f32,
    radius: f32,
    opacity: f32,
}

fn random(seed: u32) -> f32 {
    let mut value = seed.wrapping_add(0x9E3779B9);

    value = (value ^ (value >> 16)).wrapping_mul(0x85EBCA6B);

    value = (value ^ (value >> 13)).wrapping_mul(0xC2B2AE35);

    value ^= value >> 16;

    (value >> 8) as f32 / 16_777_216.0
}

fn lerp(min: f32, max: f32, value: f32) -> f32 {
    min + (max - min) * value
}

fn snowflake(index: usize, elapsed: f32, width: f32, height: f32) -> Snowflake {
    let seed = index as u32 * 16;

    let radius = lerp(MIN_RADIUS, MAX_RADIUS, random(seed + 1));

    let speed = lerp(MIN_SPEED, MAX_SPEED, random(seed + 2));

    let opacity = lerp(MIN_OPACITY, MAX_OPACITY, random(seed + 3));

    let initial_x = random(seed + 4) * width;
    let initial_y = random(seed + 5) * height;

    let sway = lerp(4.0, 18.0, random(seed + 6));
    let frequency = lerp(0.4, 1.2, random(seed + 7));
    let phase = random(seed + 8) * std::f32::consts::TAU;

    let margin = radius * 2.0;

    let x = (initial_x + (elapsed * frequency + phase).sin() * sway + margin)
        .rem_euclid(width + margin * 2.0)
        - margin;

    let y = (initial_y + elapsed * speed + margin).rem_euclid(height + margin * 2.0) - margin;

    Snowflake {
        x,
        y,
        radius,
        opacity,
    }
}

pub fn snowfall(elapsed: Duration, light_theme: bool) -> impl IntoElement {
    let elapsed = elapsed.as_secs_f32();

    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);

            if width <= 0.0 || height <= 0.0 {
                return;
            }

            let color = if light_theme {
                rgb(0x94A3B8)
            } else {
                rgb(0xFFFFFF)
            };

            for index in 0..PARTICLE_COUNT {
                let particle = snowflake(index, elapsed, width, height);

                let diameter = px(particle.radius * 2.0);

                let particle_bounds = gpui::Bounds {
                    origin: point(
                        bounds.origin.x + px(particle.x - particle.radius),
                        bounds.origin.y + px(particle.y - particle.radius),
                    ),
                    size: size(diameter, diameter),
                };

                window.paint_quad(
                    fill(particle_bounds, color.opacity(particle.opacity))
                        .corner_radii(px(particle.radius)),
                );
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}
