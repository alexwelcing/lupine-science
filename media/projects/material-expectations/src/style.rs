//! Palette, fonts, geometry and the small animation helpers every scene shares.
#![allow(dead_code)]

use std::fmt::Write as _;

pub const W: f32 = 1920.0;
pub const H: f32 = 1080.0;

/// The engraved illustration ("plate") of every chapter, and the caption block below it.
pub const PLATE_X: f32 = 150.0;
pub const PLATE_Y: f32 = 54.0;
pub const PLATE_W: f32 = 1620.0;
pub const PLATE_H: f32 = 792.0;
pub const CAPTION_Y: f32 = 916.0;

// Families of the fonts in media/.
pub const SERIF: &str = "IM FELL English";
pub const SERIF_SC: &str = "IM FELL English SC";
pub const DISPLAY_SC: &str = "IM FELL Great Primer SC";
pub const CANON: &str = "IM FELL French Canon";
pub const SCRIPT: &str = "Pinyon Script";
pub const BLACKLETTER: &str = "UnifrakturMaguntia";
pub const MONO: &str = "Space Mono";

// Palette: printer's ink on old paper, and the few colours the new world brings.
pub const PAPER: &str = "#efe2c6";
pub const PAPER_DARK: &str = "#d8c6a2";
pub const INK: &str = "#21180f";
pub const INK_SOFT: &str = "#4b3c2c";
pub const SEPIA: &str = "#7b5d3f";
pub const UMBER: &str = "#5b4330";
pub const NIGHT: &str = "#141a22";
pub const NIGHT_BLUE: &str = "#1f2b3a";
pub const SLATE: &str = "#3d4652";
pub const FOG: &str = "#8f8a7d";
pub const LAMP: &str = "#ffc56b";
pub const LAMP_DEEP: &str = "#e08a2c";
pub const GOLD: &str = "#d9a93b";
pub const GOLD_DEEP: &str = "#9c6b17";
pub const RED_INK: &str = "#a3221b";
/// Thallium's 535 nm emission line, as near as sRGB allows.
pub const THALLIUM: &str = "#5dff3a";
pub const LEAF: &str = "#4f8a3a";
pub const LEAF_LIGHT: &str = "#8cc263";
pub const CRYSTAL: &str = "#9fe3ff";
pub const CRYSTAL_DEEP: &str = "#3f8fc0";
pub const SOLAR: &str = "#2c3f9e";
pub const WATER: &str = "#3f7f9f";
pub const SAND: &str = "#d9b77a";
pub const BRICK: &str = "#7d4632";
pub const STONE: &str = "#b5a588";

pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smoothstep of `x` clamped to 0..1.
pub fn smooth(x: f32) -> f32 {
    let x = clamp01(x);
    x * x * (3.0 - 2.0 * x)
}

pub fn ease_out(x: f32) -> f32 {
    let x = clamp01(x);
    1.0 - (1.0 - x).powi(3)
}

pub fn ease_in(x: f32) -> f32 {
    clamp01(x).powi(3)
}

pub fn ease_in_out(x: f32) -> f32 {
    let x = clamp01(x);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

/// 0 before `start`, 1 after `start + dur`, smooth in between.
pub fn ramp(t: f32, start: f32, dur: f32) -> f32 {
    if dur <= 0.0 {
        return if t >= start { 1.0 } else { 0.0 };
    }
    smooth((t - start) / dur)
}

/// Linear 0..1 progress of `t` through `start..start + dur`.
pub fn progress(t: f32, start: f32, dur: f32) -> f32 {
    clamp01((t - start) / dur.max(1e-4))
}

/// 1 inside `a..b`, fading over `fade` seconds at both ends.
pub fn window(t: f32, a: f32, b: f32, fade: f32) -> f32 {
    ramp(t, a, fade) * (1.0 - ramp(t, b - fade, fade))
}

/// Mixes two `#rrggbb` colours.
pub fn mix(a: &str, b: &str, t: f32) -> String {
    let (ar, ag, ab) = parse_hex(a);
    let (br, bg, bb) = parse_hex(b);
    let t = clamp01(t);
    let c = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    format!("#{:02x}{:02x}{:02x}", c(ar, br), c(ag, bg), c(ab, bb))
}

fn parse_hex(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    let v = u32::from_str_radix(h, 16).unwrap_or(0);
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Deterministic pseudo random numbers (SplitMix64), so every frame draws the same world.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next_u64() % items.len() as u64) as usize]
    }
}

/// Smooth 1D value noise in -1..1, for wobble, flicker and sway.
pub fn noise(x: f32, seed: u32) -> f32 {
    let hash = |i: i32| -> f32 {
        let mut h = (i as u32).wrapping_mul(0x27d4_eb2d) ^ seed.wrapping_mul(0x1656_67b1);
        h ^= h >> 15;
        h = h.wrapping_mul(0x85eb_ca6b);
        h ^= h >> 13;
        (h & 0xffff) as f32 / 32767.5 - 1.0
    };
    let i = x.floor();
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    lerp(hash(i as i32), hash(i as i32 + 1), u)
}

/// Writes a number with at most one decimal, which keeps path strings short.
pub fn n(v: f32) -> String {
    let r = (v * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}")
    }
}

/// A closed polygon path.
pub fn poly(points: &[(f32, f32)]) -> String {
    let mut d = String::with_capacity(points.len() * 12);
    for (i, (x, y)) in points.iter().enumerate() {
        let _ = write!(d, "{}{} {}", if i == 0 { "M" } else { " L" }, n(*x), n(*y));
    }
    d.push_str(" Z");
    d
}

/// An open polyline path.
pub fn polyline(points: &[(f32, f32)]) -> String {
    let mut d = String::with_capacity(points.len() * 12);
    for (i, (x, y)) in points.iter().enumerate() {
        let _ = write!(d, "{}{} {}", if i == 0 { "M" } else { " L" }, n(*x), n(*y));
    }
    d
}

/// A smooth closed curve through `points` (Catmull-Rom splines as cubic Béziers).
pub fn blob(points: &[(f32, f32)]) -> String {
    let count = points.len();
    if count < 3 {
        return poly(points);
    }
    let p = |i: isize| points[i.rem_euclid(count as isize) as usize];
    let mut d = format!("M{} {}", n(points[0].0), n(points[0].1));
    for i in 0..count as isize {
        let (p0, p1, p2, p3) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
        let _ = write!(
            d,
            " C{} {} {} {} {} {}",
            n(c1.0),
            n(c1.1),
            n(c2.0),
            n(c2.1),
            n(p2.0),
            n(p2.1)
        );
    }
    d.push_str(" Z");
    d
}

/// A smooth open curve through `points`.
pub fn curve(points: &[(f32, f32)]) -> String {
    let count = points.len();
    if count < 3 {
        return polyline(points);
    }
    let p = |i: isize| points[i.clamp(0, count as isize - 1) as usize];
    let mut d = format!("M{} {}", n(points[0].0), n(points[0].1));
    for i in 0..(count as isize - 1) {
        let (p0, p1, p2, p3) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
        let _ = write!(
            d,
            " C{} {} {} {} {} {}",
            n(c1.0),
            n(c1.1),
            n(c2.0),
            n(c2.1),
            n(p2.0),
            n(p2.1)
        );
    }
    d
}

/// `translate(x y) scale(s)` as a transform string.
pub fn place(x: f32, y: f32, s: f32) -> String {
    format!("translate({} {}) scale({})", n(x), n(y), s)
}

/// A camera over the plate: zooms by `zoom` toward the plate point (`fx`, `fy`).
pub fn camera(zoom: f32, fx: f32, fy: f32) -> String {
    let tx = fx - fx * zoom;
    let ty = fy - fy * zoom;
    format!("translate({:.2} {:.2}) scale({:.4})", tx, ty, zoom)
}
