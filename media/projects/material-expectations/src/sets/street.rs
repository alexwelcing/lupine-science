//! The street furniture of the film's London, drawn piece by piece: brick walls laid brick
//! by brick, stone dressings, sash windows, panelled doors, painted fascias, slate roofs and
//! chimneys, cobbles and flagstones, lamps, railings, barrels and handbills, a Thames barge
//! and the warehouses of the wharf.
//!
//! Everything takes a [`Light`]: the time of day, its tint, snow on the ledges and how
//! sooty the bricks are, so one street can be drawn at dusk, at night, in snow, at sunset or
//! on a clean bright morning in 2074. Pieces are placed in plate coordinates (1620 x 792) or
//! in local coordinates under a transform. An adult stands about 170 units tall in a street
//! shot: a door is about 215 units, a brick 26 x 8.6.
#![allow(dead_code)]

use crate::scenery::{self, Fall};
use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub type P = (f32, f32);

/// A rectangle, `(x, y)` its top left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn cx(&self) -> f32 {
        self.x + self.w * 0.5
    }

    pub fn cy(&self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }
}

/// Appends a rectangle to a path string.
pub fn rect_to(d: &mut String, x: f32, y: f32, w: f32, h: f32) {
    let _ = write!(d, "M{} {}h{}v{}h{}Z", n(x), n(y), n(w), n(h), n(-w));
}

/// A rounded rectangle appended to a path.
pub fn round_rect_to(d: &mut String, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let _ = write!(
        d,
        "M{} {}h{}a{r:.1} {r:.1} 0 0 1 {r:.1} {r:.1}v{}a{r:.1} {r:.1} 0 0 1 -{r:.1} {r:.1}h{}a{r:.1} {r:.1} 0 0 1 -{r:.1} -{r:.1}v{}a{r:.1} {r:.1} 0 0 1 {r:.1} -{r:.1}Z",
        n(x + r),
        n(y),
        n(w - 2.0 * r),
        n(h - 2.0 * r),
        n(-(w - 2.0 * r)),
        n(-(h - 2.0 * r))
    );
}

/// Appends a circle to a path string.
pub fn circle_to(d: &mut String, x: f32, y: f32, r: f32) {
    let _ = write!(d, "M{} {}m-{r:.2} 0a{r:.2} {r:.2} 0 1 0 {:.2} 0a{r:.2} {r:.2} 0 1 0 -{:.2} 0", n(x), n(y), r * 2.0, r * 2.0);
}

// ------------------------------------------------------------------------------- light

/// The light a street is seen in.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// 0 deep night .. 1 broad day.
    pub day: f32,
    /// The colour everything is washed toward, and how much.
    pub tint: &'static str,
    pub tint_amount: f32,
    /// Snow lying on ledges, sills, roofs and cobbles, 0 .. 1.
    pub snow: f32,
    /// Cast shadows lean this far right per unit of height (negative: left); 0 none.
    pub sun_dx: f32,
    /// Strength of cast shadows.
    pub shadow: f32,
    /// Grime on the bricks, 0 scrubbed .. 1 a century of coal smoke.
    pub soot: f32,
}

impl Light {
    /// A colour as it looks in this light.
    pub fn paint(&self, base: &str) -> String {
        let tinted = mix(base, self.tint, self.tint_amount);
        mix(&tinted, "#0b0e15", (1.0 - self.day) * 0.66)
    }

    /// A colour that makes its own light (a lit window, a flame): barely darkened.
    pub fn bright(&self, base: &str) -> String {
        mix(base, self.tint, self.tint_amount * 0.25)
    }

    /// How strongly lamps and lit windows read: strong at night, faint by day.
    pub fn glow(&self) -> f32 {
        1.0 - 0.75 * self.day
    }
}

/// Lamplit dusk, 2042.
pub const DUSK: Light = Light { day: 0.5, tint: "#d68c5c", tint_amount: 0.16, snow: 0.0, sun_dx: 0.0, shadow: 0.0, soot: 1.0 };
/// A clear night.
pub const NIGHT: Light = Light { day: 0.2, tint: "#38557c", tint_amount: 0.34, snow: 0.0, sun_dx: 0.0, shadow: 0.0, soot: 1.0 };
/// A snowy winter night.
pub const WINTER: Light = Light { day: 0.3, tint: "#7a96ba", tint_amount: 0.38, snow: 1.0, sun_dx: 0.0, shadow: 0.0, soot: 1.0 };
/// A bright, clean morning (2074).
pub const DAY: Light = Light { day: 1.0, tint: "#fff2d4", tint_amount: 0.05, snow: 0.0, sun_dx: -0.45, shadow: 0.22, soot: 0.25 };
/// A low sun from the left throwing long shadows (Mr. Glister's evening).
pub const SUNSET: Light = Light { day: 0.8, tint: "#ee8c48", tint_amount: 0.28, snow: 0.0, sun_dx: 1.7, shadow: 0.5, soot: 1.0 };

/// Shared gradients of the street pieces. Every piece that needs one includes this; the
/// duplicates are identical, so it does not matter which one a renderer keeps.
pub fn defs() -> Svgr<'static> {
    svgr!(<defs>
        <linearGradient id="st-soot" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#16110c" stop-opacity="0.85" />
            <stop offset="1" stop-color="#16110c" stop-opacity="0" />
        </linearGradient>
        <linearGradient id="st-grime" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#1a140e" stop-opacity="0" />
            <stop offset="1" stop-color="#1a140e" stop-opacity="0.7" />
        </linearGradient>
        <linearGradient id="st-warm" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#ffe7ad" />
            <stop offset="0.6" stop-color="#f2b25c" />
            <stop offset="1" stop-color="#b9702e" />
        </linearGradient>
        <linearGradient id="st-cold" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#f2fbff" />
            <stop offset="0.6" stop-color="#b9dcf2" />
            <stop offset="1" stop-color="#6f9fc4" />
        </linearGradient>
        <linearGradient id="st-candle" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#c78a45" />
            <stop offset="0.7" stop-color="#7a4a22" />
            <stop offset="1" stop-color="#3a2312" />
        </linearGradient>
        <linearGradient id="st-sheen" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0" stop-color="#ffffff" stop-opacity="0.32" />
            <stop offset="0.5" stop-color="#ffffff" stop-opacity="0.04" />
            <stop offset="1" stop-color="#ffffff" stop-opacity="0.12" />
        </linearGradient>
        <linearGradient id="st-depth" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#000000" stop-opacity="0" />
            <stop offset="1" stop-color="#000000" stop-opacity="0.45" />
        </linearGradient>
        <linearGradient id="st-pole" x1="0" y1="0" x2="1" y2="0">
            <stop offset="0" stop-color="#ffffff" stop-opacity="0.25" />
            <stop offset="0.35" stop-color="#ffffff" stop-opacity="0" />
            <stop offset="1" stop-color="#000000" stop-opacity="0.35" />
        </linearGradient>
        <radialGradient id="st-pool">
            <stop offset="0" stop-color="#ffd58a" stop-opacity="0.55" />
            <stop offset="1" stop-color="#ffd58a" stop-opacity="0" />
        </radialGradient>
        <radialGradient id="st-pool-cold">
            <stop offset="0" stop-color="#d8efff" stop-opacity="0.5" />
            <stop offset="1" stop-color="#d8efff" stop-opacity="0" />
        </radialGradient>
    </defs>)
}

/// A soft mound of snow along a ledge from (x, y), `w` wide.
pub fn snow_ledge(x: f32, y: f32, w: f32, depth: f32, seed: u64) -> Svgr<'static> {
    if depth <= 0.05 || w < 2.0 {
        return Svgr::default();
    }
    let mut rng = Rng::new(seed);
    let mut d = format!("M{} {}", n(x - 1.0), n(y + 0.5));
    let steps = ((w / 14.0).ceil() as i32).max(2);
    for i in 1..=steps {
        let u = i as f32 / steps as f32;
        let bump = depth * (0.7 + 0.5 * rng.f());
        let _ = write!(d, " Q{} {} {} {}", n(x + w * (u - 0.5 / steps as f32)), n(y - bump), n(x + w * u + 0.5), n(y - depth * 0.35 * rng.f()));
    }
    let _ = write!(d, " L{} {} Q{} {} {} {} Z", n(x + w + 1.0), n(y + 1.5), n(x + w * 0.5), n(y + 2.5), n(x - 1.0), n(y + 1.5));
    svgr!(<path d={d} fill="#f4f7fb" stroke="#8ea3bd" stroke-width="0.8" />)
}

// ------------------------------------------------------------------------------ bricks

/// A bond of bricks: the size of a brick with its mortar joint and four tones of brick.
#[derive(Debug, Clone, Copy)]
pub struct Bricks {
    pub w: f32,
    pub h: f32,
    pub colors: [&'static str; 4],
    pub mortar: &'static str,
}

/// Yellow London stock bricks.
pub const STOCK: Bricks = Bricks { w: 26.0, h: 8.6, colors: ["#b99a6d", "#a8875b", "#c5a77d", "#93744e"], mortar: "#d2c4a3" };
/// Red brick, for warehouses and dressings.
pub const RED: Bricks = Bricks { w: 26.0, h: 8.6, colors: ["#9c513b", "#894432", "#ab6149", "#793b2b"], mortar: "#c9b99c" };
/// Dark engineering brick, for plinths and quays.
pub const DARK: Bricks = Bricks { w: 26.0, h: 8.6, colors: ["#5d524d", "#4e4542", "#695c56", "#433a37"], mortar: "#948a7c" };

impl Bricks {
    /// The same bond at another scale (for closer or farther walls).
    pub fn scaled(&self, k: f32) -> Bricks {
        Bricks { w: self.w * k, h: self.h * k, ..*self }
    }
}

/// A brick wall filling `r`, laid in stretcher bond brick by brick, with soot streaks running
/// down from the top, grime rising from the ground and the odd mended brick.
pub fn brick_wall(r: Rect, bricks: &Bricks, light: &Light, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut tones = [String::new(), String::new(), String::new(), String::new()];
    let mut spalled = String::new();
    let mut mended = String::new();
    let mut edge = String::new();
    let gap = (bricks.h * 0.13).max(0.8);
    let rows = (r.h / bricks.h).ceil() as i32 + 1;
    for row in 0..rows {
        let y1 = r.bottom() - row as f32 * bricks.h;
        let y0 = (y1 - bricks.h).max(r.y);
        if y1 <= r.y + 0.5 {
            break;
        }
        let shift = if row % 2 == 0 { 0.0 } else { bricks.w * 0.5 };
        let mut x = r.x - shift + ((seed % 7) as f32) * 0.37;
        while x < r.right() {
            let x0 = x.max(r.x);
            let x1 = (x + bricks.w).min(r.right());
            if x1 - x0 > 1.5 && y1 - y0 > 1.0 {
                let roll = rng.f();
                let (bx, by, bw, bh) = (x0 + gap * 0.5, y0 + gap * 0.5, x1 - x0 - gap, y1 - y0 - gap);
                if roll < 0.035 {
                    rect_to(&mut spalled, bx, by, bw, bh);
                } else if roll < 0.06 {
                    rect_to(&mut mended, bx, by, bw, bh);
                } else {
                    let k = (rng.next_u64() % 4) as usize;
                    rect_to(&mut tones[k], bx, by, bw, bh);
                }
                if rng.f() < 0.3 {
                    let _ = write!(edge, "M{} {}h{}", n(bx + 0.6), n(by + 0.6), n((bw - 1.2).max(0.5)));
                }
            }
            x += bricks.w;
        }
    }
    // soot runs down from the top and from ledges; grime rises from the street
    let mut streaks = String::new();
    let count = ((r.w / 55.0) as usize).max(1);
    for _ in 0..count {
        let sx = r.x + rng.f() * r.w;
        let sw = 6.0 + rng.f() * 26.0;
        let top = r.y + rng.f() * r.h * 0.25;
        let len = r.h * (0.25 + rng.f() * 0.5);
        let _ = write!(streaks, "M{} {} q{} {} {} {} h{} q{} {} {} {} Z", n(sx), n(top), n(-2.0), n(len * 0.5), n(1.0), n(len), n(sw * 0.5), n(2.0), n(-len * 0.5), n(sw * 0.5), n(-len));
    }
    let soot = light.soot;
    let c = |i: usize| light.paint(bricks.colors[i]);
    svgr!(<g>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={light.paint(bricks.mortar)} />
        <path d={tones[0].clone()} fill={c(0)} />
        <path d={tones[1].clone()} fill={c(1)} />
        <path d={tones[2].clone()} fill={c(2)} />
        <path d={tones[3].clone()} fill={c(3)} />
        <path d={spalled} fill={light.paint(&mix(bricks.colors[3], "#2a1d14", 0.45))} />
        <path d={mended} fill={light.paint(&mix(bricks.colors[0], "#e8d5b0", 0.35))} />
        <path d={edge} stroke="#fff4dc" stroke-width="0.6" opacity={0.18 * light.day + 0.04} />
        <path d={streaks} fill="url(#st-soot)" opacity={0.42 * soot} />
        <rect x={r.x} y={r.y} width={r.w} height={r.h * 0.18} fill="#1a140e" opacity={0.18 * soot} />
        <rect x={r.x} y={r.bottom() - r.h * 0.16} width={r.w} height={r.h * 0.16} fill="url(#st-grime)" opacity={0.5 * soot + 0.15} />
    </g>)
}

// ------------------------------------------------------------------------------- stone

/// A dressed stone block with a lit upper edge and a shadowed lower one.
pub fn stone_block(r: Rect, stone: &str, light: &Light) -> Svgr<'static> {
    let fill = light.paint(stone);
    svgr!(<g>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={fill} stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {}h{}", n(r.x + 1.0), n(r.y + 1.2), n(r.w - 2.0))} stroke="#fff6e2" stroke-width="1.1" opacity={0.25 + 0.25 * light.day} />
        <path d={format!("M{} {}h{}", n(r.x + 1.0), n(r.bottom() - 1.2), n(r.w - 2.0))} stroke="#1a120a" stroke-width="1.2" opacity="0.35" />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#stipple)" opacity="0.25" />
    </g>)
}

/// A flat stone lintel over an opening, with a keystone.
pub fn lintel(x: f32, y: f32, w: f32, h: f32, keystone: bool, light: &Light) -> Svgr<'static> {
    let stone = "#c9b99a";
    let key = if keystone {
        let kw = h * 0.9;
        let d = format!("M{} {} L{} {} L{} {} L{} {} Z", n(x + w * 0.5 - kw * 0.42), n(y - 3.0), n(x + w * 0.5 + kw * 0.42), n(y - 3.0), n(x + w * 0.5 + kw * 0.32), n(y + h + 1.5), n(x + w * 0.5 - kw * 0.32), n(y + h + 1.5));
        svgr!(<path d={d} fill={light.paint("#d3c4a6")} stroke={INK} stroke-width="0.9" />)
    } else {
        Svgr::default()
    };
    let joints = format!("M{} {}v{} M{} {}v{}", n(x + w * 0.26), n(y), n(h), n(x + w * 0.74), n(y), n(h));
    svgr!(<g>
        {stone_block(Rect::new(x, y, w, h), stone, light)}
        <path d={joints} stroke={INK} stroke-width="0.6" opacity="0.6" />
        {key}
        {snow_ledge(x, y, w, 5.0 * light.snow, (x * 7.0) as u64)}
    </g>)
}

/// A projecting stone sill under a window, with its drip shadow and any snow.
pub fn sill(x: f32, y: f32, w: f32, light: &Light) -> Svgr<'static> {
    let d = format!("M{} {} L{} {} L{} {} L{} {} Z", n(x - 6.0), n(y), n(x + w + 6.0), n(y), n(x + w + 8.0), n(y + 8.0), n(x - 8.0), n(y + 8.0));
    svgr!(<g>
        <rect x={x - 6.0} y={y + 8.0} width={w + 12.0} height="5" fill="#000000" opacity="0.28" />
        <path d={d} fill={light.paint("#cdbd9e")} stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {}h{}", n(x - 5.0), n(y + 1.2), n(w + 10.0))} stroke="#fff6e2" stroke-width="1" opacity={0.3 * light.day + 0.08} />
        {snow_ledge(x - 6.0, y, w + 12.0, 7.0 * light.snow, (x * 3.0 + y) as u64)}
    </g>)
}

/// Quoins: long and short stones alternating up a corner from `y1` (bottom) to `y0` (top).
pub fn quoins(x: f32, y0: f32, y1: f32, w: f32, left: bool, light: &Light) -> Svgr<'static> {
    let mut d = String::new();
    let mut y = y1;
    let mut long = true;
    let h = 26.0;
    while y - h > y0 - 1.0 {
        let ww = if long { w } else { w * 0.62 };
        let xx = if left { x } else { x + w - ww };
        rect_to(&mut d, xx, y - h, ww, h - 1.5);
        y -= h;
        long = !long;
    }
    svgr!(<g>
        <path d={d.clone()} fill={light.paint("#cfc0a1")} stroke={INK} stroke-width="0.8" />
        <path d={d} fill="url(#stipple)" opacity="0.22" />
    </g>)
}

/// A horizontal stone band (string course or cornice) from `x0` to `x1`.
pub fn string_course(x0: f32, x1: f32, y: f32, h: f32, light: &Light) -> Svgr<'static> {
    svgr!(<g>
        <rect x={x0 - 4.0} y={y + h} width={x1 - x0 + 8.0} height="4" fill="#000000" opacity="0.25" />
        <rect x={x0 - 4.0} y={y} width={x1 - x0 + 8.0} height={h} fill={light.paint("#c8b896")} stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {}h{}", n(x0 - 3.0), n(y + h * 0.35), n(x1 - x0 + 6.0))} stroke={INK} stroke-width="0.5" opacity="0.5" />
        {snow_ledge(x0 - 4.0, y, x1 - x0 + 8.0, 5.0 * light.snow, (x0 + y * 3.0) as u64)}
    </g>)
}

// ----------------------------------------------------------------------------- windows

/// What is behind a pane of glass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glow {
    /// Unlit: the glass reflects the sky.
    Dark,
    /// Warm lamplight, of this strength.
    Warm(f32),
    /// Cold white electric light.
    Cold(f32),
    /// One candle far inside.
    Candle(f32),
}

impl Glow {
    fn strength(&self) -> f32 {
        match *self {
            Glow::Dark => 0.0,
            Glow::Warm(k) | Glow::Cold(k) | Glow::Candle(k) => k,
        }
    }
}

/// A sash window's make.
#[derive(Debug, Clone, Copy)]
pub struct Sash {
    /// Panes across and down in each of the two sashes (3 x 2 is six-over-six).
    pub cols: u32,
    pub rows: u32,
    pub frame: &'static str,
    pub curtains: Option<&'static str>,
    /// A segmental brick arch over the opening instead of a stone lintel.
    pub arch: bool,
}

pub const SIX_OVER_SIX: Sash = Sash { cols: 3, rows: 2, frame: "#ece3cf", curtains: None, arch: false };

/// The glass of an opening, lit or dark, with reflections.
fn glass(r: Rect, glow: Glow, light: &Light, seed: u64, t: f32) -> Svgr<'static> {
    let k = glow.strength();
    let base = match glow {
        Glow::Dark => mix(&mix("#a9bcc6", "#4c5e6c", 0.45), "#10151d", (1.0 - light.day) * 0.8),
        _ => "#000000".to_owned(),
    };
    let fill: Svgr<'static> = match glow {
        Glow::Dark => svgr!(<g>
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={base.clone()} />
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#st-depth)" />
        </g>),
        Glow::Warm(_) => svgr!(<g>
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="#2a1a0d" />
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#st-warm)" opacity={0.35 + 0.65 * k * (0.93 + 0.07 * noise(t * 4.0, seed as u32))} />
        </g>),
        Glow::Cold(_) => svgr!(<g>
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="#141c26" />
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#st-cold)" opacity={0.3 + 0.7 * k} />
        </g>),
        Glow::Candle(_) => {
            let fl = 0.85 + 0.15 * noise(t * 7.0, seed as u32 + 3);
            svgr!(<g>
                <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="#120c07" />
                <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#st-candle)" opacity={0.5 * k * fl} />
                <circle cx={r.x + r.w * 0.62} cy={r.y + r.h * 0.66} r={r.w * 0.36} fill="url(#glow-lamp)" opacity={0.85 * k * fl} />
                <path d={format!("M{} {} q1.4 -3 0 -6 q-1.4 3 0 6 Z", n(r.x + r.w * 0.62), n(r.y + r.h * 0.68))} fill="#fff0b8" opacity={k} />
            </g>)
        }
    };
    // reflections: two soft diagonal sheens
    let mut rng = Rng::new(seed);
    let sx = r.x + r.w * rng.range(0.1, 0.5);
    let sheen = format!("M{} {} l{} 0 l{} {} l{} 0 Z", n(sx), n(r.y), n(r.w * 0.16), n(-r.h * 0.35), n(r.h), n(-r.w * 0.16));
    svgr!(<g>
        {fill}
        <path d={sheen} fill="#ffffff" opacity={0.06 + 0.1 * light.day * (1.0 - k)} />
    </g>)
}

/// Curtains drawn half back inside an opening.
fn curtains(r: Rect, color: &str, light: &Light, lit: f32) -> Svgr<'static> {
    let fill = if lit > 0.05 { light.bright(&mix(color, "#ffe0a0", 0.25 * lit)) } else { light.paint(color) };
    let side = |left: bool| {
        let (x0, dir) = if left { (r.x, 1.0) } else { (r.right(), -1.0) };
        let w = r.w * 0.26;
        let d = format!(
            "M{} {} L{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} L{} {} Z",
            n(x0), n(r.y), n(x0 + dir * w), n(r.y),
            n(x0 + dir * w * 0.8), n(r.y + r.h * 0.35), n(x0 + dir * w * 0.45), n(r.y + r.h * 0.52), n(x0 + dir * w * 0.5), n(r.y + r.h * 0.6),
            n(x0 + dir * w * 0.62), n(r.y + r.h * 0.75), n(x0 + dir * w * 0.7), n(r.bottom() - 2.0), n(x0 + dir * w * 0.72), n(r.bottom()),
            n(x0), n(r.bottom())
        );
        let folds = format!(
            "M{} {} q{} {} {} {} M{} {} q{} {} {} {}",
            n(x0 + dir * w * 0.3), n(r.y + 2.0), n(dir * 2.0), n(r.h * 0.25), n(0.0), n(r.h * 0.5),
            n(x0 + dir * w * 0.6), n(r.y + 2.0), n(-dir * 3.0), n(r.h * 0.2), n(-dir * 4.0), n(r.h * 0.5)
        );
        svgr!(<g>
            <path d={d} fill={fill.clone()} stroke={INK} stroke-width="0.8" />
            <path d={folds} fill="none" stroke={dark_of(color)} stroke-width="0.7" opacity="0.7" />
        </g>)
    };
    svgr!(<g>{side(true)}{side(false)}</g>)
}

fn dark_of(c: &str) -> String {
    mix(c, "#120b06", 0.45)
}

/// A sash window in the opening `r`: its reveal, glass, curtains, glazing bars, meeting
/// rail, lintel or arch, sill, and the light it throws onto the wall when lit.
pub fn window(r: Rect, s: &Sash, glow: Glow, light: &Light, seed: u64, t: f32) -> Svgr<'static> {
    let k = glow.strength() * light.glow();
    let spill = match glow {
        Glow::Dark => Svgr::default(),
        Glow::Cold(_) => svgr!(<circle cx={r.cx()} cy={r.cy()} r={r.w.max(r.h) * 1.05} fill="url(#glow-blue)" opacity={0.45 * k} />),
        _ => svgr!(<circle cx={r.cx()} cy={r.cy()} r={r.w.max(r.h) * 1.05} fill="url(#glow-lamp)" opacity={0.5 * k} />),
    };
    let fw = (r.w * 0.06).clamp(3.0, 7.0);
    let inner = Rect::new(r.x + fw, r.y + fw, r.w - 2.0 * fw, r.h - 2.0 * fw);
    let lit = glow.strength();
    let drapes = s.curtains.map_or_else(Svgr::default, |c| curtains(inner, c, light, lit));
    // glazing bars of both sashes, the meeting rail across the middle
    let mut bars = String::new();
    let meet = inner.cy();
    let bw = (r.w * 0.018).clamp(1.2, 2.6);
    for sash in 0..2 {
        let (y0, y1) = if sash == 0 { (inner.y, meet) } else { (meet, inner.bottom()) };
        for c in 1..s.cols {
            let x = inner.x + inner.w * c as f32 / s.cols as f32;
            rect_to(&mut bars, x - bw * 0.5, y0, bw, y1 - y0);
        }
        for rw in 1..s.rows {
            let y = y0 + (y1 - y0) * rw as f32 / s.rows as f32;
            rect_to(&mut bars, inner.x, y - bw * 0.5, inner.w, bw);
        }
    }
    let frame_color = light.paint(s.frame);
    let frame = format!(
        "M{} {}h{}v{}h{}Z M{} {}h{}v{}h{}Z",
        n(r.x), n(r.y), n(r.w), n(r.h), n(-r.w),
        n(inner.x), n(inner.y), n(inner.w), n(inner.h), n(-inner.w)
    );
    let head: Svgr<'static> = if s.arch {
        // a shallow arch of radiating bricks
        let mut v = String::new();
        let rise = r.w * 0.12;
        let count = ((r.w / 11.0) as i32).max(5);
        for i in 0..count {
            let u0 = i as f32 / count as f32;
            let u1 = (i + 1) as f32 / count as f32;
            let arc = |u: f32, lift: f32| (r.x - 4.0 + (r.w + 8.0) * u, r.y - 2.0 - rise * (1.0 - (2.0 * u - 1.0).powi(2)) - lift);
            let (a0, a1, b1, b0) = (arc(u0, 0.0), arc(u1, 0.0), arc(u1, 16.0), arc(u0, 16.0));
            let _ = write!(v, "M{} {} L{} {} L{} {} L{} {} Z", n(a0.0), n(a0.1), n(a1.0), n(a1.1), n(b1.0), n(b1.1), n(b0.0), n(b0.1));
        }
        svgr!(<path d={v} fill={light.paint("#8e4a36")} stroke={INK} stroke-width="0.6" />)
    } else {
        lintel(r.x - 8.0, r.y - 17.0, r.w + 16.0, 16.0, r.w > 60.0, light)
    };
    svgr!(<g>
        {spill}
        <rect x={r.x - 3.0} y={r.y - 3.0} width={r.w + 6.0} height={r.h + 6.0} fill="#120d09" />
        {glass(inner, glow, light, seed, t)}
        {drapes}
        <path d={bars} fill={frame_color.clone()} stroke={INK} stroke-width="0.35" />
        <rect x={inner.x} y={meet - bw * 1.4} width={inner.w} height={bw * 2.8} fill={frame_color.clone()} stroke={INK} stroke-width="0.6" />
        <path d={frame} fill={frame_color} fill-rule="evenodd" stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {}v{}", n(inner.x + 0.8), n(inner.y), n(inner.h))} stroke="#000000" stroke-width="1.2" opacity="0.3" />
        {head}
        {sill(r.x, r.bottom() + 2.0, r.w, light)}
    </g>)
}

// ------------------------------------------------------------------------------- doors

/// A front door's make.
#[derive(Debug, Clone, Copy)]
pub struct DoorStyle {
    pub color: &'static str,
    /// 4 or 6 raised panels.
    pub panels: u32,
    /// A semicircular fanlight over the door.
    pub fanlight: bool,
    pub knocker: bool,
    pub letterbox: bool,
}

/// A panelled door filling `r` (its leaf; a fanlight, if any, sits above `r.y`), with its
/// stone architrave, brass furniture and a step below `r.bottom()`. `open` 0 .. 1 swings the
/// leaf inward on its left hinge to show `inside`.
pub fn door(r: Rect, s: &DoorStyle, light: &Light, open: f32, inside: Glow, t: f32) -> Svgr<'static> {
    let stone = light.paint("#cbbb9b");
    let fan_r = r.w * 0.5;
    let top = if s.fanlight { r.y - fan_r } else { r.y };
    // architrave: pilasters and a hood
    let pil = 12.0;
    let arch = format!(
        "M{} {} L{} {} L{} {} L{} {} Z M{} {} L{} {} L{} {} L{} {} Z",
        n(r.x - pil - 2.0), n(r.bottom()), n(r.x - pil - 2.0), n(top - 6.0), n(r.x - 2.0), n(top - 6.0), n(r.x - 2.0), n(r.bottom()),
        n(r.right() + 2.0), n(r.bottom()), n(r.right() + 2.0), n(top - 6.0), n(r.right() + pil + 2.0), n(top - 6.0), n(r.right() + pil + 2.0), n(r.bottom())
    );
    let hood = Rect::new(r.x - pil - 10.0, top - 20.0, r.w + 2.0 * pil + 20.0, 14.0);
    let interior = glass(Rect::new(r.x, r.y, r.w, r.h), inside, light, 91, t);
    // the leaf, swung inward: it narrows toward its hinge and darkens
    let leaf_w = r.w * (1.0 - 0.82 * clamp01(open));
    let leaf_color = light.paint(s.color);
    let mut panels = String::new();
    let mut lights = String::new();
    let mut shades = String::new();
    let (pc, pr): (u32, Vec<(f32, f32)>) = if s.panels >= 6 {
        (2, vec![(0.06, 0.22), (0.3, 0.6), (0.66, 0.94)])
    } else {
        (2, vec![(0.06, 0.52), (0.6, 0.94)])
    };
    for row in &pr {
        for c in 0..pc {
            let x0 = r.x + leaf_w * (0.1 + c as f32 * 0.43);
            let w = leaf_w * 0.37;
            let y0 = r.y + r.h * row.0;
            let h = r.h * (row.1 - row.0);
            rect_to(&mut panels, x0, y0, w, h);
            let _ = write!(lights, "M{} {}h{}M{} {}v{}", n(x0 + 1.0), n(y0 + 1.0), n(w - 2.0), n(x0 + 1.0), n(y0 + 1.0), n(h - 2.0));
            let _ = write!(shades, "M{} {}h{}M{} {}v{}", n(x0 + 1.0), n(y0 + h - 1.0), n(w - 2.0), n(x0 + w - 1.0), n(y0 + 1.0), n(h - 2.0));
        }
    }
    let furniture = if open < 0.3 {
        let cx = r.x + leaf_w * 0.5;
        let knock = if s.knocker {
            svgr!(<g>
                <circle cx={cx} cy={r.y + r.h * 0.27} r="3" fill="#c79b3a" stroke={INK} stroke-width="0.6" />
                <ellipse cx={cx} cy={r.y + r.h * 0.27 + 7.0} rx="6.5" ry="7.5" fill="none" stroke="#c79b3a" stroke-width="2.2" />
                <ellipse cx={cx} cy={r.y + r.h * 0.27 + 7.0} rx="6.5" ry="7.5" fill="none" stroke={INK} stroke-width="0.4" />
            </g>)
        } else {
            Svgr::default()
        };
        let slot = if s.letterbox {
            svgr!(<rect x={cx - 11.0} y={r.y + r.h * 0.55} width="22" height="5" rx="1" fill="#b98e33" stroke={INK} stroke-width="0.6" />)
        } else {
            Svgr::default()
        };
        svgr!(<g>
            {knock}
            {slot}
            <circle cx={r.x + leaf_w * 0.86} cy={r.y + r.h * 0.56} r="3.4" fill="#d1a645" stroke={INK} stroke-width="0.6" />
            <circle cx={r.x + leaf_w * 0.86 - 1.0} cy={r.y + r.h * 0.56 - 1.0} r="1.1" fill="#fff3c2" opacity="0.7" />
        </g>)
    } else {
        Svgr::default()
    };
    let fan = if s.fanlight {
        let cx = r.cx();
        let cy = r.y;
        let mut spokes = String::new();
        for i in 0..=6 {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 6.0);
            let _ = write!(spokes, "M{} {} L{} {} ", n(cx), n(cy), n(cx + a.cos() * fan_r), n(cy + a.sin() * fan_r));
        }
        let half = format!("M{} {} A{} {} 0 0 1 {} {} Z", n(r.x), n(cy), n(fan_r), n(fan_r), n(r.right()), n(cy));
        let k = inside.strength();
        let tint = match inside {
            Glow::Cold(_) => "url(#st-cold)",
            Glow::Dark => "url(#st-depth)",
            _ => "url(#st-warm)",
        };
        svgr!(<g>
            <path d={half.clone()} fill="#18120c" />
            <path d={half.clone()} fill={tint} opacity={0.25 + 0.75 * k} />
            <path d={spokes} stroke={light.paint("#ece3cf")} stroke-width="1.6" />
            <path d={half} fill="none" stroke={light.paint("#ece3cf")} stroke-width="3" />
            <circle cx={cx} cy={cy} r="5" fill={light.paint("#ece3cf")} stroke={INK} stroke-width="0.6" />
        </g>)
    } else {
        Svgr::default()
    };
    let step = Rect::new(r.x - pil - 8.0, r.bottom(), r.w + 2.0 * pil + 16.0, 10.0);
    let step2 = Rect::new(r.x - pil - 16.0, r.bottom() + 10.0, r.w + 2.0 * pil + 32.0, 8.0);
    svgr!(<g>
        <rect x={r.x - 2.0} y={top - 2.0} width={r.w + 4.0} height={r.bottom() - top + 2.0} fill="#0d0906" />
        {interior}
        {fan}
        <rect x={r.x} y={r.y} width={leaf_w} height={r.h} fill={leaf_color.clone()} stroke={INK} stroke-width="1.0" />
        <path d={panels} fill={leaf_color} stroke={INK} stroke-width="0.7" />
        <path d={lights} stroke="#fff2d2" stroke-width="0.9" opacity={0.18 + 0.2 * light.day} />
        <path d={shades} stroke="#000000" stroke-width="1.0" opacity="0.35" />
        <rect x={r.x} y={r.y} width={leaf_w} height={r.h} fill="url(#hatch-1)" opacity={0.18 + 0.25 * clamp01(open)} />
        {furniture}
        <path d={arch} fill={stone.clone()} stroke={INK} stroke-width="0.9" />
        {stone_block(hood, "#c3b292", light)}
        {snow_ledge(hood.x, hood.y, hood.w, 6.0 * light.snow, 17)}
        {stone_block(step, "#b9aa8c", light)}
        {stone_block(step2, "#aa9b7e", light)}
        {snow_ledge(step2.x, step2.y, step2.w, 4.0 * light.snow, 23)}
    </g>)
}

// ------------------------------------------------------------------------------- signs

/// A shop's fascia board across `r` with painted lettering: a cornice above, scrolled
/// consoles at the ends, `title` in gilt capitals and an optional `motto` below it.
/// `wear` 0 .. 1 fades and flakes the paint.
pub fn fascia(r: Rect, title: &str, motto: Option<&str>, board: &str, letters: &str, light: &Light, wear: f32) -> Svgr<'static> {
    let board_c = light.paint(board);
    let gold = mix(&light.bright(letters), &light.paint(board), 0.35 * wear);
    let size = fit_text(title, r.w * 0.9, r.h * if motto.is_some() { 0.46 } else { 0.58 }, 0.74);
    let spacing = size * 0.1;
    let motto_size = motto.map_or(0.0, |m| fit_text(m, r.w * 0.86, r.h * 0.27, 0.43));
    let ty = if motto.is_some() { r.y + r.h * 0.52 } else { r.y + r.h * 0.68 };
    let mut flakes = String::new();
    let mut rng = Rng::new((r.x * 13.0) as u64);
    for _ in 0..((wear * 40.0) as usize) {
        let x = r.x + rng.f() * r.w;
        let y = r.y + rng.f() * r.h;
        let w = 2.0 + rng.f() * 7.0;
        let _ = write!(flakes, "M{} {} l{} -1 l1 {} l{} 1 Z", n(x), n(y), n(w), n(2.0 + rng.f() * 2.0), n(-w));
    }
    let console = |x: f32, flip: f32| {
        let d = format!(
            "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
            n(x), n(r.y - 6.0), n(x + flip * 14.0), n(r.y + 4.0), n(x + flip * 12.0), n(r.y + r.h * 0.7), n(x + flip * 4.0), n(r.bottom() + 8.0),
            n(x - flip * 2.0), n(r.bottom() + 2.0), n(x - flip * 1.0), n(r.y + 8.0), n(x), n(r.y - 6.0)
        );
        svgr!(<g>
            <path d={d} fill={light.paint("#2f2a24")} stroke={INK} stroke-width="0.8" />
            <circle cx={x + flip * 6.0} cy={r.bottom() + 2.0} r="3.2" fill={light.paint("#3a332b")} stroke={INK} stroke-width="0.6" />
        </g>)
    };
    let motto_svg = motto.map_or_else(Svgr::default, |m| {
        svgr!(<text x={r.cx()} y={r.y + r.h * 0.84} text-anchor="middle" font-family={SERIF} font-style="italic" font-size={motto_size} fill={gold.clone()}>{m.to_owned()}</text>)
    });
    svgr!(<g>
        <rect x={r.x - 8.0} y={r.y - 9.0} width={r.w + 16.0} height="9" fill={light.paint("#2b2520")} stroke={INK} stroke-width="0.8" />
        {snow_ledge(r.x - 8.0, r.y - 9.0, r.w + 16.0, 6.0 * light.snow, 41)}
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={board_c} stroke={INK} stroke-width="1.0" />
        <rect x={r.x + 5.0} y={r.y + 4.0} width={r.w - 10.0} height={r.h - 8.0} fill="none" stroke={gold.clone()} stroke-width="1.0" opacity="0.6" />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#hatch-1)" opacity="0.15" />
        <text x={r.cx() + 1.5} y={ty + 1.5} text-anchor="middle" font-family={DISPLAY_SC} font-size={size} letter-spacing={spacing} fill="#000000" opacity="0.45">{title.to_owned()}</text>
        <text x={r.cx()} y={ty} text-anchor="middle" font-family={DISPLAY_SC} font-size={size} letter-spacing={spacing} fill={gold.clone()}>{title.to_owned()}</text>
        {motto_svg}
        <path d={flakes} fill={light.paint("#9a8f80")} opacity={0.5 * wear} />
        {console(r.x, -1.0)}
        {console(r.right(), 1.0)}
    </g>)
}

/// The largest font size up to `size` at which `text` fits in `width`, for a face whose
/// average letter is `per_em` of the size wide (about 0.74 for the display capitals, 0.43
/// for the italic).
pub fn fit_text(text: &str, width: f32, size: f32, per_em: f32) -> f32 {
    let chars = text.chars().count().max(1) as f32;
    size.min(width / (chars * per_em))
}

/// A sign hung from a wrought-iron bracket fixed to the wall at `x` (projecting right),
/// its board `w` x `h` with up to two lines, swinging gently.
#[allow(clippy::too_many_arguments)]
pub fn hanging_sign(x: f32, y: f32, w: f32, h: f32, lines: [&str; 2], board: &str, letters: &str, light: &Light, t: f32) -> Svgr<'static> {
    let swing = 1.6 * (t * 0.9).sin();
    let arm = w + 22.0;
    let bracket = format!(
        "M{} {} H{} M{} {} Q{} {} {} {} M{} {} q8 -10 18 -2 q-8 4 -6 12",
        n(x), n(y), n(x + arm), n(x), n(y + 26.0), n(x + 20.0), n(y + 2.0), n(x + arm * 0.6), n(y + 1.0), n(x + 6.0), n(y + 12.0)
    );
    let hx = x + 18.0;
    let board_c = light.paint(board);
    let gold = light.bright(letters);
    svgr!(<g>
        <path d={bracket} fill="none" stroke={light.paint("#25211d")} stroke-width="3" stroke-linecap="round" />
        <g transform={format!("rotate({:.2} {} {})", swing, n(hx + w * 0.5), n(y))}>
            <path d={format!("M{} {} V{} M{} {} V{}", n(hx + 8.0), n(y), n(y + 14.0), n(hx + w - 8.0), n(y), n(y + 14.0))} stroke={INK} stroke-width="1.2" />
            <rect x={hx} y={y + 14.0} width={w} height={h} rx="3" fill={board_c} stroke={INK} stroke-width="1.0" />
            <rect x={hx + 4.0} y={y + 18.0} width={w - 8.0} height={h - 8.0} rx="2" fill="none" stroke={gold.clone()} stroke-width="0.9" opacity="0.7" />
            <text x={hx + w * 0.5} y={y + 14.0 + h * 0.44} text-anchor="middle" font-family={DISPLAY_SC} font-size={fit_text(lines[0], w * 0.84, h * 0.27, 0.72)} fill={gold.clone()}>{lines[0].to_owned()}</text>
            <text x={hx + w * 0.5} y={y + 14.0 + h * 0.78} text-anchor="middle" font-family={SERIF} font-style="italic" font-size={fit_text(lines[1], w * 0.84, h * 0.2, 0.43)} fill={gold}>{lines[1].to_owned()}</text>
            {snow_ledge(hx, y + 14.0, w, 5.0 * light.snow, 61)}
        </g>
    </g>)
}

/// A brass assayer's balance as a trade sign: a little scale hung in the air.
pub fn balance_emblem(x: f32, y: f32, s: f32, light: &Light, t: f32) -> Svgr<'static> {
    let tilt = 4.0 * (t * 0.7).sin();
    let brass = light.bright("#c89a3c");
    svgr!(<g transform={place(x, y, s)}>
        <path d="M0 0 V34 M-12 40 H12" stroke={brass.clone()} stroke-width="3" stroke-linecap="round" />
        <g transform={format!("rotate({:.1} 0 6)", tilt)}>
            <path d="M-28 6 H28" stroke={brass.clone()} stroke-width="3" stroke-linecap="round" />
            <path d="M-28 6 L-36 24 M-28 6 L-20 24 M28 6 L20 24 M28 6 L36 24" stroke={brass.clone()} stroke-width="1" />
            <path d="M-38 24 Q-28 31 -18 24 Z M18 24 Q28 31 38 24 Z" fill={brass.clone()} stroke={INK} stroke-width="0.8" />
        </g>
        <circle cx="0" cy="6" r="3" fill={brass} stroke={INK} stroke-width="0.8" />
    </g>)
}

// ------------------------------------------------------------------------------- roofs

/// A slate roof filling the polygon `poly`: rows of overlapping slates, ridge tiles along the
/// top edge, moss, snow. `solar` 0 .. 1 turns the slates to the blue-violet solar paint of
/// 2074. `id` must be unique in the frame (it names the clip).
pub fn slate_roof(poly: &[P], light: &Light, seed: u64, solar: f32, id: &str) -> Svgr<'static> {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for (x, y) in poly {
        x0 = x0.min(*x);
        y0 = y0.min(*y);
        x1 = x1.max(*x);
        y1 = y1.max(*y);
    }
    let mut rng = Rng::new(seed);
    let mut tones = [String::new(), String::new(), String::new()];
    let mut lines = String::new();
    let (sw, sh) = (17.0, 9.0);
    let mut row = 0;
    let mut y = y0;
    while y < y1 {
        let shift = if row % 2 == 0 { 0.0 } else { sw * 0.5 };
        let mut x = x0 - shift;
        while x < x1 {
            let k = (rng.next_u64() % 3) as usize;
            rect_to(&mut tones[k], x + 0.6, y, sw - 1.2, sh + 2.0);
            x += sw;
        }
        let _ = write!(lines, "M{} {}H{}", n(x0), n(y + sh + 2.0), n(x1));
        y += sh;
        row += 1;
    }
    let base = ["#4f555d", "#454a52", "#5a5f67"];
    let solar_c = ["#2d3a8c", "#26317a", "#37469c"];
    let c = |i: usize| light.paint(&mix(base[i], solar_c[i], solar));
    let outline = poly_path(poly);
    let clip = format!("url(#{id})");
    let mut moss = String::new();
    if solar < 0.5 {
        for _ in 0..5 {
            let mx = x0 + rng.f() * (x1 - x0);
            let my = y0 + (0.4 + 0.5 * rng.f()) * (y1 - y0);
            let _ = write!(moss, "M{} {} q6 -4 12 0 q-6 3 -12 0 Z", n(mx), n(my));
        }
    }
    let snow = if light.snow > 0.05 {
        svgr!(<g>
            <path d={outline.clone()} fill="#eef3f8" opacity={0.82 * light.snow} />
            <path d={lines.clone()} stroke="#a8b8cc" stroke-width="0.8" opacity={0.6 * light.snow} />
        </g>)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <defs><clipPath id={id.to_owned()}><path d={outline.clone()} /></clipPath></defs>
        <g clip-path={clip}>
            <rect x={x0} y={y0} width={x1 - x0} height={y1 - y0} fill={light.paint("#2e3238")} />
            <path d={tones[0].clone()} fill={c(0)} />
            <path d={tones[1].clone()} fill={c(1)} />
            <path d={tones[2].clone()} fill={c(2)} />
            <path d={lines} stroke="#14171b" stroke-width="0.9" opacity="0.7" />
            <path d={moss} fill={light.paint("#5f6b3a")} opacity="0.6" />
            <rect x={x0} y={y0} width={x1 - x0} height={y1 - y0} fill="url(#hatch-1)" opacity="0.18" />
            {snow}
        </g>
        <path d={outline} fill="none" stroke={INK} stroke-width="1.2" />
    </g>)
}

fn poly_path(pts: &[P]) -> String {
    crate::style::poly(pts)
}

/// A chimney stack standing on `base_y`: brick, a corbelled stone cap, terracotta pots, and
/// smoke from the first pot when `smoke` > 0.
#[allow(clippy::too_many_arguments)]
pub fn chimney(x: f32, base_y: f32, w: f32, h: f32, pots: u32, light: &Light, seed: u64, t: f32, smoke: f32) -> Svgr<'static> {
    let stack = Rect::new(x, base_y - h, w, h);
    let mut pot_svg = Vec::new();
    let pw = (w / pots.max(1) as f32 * 0.62).min(16.0);
    for i in 0..pots {
        let px = x + w * (i as f32 + 0.5) / pots as f32 - pw * 0.5;
        let ph = 20.0 + ((seed + i as u64) % 3) as f32 * 5.0;
        let top = base_y - h - 10.0 - ph;
        let d = format!("M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z", n(px), n(base_y - h - 10.0), n(px + 1.5), n(top + 4.0), n(px - 1.0), n(top), n(px + pw + 1.0), n(top), n(px + pw - 1.5), n(top + 4.0), n(px + pw), n(base_y - h - 10.0));
        pot_svg.push(svgr!(<g>
            <path d={d} fill={light.paint("#b0613f")} stroke={INK} stroke-width="0.8" />
            <path d={format!("M{} {}v{}", n(px + pw * 0.7), n(top + 5.0), n(ph - 6.0))} stroke="#000000" stroke-width="2" opacity="0.2" />
        </g>));
    }
    let plume = if smoke > 0.01 {
        let sx = x + w / pots.max(1) as f32 * 0.5;
        scenery::smoke(sx, base_y - h - 34.0, t, seed as u32, 0.7, &light.paint("#8a8682"), 0.35 * smoke)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        {plume}
        {brick_wall(stack, &RED.scaled(0.8), light, seed)}
        <rect x={stack.x} y={stack.y} width={stack.w} height={stack.h} fill="none" stroke={INK} stroke-width="1.0" />
        <rect x={x - 4.0} y={base_y - h - 10.0} width={w + 8.0} height="10" fill={light.paint("#bfae8e")} stroke={INK} stroke-width="0.9" />
        <rect x={x - 2.0} y={base_y - h - 4.0} width={w + 4.0} height="4" fill="#000000" opacity="0.25" />
        {pot_svg}
        {snow_ledge(x - 4.0, base_y - h - 10.0, w + 8.0, 5.0 * light.snow, seed + 5)}
    </g>)
}

/// A cast-iron rainwater pipe from a hopper head at `top` down to `bottom`, with brackets.
pub fn drainpipe(x: f32, top: f32, bottom: f32, light: &Light) -> Svgr<'static> {
    let iron = light.paint("#2d2c2a");
    let mut brackets = String::new();
    let mut y = top + 30.0;
    while y < bottom - 10.0 {
        rect_to(&mut brackets, x - 6.0, y, 12.0, 4.0);
        y += 70.0;
    }
    let hopper = format!("M{} {} L{} {} L{} {} L{} {} Z", n(x - 11.0), n(top), n(x + 11.0), n(top), n(x + 6.0), n(top + 14.0), n(x - 6.0), n(top + 14.0));
    svgr!(<g>
        <rect x={x - 4.0} y={top + 10.0} width="8" height={bottom - top - 10.0} fill={iron.clone()} stroke={INK} stroke-width="0.7" />
        <rect x={x - 4.0} y={top + 10.0} width="8" height={bottom - top - 10.0} fill="url(#st-pole)" />
        <path d={brackets} fill={iron.clone()} stroke={INK} stroke-width="0.6" />
        <path d={hopper} fill={iron} stroke={INK} stroke-width="0.8" />
        <path d={format!("M{} {} q-2 8 4 14", n(x + 3.0), n(top + 14.0))} stroke="#1a140e" stroke-width="3" opacity="0.25" fill="none" />
    </g>)
}

// ------------------------------------------------------------------------------ ground

/// Cobbles filling `r`, rows widening toward the viewer, each stone shaded, with the street
/// lamps' light caught on wet stone (`wet` 0 .. 1) and snow lying between.
pub fn cobbles(r: Rect, light: &Light, seed: u64, wet: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut tones = [String::new(), String::new(), String::new()];
    let mut tops = String::new();
    let mut y = r.y;
    let mut h = 7.0;
    while y < r.bottom() {
        let mut x = r.x - rng.f() * h * 1.6;
        while x < r.right() {
            let w = h * rng.range(1.3, 2.0);
            let k = (rng.next_u64() % 3) as usize;
            round_rect_to(&mut tones[k], x + 0.8, y + 0.6, w - 1.6, h - 1.2, h * 0.42);
            let _ = write!(tops, "M{} {} q{} {} {} 0", n(x + w * 0.25), n(y + h * 0.3), n(w * 0.25), n(-h * 0.18), n(w * 0.5));
            x += w;
        }
        y += h;
        h *= 1.075;
    }
    let base = ["#6f6a64", "#615c56", "#7c766f"];
    let c = |i: usize| light.paint(&mix(base[i], "#eef2f7", light.snow * 0.75));
    svgr!(<g>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={light.paint("#2a2622")} />
        <path d={tones[0].clone()} fill={c(0)} />
        <path d={tones[1].clone()} fill={c(1)} />
        <path d={tones[2].clone()} fill={c(2)} />
        <path d={tops} fill="none" stroke="#fff6e4" stroke-width="0.9" opacity={0.12 + 0.2 * light.day + 0.25 * wet} />
        <rect x={r.x} y={r.y} width={r.w} height={r.h * 0.35} fill="#000000" opacity={0.15 * (1.0 - light.snow)} />
    </g>)
}

/// A pavement of flagstones from the building line to the kerb (`r`), kerbstones along its
/// lower edge.
pub fn pavement(r: Rect, light: &Light, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut joints = String::new();
    let rows = 2;
    for i in 1..rows {
        let y = r.y + r.h * 0.82 * i as f32 / rows as f32;
        let _ = write!(joints, "M{} {}H{}", n(r.x), n(y), n(r.right()));
    }
    for i in 0..rows {
        let y0 = r.y + r.h * 0.82 * i as f32 / rows as f32;
        let y1 = r.y + r.h * 0.82 * (i + 1) as f32 / rows as f32;
        let mut x = r.x + rng.f() * 60.0;
        while x < r.right() {
            let _ = write!(joints, "M{} {}L{} {}", n(x), n(y0), n(x - 3.0), n(y1));
            x += 70.0 + rng.f() * 50.0;
        }
    }
    let kerb_y = r.y + r.h * 0.82;
    let mut kerb_joints = String::new();
    let mut x = r.x;
    while x < r.right() {
        let _ = write!(kerb_joints, "M{} {}v{}", n(x), n(kerb_y), n(r.h * 0.18));
        x += 90.0;
    }
    let flag = light.paint(&mix("#a69d8e", "#f1f4f8", light.snow * 0.8));
    svgr!(<g>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={flag} />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#stipple)" opacity="0.2" />
        <path d={joints} stroke={INK} stroke-width="0.8" opacity="0.55" />
        <rect x={r.x} y={kerb_y} width={r.w} height={r.h * 0.18} fill={light.paint("#8d8577")} stroke={INK} stroke-width="0.8" />
        <path d={kerb_joints} stroke={INK} stroke-width="0.6" opacity="0.6" />
        <path d={format!("M{} {}H{}", n(r.x), n(kerb_y + 1.2), n(r.right()))} stroke="#fff6e4" stroke-width="1" opacity={0.15 + 0.25 * light.day} />
    </g>)
}

// ------------------------------------------------------------------------------- lamps

/// A Victorian gas lamp standing at (x, ground), `h` tall: fluted base, column, ladder bar,
/// lantern and its flame, and the pool of light it throws.
pub fn gas_lamp(x: f32, ground: f32, h: f32, lit: f32, light: &Light, t: f32) -> Svgr<'static> {
    let s = h / 300.0;
    let iron = light.paint("#2a2b2d");
    let fl = 0.9 + 0.1 * noise(t * 6.0, 4);
    let k = lit * light.glow() * fl;
    let pool = if k > 0.02 {
        svgr!(<g>
            <ellipse cx={x} cy={ground + 6.0} rx={170.0 * s} ry={34.0 * s} fill="url(#st-pool)" opacity={k} />
            <circle cx={x} cy={ground - 262.0 * s} r={150.0 * s} fill="url(#glow-lamp)" opacity={0.75 * k} />
        </g>)
    } else {
        Svgr::default()
    };
    let flame = if lit > 0.02 {
        svgr!(<g>
            <rect x="-11" y="-286" width="22" height="34" fill="url(#st-warm)" opacity={0.5 + 0.5 * lit * fl} />
            <ellipse cx="0" cy="-262" rx="4" ry="7" fill="#fff6d0" opacity={lit} />
        </g>)
    } else {
        svgr!(<rect x="-11" y="-286" width="22" height="34" fill={light.paint("#9fb2bd")} opacity="0.6" />)
    };
    svgr!(<g>
        {pool}
        <g transform={place(x, ground, s)} fill={iron.clone()} stroke={INK} stroke-width="1.0">
            <path d="M-20 0 L20 0 L16 -18 L11 -24 L11 -60 L7 -66 L-7 -66 L-11 -60 L-11 -24 L-16 -18 Z" />
            <path d="M-6 -60 V-28 M0 -60 V-28 M6 -60 V-28" fill="none" stroke="#5a5c60" stroke-width="1.2" />
            <path d="M-5 -66 L-4 -240 L4 -240 L5 -66 Z" />
            <rect x="-5" y="-240" width="10" height="174" fill="url(#st-pole)" stroke="none" />
            <path d="M-34 -222 H34 M-34 -222 l-3 4 M34 -222 l3 4" fill="none" stroke-width="3" />
            <path d="M-8 -244 H8 L12 -252 H-12 Z" />
            {flame}
            <path d="M-12 -252 L-14 -286 L14 -286 L12 -252 Z M-14 -286 L0 -302 L14 -286 Z" fill="none" stroke-width="2" />
            <path d="M-17 -286 L0 -306 L17 -286 Z" />
            <circle cx="0" cy="-309" r="3.5" />
            <path d="M0 -252 V-286" fill="none" stroke-width="1.2" />
        </g>
        {snow_ledge(x - 18.0 * s, ground - 287.0 * s, 36.0 * s, 4.0 * light.snow, 7)}
    </g>)
}

/// A slim street lamp of the 2030s, its arm curving over the road: a cool white light.
pub fn electric_lamp(x: f32, ground: f32, h: f32, lit: f32, light: &Light, t: f32) -> Svgr<'static> {
    let s = h / 320.0;
    let k = lit * light.glow() * (0.97 + 0.03 * noise(t * 9.0, 2));
    let pole = light.paint("#5a6068");
    let pool = if k > 0.02 {
        svgr!(<g>
            <ellipse cx={x + 70.0 * s} cy={ground + 6.0} rx={190.0 * s} ry={36.0 * s} fill="url(#st-pool-cold)" opacity={k} />
            <circle cx={x + 70.0 * s} cy={ground - 300.0 * s} r={140.0 * s} fill="url(#glow-white)" opacity={0.6 * k} />
        </g>)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        {pool}
        <g transform={place(x, ground, s)}>
            <path d="M-5 0 L-3.5 -290 Q-3 -318 22 -320 L74 -316 L74 -308 L22 -310 Q4 -309 3.5 -290 L5 0 Z" fill={pole} stroke={INK} stroke-width="1" />
            <path d="M54 -312 L96 -310 L92 -300 L58 -302 Z" fill={light.paint("#3b3f45")} stroke={INK} stroke-width="0.9" />
            <path d="M60 -301 L90 -300" stroke="#f3fbff" stroke-width="3" opacity={0.3 + 0.7 * lit} />
            <rect x="-9" y="-30" width="18" height="30" fill={light.paint("#4a4f56")} stroke={INK} stroke-width="0.8" />
        </g>
    </g>)
}

// ------------------------------------------------------------------------------- props

/// Iron railings with spear heads from `x0` to `x1`, standing on `ground`, `h` tall.
pub fn railings(x0: f32, x1: f32, ground: f32, h: f32, light: &Light) -> Svgr<'static> {
    let iron = light.paint("#24231f");
    let mut bars = String::new();
    let mut heads = String::new();
    let mut x = x0;
    while x <= x1 {
        rect_to(&mut bars, x - 1.4, ground - h, 2.8, h);
        let _ = write!(heads, "M{} {} l-3.5 6 l3.5 -15 l3.5 15 Z ", n(x), n(ground - h - 2.0));
        x += 12.0;
    }
    svgr!(<g>
        <path d={bars} fill={iron.clone()} />
        <path d={heads} fill={iron.clone()} stroke={INK} stroke-width="0.5" />
        <rect x={x0 - 4.0} y={ground - h * 0.88} width={x1 - x0 + 8.0} height="4" fill={iron.clone()} />
        <rect x={x0 - 4.0} y={ground - 14.0} width={x1 - x0 + 8.0} height="5" fill={iron} />
    </g>)
}

/// A hooped barrel standing on (x, ground), scaled `s` (1 is about 60 units tall).
pub fn barrel(x: f32, ground: f32, s: f32, light: &Light, seed: u64) -> Svgr<'static> {
    let wood = light.paint(if seed % 2 == 0 { "#7a5432" } else { "#6c4a2c" });
    let mut staves = String::new();
    for i in 1..6 {
        let u = i as f32 / 6.0;
        let xx = -22.0 + 44.0 * u;
        let bulge = (u - 0.5) * 8.0;
        let _ = write!(staves, "M{} -2 Q{} -30 {} -58 ", n(xx * 0.9), n(xx + bulge), n(xx * 0.9));
    }
    svgr!(<g transform={place(x, ground, s)}>
        <path d="M-20 0 C-27 -20 -27 -40 -20 -60 L20 -60 C27 -40 27 -20 20 0 Z" fill={wood} stroke={INK} stroke-width="1.1" />
        <path d={staves} fill="none" stroke={INK} stroke-width="0.6" opacity="0.6" />
        <path d="M-23 -12 Q0 -9 23 -12 M-25 -46 Q0 -43 25 -46 M-24 -6 Q0 -3 24 -6 M-24 -52 Q0 -49 24 -52" fill="none" stroke={light.paint("#3d3a35")} stroke-width="3" />
        <ellipse cx="0" cy="-60" rx="20" ry="4" fill={light.paint("#8a6440")} stroke={INK} stroke-width="0.9" />
        <path d="M6 -58 C12 -40 12 -20 8 -2" stroke="#000000" stroke-width="6" opacity="0.18" fill="none" />
        {snow_ledge(-20.0, -60.0, 40.0, 5.0 * light.snow, seed)}
    </g>)
}

/// A wooden crate standing on (x, ground), `w` x `h`, with a stencilled `label`.
pub fn crate_box(x: f32, ground: f32, w: f32, h: f32, label: &str, light: &Light) -> Svgr<'static> {
    let wood = light.paint("#8a6a45");
    let y = ground - h;
    let slats = format!("M{} {}h{} M{} {}h{} M{} {}l{} {}", n(x), n(y + h * 0.33), n(w), n(x), n(y + h * 0.66), n(w), n(x + 3.0), n(y + 3.0), n(w - 6.0), n(h - 6.0));
    svgr!(<g>
        <rect x={x} y={y} width={w} height={h} fill={wood} stroke={INK} stroke-width="1.0" />
        <path d={slats} stroke={INK} stroke-width="0.7" opacity="0.7" />
        <rect x={x} y={y} width={w} height={h} fill="url(#hatch-1)" opacity="0.2" />
        <text x={x + w * 0.5} y={y + h * 0.56} text-anchor="middle" font-family={MONO} font-size={h * 0.16} fill={light.paint("#e9dcc0")} opacity="0.8">{label.to_owned()}</text>
        {snow_ledge(x, y, w, 5.0 * light.snow, (x as u64) * 3 + 1)}
    </g>)
}

/// A sack slumped against a wall at (x, ground), scaled `s`.
pub fn sack(x: f32, ground: f32, s: f32, light: &Light) -> Svgr<'static> {
    let d = "M-18 0 C-24 -10 -20 -34 -10 -40 C-6 -46 4 -46 8 -40 C18 -32 22 -12 18 0 Z";
    svgr!(<g transform={place(x, ground, s)}>
        <path d={d} fill={light.paint("#b29a6c")} stroke={INK} stroke-width="1" />
        <path d={d} fill="url(#hatch-1)" opacity="0.3" />
        <path d="M-6 -40 Q0 -36 6 -41 M-12 -20 q6 2 10 -4" fill="none" stroke={INK} stroke-width="0.7" />
    </g>)
}

/// Handbills pasted over one another inside `r`, torn and weathered. `bills` are
/// (headline, small print) pairs.
pub fn posters(r: Rect, bills: &[(&str, &str)], light: &Light, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    let count = bills.len().max(1);
    for (i, (head, small)) in bills.iter().enumerate() {
        let w = r.w * rng.range(0.42, 0.6);
        let h = r.h * rng.range(0.55, 0.8);
        let x = r.x + (r.w - w) * (i as f32 + 0.5) / count as f32 + rng.range(-6.0, 6.0);
        let y = r.y + rng.f() * (r.h - h);
        let rot = rng.range(-3.0, 3.0);
        let paper = light.paint(rng.pick(&["#e9dfc6", "#e3d0a6", "#d8c9b0", "#efe6cf"]));
        let mut lines = String::new();
        for l in 0..5 {
            let ly = y + h * (0.48 + l as f32 * 0.09);
            let _ = write!(lines, "M{} {}h{}", n(x + w * 0.12), n(ly), n(w * rng.range(0.5, 0.76)));
        }
        let torn = format!("M{} {} l{} {} l{} {} l{} {} Z", n(x + w), n(y + h * 0.7), n(-w * 0.18), n(h * 0.3), n(w * 0.1), n(-h * 0.02), n(w * 0.08), n(-h * 0.28));
        out.push(svgr!(<g transform={format!("rotate({:.1} {} {})", rot, n(x + w * 0.5), n(y + h * 0.5))}>
            <rect x={x} y={y} width={w} height={h} fill={paper} stroke={INK} stroke-width="0.7" />
            <text x={x + w * 0.5} y={y + h * 0.2} text-anchor="middle" font-family={DISPLAY_SC} font-size={h * 0.11} fill={light.paint("#2b211a")}>{head.to_string()}</text>
            <text x={x + w * 0.5} y={y + h * 0.34} text-anchor="middle" font-family={SERIF} font-style="italic" font-size={h * 0.075} fill={light.paint("#4b3c2c")}>{small.to_string()}</text>
            <path d={lines} stroke={light.paint("#6b5a48")} stroke-width="1.2" opacity="0.7" />
            <path d={torn} fill={light.paint("#9c8f7d")} opacity="0.85" />
            <rect x={x} y={y} width={w} height={h} fill="url(#st-soot)" opacity={0.25 * light.soot} />
        </g>));
    }
    Svgr::from(out)
}

/// A Thames sailing barge moored at (x, waterline), scaled `s` (1 is about 520 units long),
/// rising and falling on the tide.
pub fn barge(x: f32, waterline: f32, s: f32, light: &Light, t: f32) -> Svgr<'static> {
    let bob = (t * 0.8).sin() * 2.0;
    let roll = (t * 0.6).sin() * 0.6;
    let tar = light.paint("#2a221c");
    let sail = light.paint("#9a4a2a");
    let wood = light.paint("#6d5236");
    svgr!(<g transform={format!("translate({} {}) rotate({:.2}) scale({})", n(x), n(waterline + bob), roll, s)}>
        <path d="M-250 -38 L250 -42 Q262 -30 246 0 L-240 0 Q-262 -14 -250 -38 Z" fill={tar.clone()} stroke={INK} stroke-width="1.4" />
        <path d="M-248 -30 L252 -34" stroke={light.paint("#6a2e1c")} stroke-width="5" />
        <path d="M-240 -20 L244 -22" stroke="#000000" stroke-width="1" opacity="0.4" />
        <path d="M-120 -12 Q-110 30 -96 40 L-84 38 Q-92 20 -100 -14 Z" fill={wood.clone()} stroke={INK} stroke-width="1" />
        <rect x="120" y="-70" width="80" height="30" fill={wood.clone()} stroke={INK} stroke-width="1.1" />
        <rect x="132" y="-62" width="16" height="12" fill={light.bright("#ffcf7a")} opacity={0.3 + 0.6 * light.glow()} stroke={INK} stroke-width="0.6" />
        <rect x="172" y="-96" width="6" height="28" fill={light.paint("#3b3632")} stroke={INK} stroke-width="0.6" />
        <path d="M-30 -40 L-34 -430" stroke={wood.clone()} stroke-width="7" />
        <path d="M-32 -60 L-210 -390" stroke={wood.clone()} stroke-width="4" />
        <path d="M-36 -380 C-40 -300 -44 -200 -40 -90 L-26 -90 C-24 -190 -24 -300 -28 -380 Z" fill={sail.clone()} stroke={INK} stroke-width="1" />
        <path d="M-40 -330 h14 M-41 -280 h14 M-42 -230 h14 M-41 -180 h14 M-41 -130 h14" stroke={INK} stroke-width="0.8" opacity="0.6" />
        <path d="M-34 -430 L230 -42 M-34 -430 L-248 -40 M-34 -300 L120 -70" stroke={INK} stroke-width="0.8" opacity="0.7" />
        <path d="M-210 -390 L-180 -40" stroke={INK} stroke-width="0.6" opacity="0.5" />
        <path d="M-34 -430 l14 6 l-14 6 Z" fill={light.paint("#b5352a")} />
        {snow_ledge(-250.0, -40.0, 500.0, 5.0 * light.snow, 33)}
    </g>)
}

/// A wharf warehouse filling `r`: red brick, stacked loading doors under a cathead hoist with
/// its rope and swinging hook, small barred windows, its name painted across the top.
pub fn warehouse(r: Rect, name: &str, light: &Light, seed: u64, t: f32, lit: f32) -> Svgr<'static> {
    let mut parts = Vec::new();
    parts.push(brick_wall(r, &RED, light, seed));
    // painted name
    let name_y = r.y.max(0.0) + 46.0;
    parts.push(svgr!(<text x={r.cx()} y={name_y} text-anchor="middle" font-family={DISPLAY_SC} font-size={fit_text(name, r.w * 0.9, 26.0, 0.74)} letter-spacing="3" fill={light.paint("#e8e0cf")} opacity="0.6">{name.to_owned()}</text>));
    // loading doors stacked up the middle
    let dw = (r.w * 0.28).min(90.0);
    let dx = r.cx() - dw * 0.5;
    let mut y = name_y + 22.0;
    let floors = ((r.bottom() - y - 80.0) / 150.0).floor().max(1.0) as i32;
    for f in 0..floors {
        let dh = 110.0;
        let opened = (seed + f as u64) % 3 == 0;
        let planks = {
            let mut p = String::new();
            let mut px = dx;
            while px < dx + dw {
                let _ = write!(p, "M{} {}v{}", n(px), n(y), n(dh));
                px += 9.0;
            }
            p
        };
        if opened {
            parts.push(svgr!(<g>
                <rect x={dx} y={y} width={dw} height={dh} fill="#0d0a07" />
                <rect x={dx} y={y} width={dw} height={dh} fill="url(#st-warm)" opacity={0.35 * lit * light.glow()} />
                <rect x={dx - dw * 0.42} y={y} width={dw * 0.42} height={dh} fill={light.paint("#6a4c2e")} stroke={INK} stroke-width="0.9" />
            </g>));
        } else {
            parts.push(svgr!(<g>
                <rect x={dx} y={y} width={dw} height={dh} fill={light.paint("#6a4c2e")} stroke={INK} stroke-width="1" />
                <path d={planks} stroke={INK} stroke-width="0.5" opacity="0.5" />
                <path d={format!("M{} {}h{} M{} {}h{} M{} {}v{}", n(dx), n(y + 20.0), n(dw), n(dx), n(y + dh - 20.0), n(dw), n(dx + dw * 0.5), n(y), n(dh))} stroke={light.paint("#2c2925")} stroke-width="3" />
            </g>));
        }
        parts.push(stone_block(Rect::new(dx - 8.0, y + dh, dw + 16.0, 8.0), "#b8a888", light));
        y += 150.0;
    }
    // small barred windows either side
    let mut wy = name_y + 40.0;
    while wy < r.bottom() - 120.0 {
        for wx in [r.x + r.w * 0.12, r.right() - r.w * 0.12 - 34.0] {
            let glow = if (seed as i64 + wy as i64 + wx as i64) % 4 == 0 && lit > 0.0 { Glow::Warm(lit) } else { Glow::Dark };
            parts.push(window(Rect::new(wx, wy, 34.0, 52.0), &Sash { cols: 2, rows: 1, frame: "#3a3530", curtains: None, arch: true }, glow, light, seed + wy as u64, t));
        }
        wy += 150.0;
    }
    // the cathead hoist and its hook
    let sway = (t * 0.7 + seed as f32).sin() * 6.0;
    let beam_y = name_y + 14.0;
    let hook_y = name_y + 140.0 + 20.0 * (t * 0.3).sin();
    parts.push(svgr!(<g>
        <path d={format!("M{} {} L{} {} L{} {} Z", n(r.cx() - 10.0), n(beam_y - 26.0), n(r.cx() + 10.0), n(beam_y - 26.0), n(r.cx()), n(beam_y + 6.0))} fill={light.paint("#4a3a2a")} stroke={INK} stroke-width="0.9" />
        <rect x={r.cx() - 6.0} y={beam_y - 30.0} width="12" height="8" fill={light.paint("#2b2826")} />
        <path d={format!("M{} {} Q{} {} {} {}", n(r.cx()), n(beam_y), n(r.cx() + sway * 0.5), n((beam_y + hook_y) * 0.5), n(r.cx() + sway), n(hook_y))} stroke={light.paint("#6e5a3e")} stroke-width="1.6" fill="none" />
        <path d={format!("M{} {} q0 8 -6 8 q-5 0 -5 -5", n(r.cx() + sway), n(hook_y))} stroke={light.paint("#2b2826")} stroke-width="2.4" fill="none" />
    </g>));
    parts.push(svgr!(<rect x={r.x} y={r.y} width={r.w} height={r.h} fill="none" stroke={INK} stroke-width="1.2" />));
    Svgr::from(parts)
}

/// A strip of the river behind the wharf, from `y` down to `bottom`: water, the far bank's
/// lights and a quay wall in the foreground.
pub fn river(y: f32, bottom: f32, x0: f32, x1: f32, light: &Light, t: f32) -> Svgr<'static> {
    let gradient = if light.day > 0.6 { "water-day" } else { "water-night" };
    let k = light.glow();
    svgr!(<g>
        <rect x={x0} y={y} width={x1 - x0} height={bottom - y} fill={format!("url(#{gradient})")} />
        <rect x={x0} y={y} width={x1 - x0} height={bottom - y} fill={light.tint} opacity={0.9 * light.tint_amount} />
        {ripples(y, bottom, x0, x1, t, light)}
        {glints(y, bottom, x0, x1, t, light)}
        <rect x={x0} y={y} width={x1 - x0} height={bottom - y} fill="url(#hatch-h)" opacity={0.15 + 0.1 * k} />
    </g>)
}

/// A broken column of low sunlight on the water, when the light is tinted and the sun is low.
fn glints(y: f32, bottom: f32, x0: f32, x1: f32, t: f32, light: &Light) -> Svgr<'static> {
    let strength = clamp01((light.tint_amount - 0.15) * 5.0) * clamp01(light.sun_dx.abs()) * light.day;
    if strength <= 0.0 {
        return svgr!(<g />);
    }
    let cx = x0 + (x1 - x0) * 0.62;
    let mut d = String::new();
    let mut rng = Rng::new(97);
    let mut yy = y + 3.0;
    while yy < bottom {
        let depth = (yy - y) / (bottom - y).max(1.0);
        let half = 10.0 + depth * 70.0;
        for _ in 0..(1 + (depth * 3.0) as usize) {
            let wobble = ((t * 1.7 + yy * 0.31).sin() * 0.5 + rng.f() - 0.5) * half;
            let len = 6.0 + rng.f() * (8.0 + depth * 26.0);
            let _ = write!(d, "M{} {}h{}", n(cx + wobble - len * 0.5), n(yy), n(len));
        }
        yy += 4.0 + depth * 4.0;
    }
    svgr!(<path d={d} stroke="#f7cf86" stroke-width="1.6" stroke-linecap="round" opacity={0.85 * strength} />)
}

fn ripples(y: f32, bottom: f32, x0: f32, x1: f32, t: f32, light: &Light) -> Svgr<'static> {
    let mut d = String::new();
    let mut rng = Rng::new(71);
    let mut yy = y + 5.0;
    let mut row = 0;
    while yy < bottom {
        let mut x = x0 - 40.0 + (t * (6.0 + row as f32 * 1.5)).rem_euclid(50.0) + rng.f() * 30.0;
        while x < x1 {
            let len = 14.0 + rng.f() * 40.0 + row as f32 * 2.0;
            let _ = write!(d, "M{} {}h{}", n(x), n(yy), n(len));
            x += len + 18.0 + rng.f() * 40.0;
        }
        yy += 6.0 + row as f32 * 0.6;
        row += 1;
    }
    svgr!(<path d={d} stroke={light.paint("#c9dbe6")} stroke-width="1.1" opacity={0.25 + 0.2 * light.day} />)
}

/// Every piece on one plate, at dusk on the left and in snow on the right, for review.
pub fn gallery(t: f32) -> Svgr<'static> {
    let l1 = DUSK;
    let l2 = WINTER;
    svgr!(<g>
        {defs()}
        <rect x="0" y="0" width="1620" height="792" fill="#d8ccb4" />
        {brick_wall(Rect::new(20.0, 20.0, 380.0, 330.0), &STOCK, &l1, 3)}
        {window(Rect::new(70.0, 80.0, 110.0, 180.0), &Sash { curtains: Some("#7a2f2a"), ..SIX_OVER_SIX }, Glow::Warm(1.0), &l1, 5, t)}
        {window(Rect::new(240.0, 80.0, 110.0, 180.0), &SIX_OVER_SIX, Glow::Dark, &l1, 6, t)}
        {brick_wall(Rect::new(420.0, 20.0, 380.0, 330.0), &RED, &l2, 4)}
        {door(Rect::new(540.0, 140.0, 110.0, 190.0), &DoorStyle { color: "#2f4a3a", panels: 6, fanlight: true, knocker: true, letterbox: true }, &l2, 0.0, Glow::Warm(1.0), t)}
        {fascia(Rect::new(830.0, 40.0, 520.0, 70.0), "A. Thrum · Assayer", Some("We Weigh What the Machines Dream"), "#23392f", "#d9b24a", &l1, 0.6)}
        {hanging_sign(1370.0, 40.0, 180.0, 90.0, ["A. Thrum", "assays"], "#23392f", "#d9b24a", &l1, t)}
        {slate_roof(&[(830.0, 330.0), (1090.0, 170.0), (1350.0, 330.0)], &l1, 9, 0.0, "gal-roof-a")}
        {slate_roof(&[(1360.0, 330.0), (1600.0, 190.0), (1600.0, 330.0)], &DAY, 10, 1.0, "gal-roof-b")}
        {chimney(1040.0, 200.0, 60.0, 60.0, 3, &l1, 11, t, 1.0)}
        {drainpipe(810.0, 130.0, 360.0, &l1)}
        {cobbles(Rect::new(20.0, 560.0, 780.0, 220.0), &l1, 12, 0.6)}
        {cobbles(Rect::new(820.0, 560.0, 780.0, 220.0), &l2, 13, 0.0)}
        {pavement(Rect::new(20.0, 500.0, 1580.0, 60.0), &l1, 14)}
        {gas_lamp(120.0, 760.0, 300.0, 1.0, &l1, t)}
        {electric_lamp(1500.0, 760.0, 300.0, 1.0, &NIGHT, t)}
        {railings(200.0, 420.0, 540.0, 60.0, &l1)}
        {barrel(470.0, 540.0, 1.0, &l1, 1)}
        {barrel(520.0, 540.0, 0.9, &l2, 2)}
        {crate_box(560.0, 540.0, 70.0, 50.0, "CELLS", &l1)}
        {sack(660.0, 540.0, 1.0, &l1)}
        {posters(Rect::new(830.0, 360.0, 260.0, 120.0), &[("Cell-larks Wanted", "apply at the Heap"), ("Lost: One Cat", "answers to Boron")], &l1, 15)}
        {barge(1300.0, 470.0, 0.5, &l1, t)}
    </g>)
}

/// Snowfall over a street, for the winter moments.
pub fn snowfall(t: f32, opacity: f32) -> Svgr<'static> {
    scenery::precipitation(91, 170, t, Fall::Snow, "#f1f5fa", opacity)
}
