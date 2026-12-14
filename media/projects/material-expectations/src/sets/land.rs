//! The land, water, skies and cities of the story, drawn in detail: drifting clouds with lit
//! tops and shadowed bellies, sun and moon in their haze, cities in three depths and three
//! eras, the Thames with its boats and reflections, marshes and reed beds, trees that grow,
//! birds that fly, the Heap at Erith (and the forest that takes it), a sea wall that heals,
//! dunes, fields, pylons, the maglev and the data halls.
//!
//! Everything is laid out in plate pixels (1620 x 792, origin top-left) and takes a `Sky`,
//! which sets the light: colours, haze, lit windows. Repeated shapes are batched into a few
//! paths per colour so a full landscape stays light to render.
#![allow(dead_code, clippy::too_many_arguments)]

use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

// ----------------------------------------------------------------------------- light

/// The weather and time of day of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Dawn,
    Day,
    Smog,
    Dusk,
    Night,
    Storm,
    /// Late, golden afternoon.
    Gold,
}

/// London across the story.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Era {
    /// Chimneys, slates, spires and a dome.
    Old,
    /// The 2030s: towers standing in the water, flood marks, turbines offshore.
    Drowned,
    /// The 2060s and 70s: green roofs, solar roofs, slender towers.
    Mended,
}

/// The colours a `Sky` lends to everything under it.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    pub top: &'static str,
    pub mid: &'static str,
    pub low: &'static str,
    /// What distance fades into.
    pub haze: &'static str,
    pub cloud_lit: &'static str,
    pub cloud: &'static str,
    pub cloud_dark: &'static str,
    pub sun: &'static str,
    pub water_top: &'static str,
    pub water_deep: &'static str,
    /// Land in light.
    pub ground: &'static str,
    /// Foliage in light and in shade.
    pub leaf: &'static str,
    pub leaf_dark: &'static str,
    /// Colour of lit windows, and how many are lit (0..1).
    pub window: &'static str,
    pub lit: f32,
    pub night: bool,
    /// Which side the light comes from: -1 left, 1 right.
    pub from: f32,
    /// How strong shadows are (0..1).
    pub shadow: f32,
}

pub fn light(sky: Sky) -> Light {
    match sky {
        Sky::Dawn => Light {
            top: "#56678a", mid: "#c3988f", low: "#f1c49a", haze: "#d9b4a4",
            cloud_lit: "#f7d8b9", cloud: "#bb9ca2", cloud_dark: "#7c6b7e", sun: "#fff0c8",
            water_top: "#caa79d", water_deep: "#4c5a70", ground: "#6a6456",
            leaf: "#6f7f52", leaf_dark: "#3d4a34", window: "#ffd27a", lit: 0.3, night: false, from: -1.0, shadow: 0.5,
        },
        Sky::Day => Light {
            top: "#7aa6c8", mid: "#b8d1dc", low: "#ebe6d0", haze: "#cdd8d6",
            cloud_lit: "#fcf9f0", cloud: "#dfe2e1", cloud_dark: "#a7b2ba", sun: "#fff8e0",
            water_top: "#90b4c4", water_deep: "#3c6a80", ground: "#7d8b58",
            leaf: "#6f9a4a", leaf_dark: "#35552c", window: "#efe5bf", lit: 0.0, night: false, from: -1.0, shadow: 0.55,
        },
        Sky::Smog => Light {
            top: "#6b6457", mid: "#9a8f79", low: "#c2b594", haze: "#ada287",
            cloud_lit: "#c8bea4", cloud: "#9b917c", cloud_dark: "#6c6454", sun: "#f1e2b2",
            water_top: "#88826e", water_deep: "#3d3a32", ground: "#5c574a",
            leaf: "#6b6a46", leaf_dark: "#3c3c2a", window: "#f1cf86", lit: 0.12, night: false, from: -1.0, shadow: 0.35,
        },
        Sky::Dusk => Light {
            top: "#2d3250", mid: "#7b596a", low: "#df946a", haze: "#a87a72",
            cloud_lit: "#f1aa79", cloud: "#8a6476", cloud_dark: "#4b3f57", sun: "#ffcf8a",
            water_top: "#8b6571", water_deep: "#25273a", ground: "#3a3432",
            leaf: "#4c5a3c", leaf_dark: "#262c22", window: "#ffc56b", lit: 0.55, night: false, from: 1.0, shadow: 0.6,
        },
        Sky::Night => Light {
            top: "#0d121a", mid: "#1a2431", low: "#2e3946", haze: "#3a4656",
            cloud_lit: "#4b5664", cloud: "#29323e", cloud_dark: "#192028", sun: "#f3ead2",
            water_top: "#29354a", water_deep: "#0a0e15", ground: "#15181a",
            leaf: "#1f2a26", leaf_dark: "#111714", window: "#ffc56b", lit: 0.62, night: true, from: -1.0, shadow: 0.7,
        },
        Sky::Storm => Light {
            top: "#2e3337", mid: "#545b5e", low: "#7c807b", haze: "#6d7270",
            cloud_lit: "#8c908c", cloud: "#565c5f", cloud_dark: "#32373b", sun: "#e8e4d4",
            water_top: "#4a5458", water_deep: "#1e2427", ground: "#3c3e38",
            leaf: "#4a5a3e", leaf_dark: "#283224", window: "#f6d58f", lit: 0.3, night: false, from: -1.0, shadow: 0.45,
        },
        Sky::Gold => Light {
            top: "#6b86b0", mid: "#e6b880", low: "#f6d79c", haze: "#e9c996",
            cloud_lit: "#fff0cf", cloud: "#e5c2a0", cloud_dark: "#a68e8b", sun: "#fff1c6",
            water_top: "#d0b38a", water_deep: "#4b6883", ground: "#8a8a4e",
            leaf: "#7c9a48", leaf_dark: "#3e5230", window: "#ffd98a", lit: 0.12, night: false, from: 1.0, shadow: 0.55,
        },
    }
}

fn sky_name(sky: Sky) -> &'static str {
    match sky {
        Sky::Dawn => "dawn",
        Sky::Day => "day",
        Sky::Smog => "smog",
        Sky::Dusk => "dusk",
        Sky::Night => "night",
        Sky::Storm => "storm",
        Sky::Gold => "gold",
    }
}

/// A colour seen through `k` of the haze (0 near .. 1 lost in it).
pub fn far(c: &str, l: &Light, k: f32) -> String {
    mix(c, l.haze, k)
}

fn dk(c: &str, k: f32) -> String {
    mix(c, "#100b07", k)
}

fn lt(c: &str, k: f32) -> String {
    mix(c, "#fff8e8", k)
}

// --------------------------------------------------------------------- path helpers

fn circ(d: &mut String, x: f32, y: f32, r: f32) {
    let _ = write!(d, "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0", n(x - r), n(y), n(r), n(r), n(2.0 * r), n(r), n(r), n(-2.0 * r));
}

fn ell(d: &mut String, x: f32, y: f32, rx: f32, ry: f32) {
    let _ = write!(d, "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0", n(x - rx), n(y), n(rx), n(ry), n(2.0 * rx), n(rx), n(ry), n(-2.0 * rx));
}

fn rect(d: &mut String, x: f32, y: f32, w: f32, h: f32) {
    let _ = write!(d, "M{} {}h{}v{}h{}Z", n(x), n(y), n(w), n(h), n(-w));
}

fn quad(d: &mut String, p: [(f32, f32); 4]) {
    let _ = write!(d, "M{} {}L{} {}L{} {}L{} {}Z", n(p[0].0), n(p[0].1), n(p[1].0), n(p[1].1), n(p[2].0), n(p[2].1), n(p[3].0), n(p[3].1));
}

fn seg(d: &mut String, a: (f32, f32), b: (f32, f32)) {
    let _ = write!(d, "M{} {}L{} {}", n(a.0), n(a.1), n(b.0), n(b.1));
}

/// A rectangle of `len` x `wid` centred on (x, y), turned by `angle` degrees.
fn turned(d: &mut String, x: f32, y: f32, len: f32, wid: f32, angle: f32) {
    let (s, c) = angle.to_radians().sin_cos();
    let p = |dx: f32, dy: f32| (x + dx * c - dy * s, y + dx * s + dy * c);
    quad(d, [p(-len / 2.0, -wid / 2.0), p(len / 2.0, -wid / 2.0), p(len / 2.0, wid / 2.0), p(-len / 2.0, wid / 2.0)]);
}

/// Wraps a drifting coordinate into `lo..hi`.
fn wrap(x: f32, lo: f32, hi: f32) -> f32 {
    lo + (x - lo).rem_euclid(hi - lo)
}

// ------------------------------------------------------------------------------- sky

/// The whole sky: its gradient, a glow where the sun is low, stars at night and the
/// engraver's ruling.
pub fn sky(sky: Sky, t: f32) -> Svgr<'static> {
    let l = light(sky);
    let id = format!("land-sky-{}", sky_name(sky));
    let glow_id = format!("land-skyglow-{}", sky_name(sky));
    let glow = match sky {
        Sky::Dawn | Sky::Dusk | Sky::Gold => {
            let cx = if l.from < 0.0 { 360.0 } else { 1260.0 };
            svgr!(<g>
                <defs>
                    <radialGradient id={glow_id.clone()}>
                        <stop offset="0" stop-color={l.sun} stop-opacity="0.75" />
                        <stop offset="0.4" stop-color={l.low} stop-opacity="0.35" />
                        <stop offset="1" stop-color={l.low} stop-opacity="0" />
                    </radialGradient>
                </defs>
                <ellipse cx={cx} cy="560" rx="900" ry="420" fill={format!("url(#{glow_id})")} />
            </g>)
        }
        _ => Svgr::default(),
    };
    let stars = if l.night { stars(t, 140, 7, (0.0, 0.0, 1620.0, 470.0)) } else { Svgr::default() };
    svgr!(<g>
        <defs>
            <linearGradient id={id.clone()} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color={l.top} />
                <stop offset="0.55" stop-color={l.mid} />
                <stop offset="1" stop-color={l.low} />
            </linearGradient>
        </defs>
        <rect x="-20" y="-20" width="1660" height="832" fill={format!("url(#{id})")} />
        {glow}
        {stars}
        <rect x="-20" y="-20" width="1660" height="832" fill="url(#hatch-h)" opacity="0.09" />
    </g>)
}

/// Stars in three twinkling sets.
pub fn stars(t: f32, count: usize, seed: u64, area: (f32, f32, f32, f32)) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut sets = [String::new(), String::new(), String::new()];
    let mut crosses = String::new();
    for i in 0..count {
        let x = area.0 + rng.f() * area.2;
        // more stars higher up
        let y = area.1 + rng.f().powf(1.4) * area.3;
        let r = 0.5 + rng.f().powf(3.0) * 1.6;
        circ(&mut sets[i % 3], x, y, r);
        if r > 1.5 {
            let _ = write!(crosses, "M{} {}h{}M{} {}v{}", n(x - r * 3.0), n(y), n(r * 6.0), n(x), n(y - r * 3.0), n(r * 6.0));
        }
    }
    let tw = |k: f32| 0.55 + 0.45 * (t * (1.1 + k * 0.37) + k * 2.1).sin();
    let [a, b, c] = sets;
    svgr!(<g fill="#f6efd9">
        <path d={a} opacity={tw(0.0)} />
        <path d={b} opacity={tw(1.0)} />
        <path d={c} opacity={tw(2.0)} />
        <path d={crosses} stroke="#f6efd9" stroke-width="0.5" opacity={0.5 * tw(3.0)} />
    </g>)
}

/// One cumulus cloud, `w` wide, its flat belly at `y`: a mass of puffs swelling to a
/// crown, shaded from a lit top to a darker base, the belly ruled like an engraving.
pub fn cloud(x: f32, y: f32, w: f32, sky: Sky, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed * 7 + 3);
    let stretched = matches!(sky, Sky::Storm | Sky::Smog);
    let h = w * if stretched { rng.range(0.16, 0.22) } else { rng.range(0.26, 0.36) };
    let mut puffs: Vec<(f32, f32, f32)> = Vec::new();
    // the belly: a row of flattened puffs whose bottoms line up
    // packed close enough that they overlap well beyond their radius, tapering at the ends
    let r_avg = h * 0.3;
    let base_n = ((w * 0.84 / (r_avg * 1.1)).ceil() as usize).max(5);
    for i in 0..base_n {
        let u = (i as f32 / (base_n - 1) as f32 - 0.5) * 0.86;
        let taper = 1.0 - 0.55 * (u.abs() / 0.43).powi(2);
        let r = r_avg * rng.range(0.85, 1.15) * taper;
        puffs.push((x + u * w, y - r * 0.92, r));
    }
    // the mass: bigger toward the middle, higher toward the crown
    let mass_n = 7 + (rng.f() * 5.0) as usize;
    for _ in 0..mass_n {
        let u = (rng.f() + rng.f()) * 0.5 - 0.5;
        let bell = (1.0 - (2.0 * u).powi(2)).max(0.0);
        let r = h * (0.22 + 0.3 * bell) * rng.range(0.8, 1.15);
        let cy = y - r - bell * h * rng.range(0.25, 0.55);
        puffs.push((x + u * w * 0.8, cy, r));
    }
    // the crown
    let crown_n = 2 + (rng.f() * 3.0) as usize;
    for _ in 0..crown_n {
        let u = rng.range(-0.18, 0.18);
        let r = h * rng.range(0.26, 0.38);
        puffs.push((x + u * w, y - h * 0.62 - r * 0.5, r));
    }
    // The outline follows the envelope of the puffs, sampled finely and smoothed into soft
    // billows (no scalloped circles), over a nearly flat, slightly ragged base.
    let samples = 30;
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(samples + 8);
    let mut top_y = y;
    for i in 0..=samples {
        let u = i as f32 / samples as f32;
        let px = x - w * 0.49 + u * w * 0.98;
        let mut best = y - h * 0.04;
        for &(cx, cy, r) in &puffs {
            let dx = px - cx;
            if dx.abs() < r {
                let yt = cy - (r * r - dx * dx).sqrt();
                if yt < best {
                    best = yt;
                }
            }
        }
        // small cauliflower bumps on the upper edge
        let bump = (noise(px * 0.06, seed as u32) * 0.5 + 0.5) * h * 0.05;
        let best = best - if best < y - h * 0.1 { bump } else { 0.0 };
        top_y = top_y.min(best);
        pts.push((px, best));
    }
    for k in 0..5 {
        let u = 1.0 - k as f32 / 4.0;
        let px = x - w * 0.47 + u * w * 0.94;
        pts.push((px, y + h * (0.03 + 0.03 * noise(px * 0.05, seed as u32 + 9))));
    }
    let outline = blob(&pts);
    let id = format!("land-cloud-{}-{}", sky_name(sky), seed);
    let clip = format!("{id}-clip");
    let ink = if l.night { 0.12 } else { 0.18 };
    let top_frac = 0.0;
    let _ = top_frac;
    // a highlight along the lit upper edge
    let mut rim = String::new();
    for (i, p) in pts.iter().take(samples + 1).enumerate() {
        if p.1 > y - h * 0.18 {
            continue;
        }
        let _ = write!(rim, "{}{} {}", if rim.is_empty() || i == 0 { "M" } else { "L" }, n(p.0), n(p.1 + 2.2));
    }
    let span = (y + h * 0.1) - top_y;
    svgr!(<g>
        <defs>
            <linearGradient id={id.clone()} gradientUnits="userSpaceOnUse" x1="0" y1={top_y} x2="0" y2={top_y + span}>
                <stop offset="0" stop-color={l.cloud_lit} />
                <stop offset="0.45" stop-color={l.cloud} />
                <stop offset="0.8" stop-color={mix(l.cloud, l.cloud_dark, 0.55)} />
                <stop offset="1" stop-color={l.cloud_dark} />
            </linearGradient>
            <clipPath id={clip.clone()}><path d={outline.clone()} /></clipPath>
        </defs>
        <path d={outline.clone()} fill={format!("url(#{id})")} />
        <g clip-path={format!("url(#{clip})")}>
            <rect x={x - w * 0.6} y={y - h * 0.22} width={w * 1.2} height={h * 0.4} fill="url(#hatch-h)" opacity="0.16" />
        </g>
        <path d={rim} fill="none" stroke={l.cloud_lit} stroke-width="2.0" stroke-linecap="round" opacity="0.55" />
        <path d={outline} fill="none" stroke={INK} stroke-width="0.9" opacity={ink} />
    </g>)
}

/// A drifting band of clouds between `y0` and `y1`; `scale` sets their size.
pub fn clouds(sky: Sky, t: f32, seed: u64, y0: f32, y1: f32, count: usize, scale: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for i in 0..count {
        let w = rng.range(180.0, 420.0) * scale;
        let y = y0 + rng.f() * (y1 - y0);
        let depth = (y - y0) / (y1 - y0).max(1.0);
        let speed = 3.0 + 6.0 * depth;
        let x = wrap(rng.f() * 2000.0 + t * speed, -w, 1620.0 + w);
        out.push(cloud(x, y, w * (0.7 + 0.5 * depth), sky, seed * 31 + i as u64));
    }
    Svgr::from(out)
}

/// A low ceiling of cloud from the top of the plate down to about `bottom`: a ragged,
/// rolling underside drifting with the wind, darker rolls within it and the engraver's
/// ruling across its belly. For storms, smog and grey days.
pub fn overcast(sky: Sky, t: f32, seed: u64, bottom: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let deck = format!("M-40 -40H1660V{}H-40Z", n(bottom - 26.0));
    let mut under = String::new();
    let mut rolls = String::new();
    let drift = t * 9.0;
    // the scalloped underside, right to left, drifting
    let mut x = 1680.0;
    while x > -60.0 {
        let r = rng.range(22.0, 58.0);
        let y = bottom - 30.0 + rng.range(-14.0, 18.0);
        circ(&mut under, wrap(x - drift, -60.0, 1680.0), y, r);
        x -= r * 0.9;
    }
    for _ in 0..9 {
        let rx = wrap(rng.f() * 1700.0 - drift * 1.4, -100.0, 1720.0);
        let ry = rng.range(0.15, 0.8) * (bottom - 40.0);
        ell(&mut rolls, rx, ry, rng.range(120.0, 320.0), rng.range(16.0, 34.0));
    }
    let mut torn = String::new();
    for _ in 0..12 {
        let tx = wrap(rng.f() * 1700.0 - drift * 2.2, -120.0, 1740.0);
        let ty = bottom + rng.range(-10.0, 50.0);
        let w = rng.range(60.0, 180.0);
        let _ = write!(torn, "M{} {}q{} {} {} 0q{} {} {} 0Z", n(tx), n(ty), n(w * 0.5), n(-rng.range(6.0, 14.0)), n(w), n(-w * 0.5), n(rng.range(3.0, 7.0)), n(-w));
    }
    svgr!(<g>
        <path d={deck.clone()} fill={l.cloud} />
        <path d={under.clone()} fill={l.cloud} />
        <path d={under.clone()} fill={l.cloud_dark} opacity="0.55" transform="translate(0 6)" />
        <path d={rolls} fill={l.cloud_dark} opacity="0.5" />
        <path d={deck} fill="url(#hatch-h)" opacity="0.22" />
        <path d={under} fill="url(#hatch-h2)" opacity="0.25" />
        <path d={torn} fill={l.cloud_dark} opacity="0.7" />
    </g>)
}

/// Rain falling in slanted streaks over `area` (x, y, w, h), with hatched curtains of it
/// further off; `slant` is how far a streak leans per unit fallen (wind).
pub fn rain(sky: Sky, t: f32, seed: u64, area: (f32, f32, f32, f32), slant: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let (ax, ay, aw, ah) = area;
    let mut near = String::new();
    let mut fine = String::new();
    let count = (aw * ah / 2200.0) as usize;
    for i in 0..count {
        let x = ax + rng.f() * aw;
        let speed = rng.range(700.0, 1000.0);
        let y0 = rng.f() * ah;
        let fall = (y0 + t * speed).rem_euclid(ah);
        let len = rng.range(14.0, 34.0);
        let px = wrap(x + fall * slant, ax, ax + aw);
        let target = if i % 3 == 0 { &mut near } else { &mut fine };
        let _ = write!(target, "M{} {}l{} {}", n(px), n(ay + fall), n(len * slant), n(len));
    }
    let mut curtains = String::new();
    for _ in 0..4 {
        let cx = ax + rng.f() * aw;
        let w = rng.range(80.0, 220.0);
        let lean = ah * slant;
        let _ = write!(curtains, "M{} {}h{}l{} {}h{}Z", n(cx), n(ay), n(w), n(lean), n(ah), n(-w * 1.2));
    }
    svgr!(<g>
        <path d={curtains} fill="url(#hatch-v)" opacity="0.18" />
        <path d={fine} stroke={l.cloud_lit} stroke-width="0.8" opacity="0.35" />
        <path d={near} stroke={lt(l.cloud_lit, 0.3)} stroke-width="1.2" opacity="0.45" />
    </g>)
}

/// The sun in its haze; dimmed to a disc in smog.
pub fn sun(x: f32, y: f32, r: f32, sky: Sky, t: f32) -> Svgr<'static> {
    let l = light(sky);
    let id = format!("land-sun-{}", sky_name(sky));
    let mut rays = String::new();
    if sky != Sky::Smog && sky != Sky::Storm {
        for i in 0..16 {
            let a = (i as f32 * 22.5 + t * 1.5).to_radians();
            let (s, c) = a.sin_cos();
            let len = r * if i % 2 == 0 { 3.2 } else { 2.3 };
            let _ = write!(rays, "M{} {}L{} {}L{} {}Z", n(x + c * r * 1.15 - s * 1.6), n(y + s * r * 1.15 + c * 1.6), n(x + c * len), n(y + s * len), n(x + c * r * 1.15 + s * 1.6), n(y + s * r * 1.15 - c * 1.6));
        }
    }
    let disc = if sky == Sky::Smog { 0.75 } else { 1.0 };
    svgr!(<g>
        <defs>
            <radialGradient id={id.clone()}>
                <stop offset="0" stop-color={l.sun} stop-opacity="0.9" />
                <stop offset="0.25" stop-color={l.sun} stop-opacity="0.35" />
                <stop offset="1" stop-color={l.low} stop-opacity="0" />
            </radialGradient>
        </defs>
        <circle cx={x} cy={y} r={r * 6.0} fill={format!("url(#{id})")} />
        <path d={rays} fill={l.sun} opacity="0.22" />
        <circle cx={x} cy={y} r={r} fill={l.sun} opacity={disc} stroke={INK} stroke-width="0.8" stroke-opacity="0.3" />
        <circle cx={x - r * 0.25} cy={y - r * 0.25} r={r * 0.55} fill="#ffffff" opacity="0.35" />
    </g>)
}

/// The moon with craters, a little shadow on her far side, and her halo.
pub fn moon(x: f32, y: f32, r: f32, glow: f32) -> Svgr<'static> {
    let mut craters = String::new();
    for (dx, dy, k) in [(-0.32, -0.18, 0.2), (0.22, 0.3, 0.14), (0.36, -0.36, 0.09), (-0.1, 0.42, 0.11), (0.05, -0.02, 0.07), (-0.45, 0.2, 0.08)] {
        circ(&mut craters, x + dx * r, y + dy * r, k * r);
    }
    let shadow = format!(
        "M{} {} A{} {} 0 0 1 {} {} A{} {} 0 0 0 {} {} Z",
        n(x), n(y - r), n(r), n(r), n(x), n(y + r), n(r * 0.72), n(r), n(x), n(y - r)
    );
    svgr!(<g>
        <circle cx={x} cy={y} r={r * 5.0} fill="url(#glow-white)" opacity={0.28 * glow} />
        <circle cx={x} cy={y} r={r * 1.8} fill="url(#glow-white)" opacity={0.35 * glow} />
        <circle cx={x} cy={y} r={r} fill="#f3ead2" stroke={INK} stroke-width="0.8" stroke-opacity="0.4" />
        <path d={craters} fill="#d8cbab" />
        <path d={shadow} fill="#8f8a7a" opacity="0.22" />
    </g>)
}

// --------------------------------------------------------------------------- smoke

/// A plume of smoke rising from (x, y), leaning with `wind`.
pub fn plume(x: f32, y: f32, t: f32, seed: u32, scale: f32, color: &str, opacity: f32, wind: f32) -> Svgr<'static> {
    let mut sets = [String::new(), String::new(), String::new()];
    let mut halos = [String::new(), String::new(), String::new()];
    for i in 0..16 {
        let life = 10.0;
        let age = (t + i as f32 * life / 16.0 + seed as f32 * 0.37).rem_euclid(life) / life;
        let px = x + noise(age * 3.0 + i as f32, seed) * 22.0 * scale + age * 110.0 * scale * wind;
        let py = y - age * 240.0 * scale;
        let r = (6.0 + age * 46.0) * scale;
        let band = if age < 0.33 { 0 } else if age < 0.66 { 1 } else { 2 };
        circ(&mut sets[band], px, py, r * 0.8);
        circ(&mut halos[band], px, py, r * 1.15);
    }
    let [a, b, c] = sets;
    let [ha, hb, hc] = halos;
    svgr!(<g fill={color.to_owned()}>
        <path d={ha} opacity={opacity * 0.22} />
        <path d={hb} opacity={opacity * 0.15} />
        <path d={hc} opacity={opacity * 0.08} />
        <path d={a} opacity={opacity * 0.4} />
        <path d={b} opacity={opacity * 0.26} />
        <path d={c} opacity={opacity * 0.13} />
    </g>)
}

// ---------------------------------------------------------------------------- cities

#[derive(Debug, Clone, Copy)]
struct Layer {
    base: f32,
    tall: f32,
    haze: f32,
    detail: f32,
}

/// A city across the whole plate in three depths (far towers in haze, the middle
/// distance with its windows, near rooftops with chimneys and smoke). `horizon` is where the
/// far layer stands; `scale` sizes everything; `reflect` mirrors the city in water below.
pub fn city(era: Era, sky: Sky, t: f32, seed: u64, horizon: f32, scale: f32, reflect: bool) -> Svgr<'static> {
    let l = light(sky);
    let layers = [
        Layer { base: horizon, tall: 190.0 * scale, haze: 0.74, detail: 0.3 },
        Layer { base: horizon + 14.0 * scale, tall: 130.0 * scale, haze: 0.48, detail: 0.7 },
        Layer { base: horizon + 34.0 * scale, tall: 78.0 * scale, haze: 0.22, detail: 1.0 },
    ];
    let mut out = Vec::new();
    if l.night || l.lit > 0.4 {
        // the city's own light thrown up into the haze over it
        out.push(svgr!(<ellipse cx="810" cy={horizon - 30.0 * scale} rx="1050" ry={170.0 * scale} fill="url(#glow-gold)" opacity={if l.night { 0.22 } else { 0.12 }} />));
    }
    for (k, layer) in layers.iter().enumerate() {
        out.push(city_layer(era, &l, t, seed * 13 + k as u64, layer, scale, reflect && k == 2));
    }
    Svgr::from(out)
}

fn city_layer(era: Era, l: &Light, t: f32, seed: u64, layer: &Layer, scale: f32, reflect: bool) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let base_colors: [&str; 3] = match era {
        Era::Old => ["#5d4c40", "#6e5a49", "#4c4038"],
        Era::Drowned => ["#4d5864", "#5e6873", "#3d4650"],
        Era::Mended => ["#8a7c68", "#9c8e78", "#6f7a74"],
    };
    // at night the near blocks go to silhouette and the far ones into the city's glow
    let tone: Vec<String> = base_colors.iter().map(|c| far(&if l.night { dk(c, 0.55) } else { (*c).to_owned() }, l, layer.haze)).collect();
    let mut bodies = [String::new(), String::new(), String::new()];
    let mut roofs = String::new();
    let mut lines = String::new();
    let mut lit = String::new();
    let mut dark_w = String::new();
    let mut green = String::new();
    let mut solar = String::new();
    let mut flood = String::new();
    let mut smokes = Vec::new();
    let mut turbines = Vec::new();
    let mut domes = 0;
    let window = |rng: &mut Rng, lit: &mut String, dark_w: &mut String, x: f32, y: f32, w: f32, h: f32| {
        if rng.f() < l.lit * 0.85 {
            rect(lit, x, y, w, h);
        } else {
            rect(dark_w, x, y, w, h);
        }
    };
    let mut x = -60.0 + rng.f() * 30.0;
    while x < 1680.0 {
        let kind = rng.f();
        let w = rng.range(28.0, 86.0) * scale * (0.6 + 0.4 * layer.detail);
        let b = layer.base;
        let shade = (rng.next_u64() % 3) as usize;
        match era {
            Era::Old => {
                if kind < 0.07 && domes == 0 && layer.haze > 0.4 {
                    // a domed church: drum, dome, lantern, cross
                    domes += 1;
                    let dw = w * 1.6;
                    let top = b - layer.tall * 0.62;
                    rect(&mut bodies[shade], x, top + dw * 0.32, dw, b - top - dw * 0.32);
                    let _ = write!(roofs, "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z", n(x + dw * 0.1), n(top + dw * 0.34), n(x + dw * 0.1), n(top - dw * 0.18), n(x + dw * 0.9), n(top - dw * 0.18), n(x + dw * 0.9), n(top + dw * 0.34), n(x + dw * 0.7), n(top + dw * 0.36), n(x + dw * 0.3), n(top + dw * 0.36), n(x + dw * 0.1), n(top + dw * 0.34));
                    rect(&mut roofs, x + dw * 0.44, top - dw * 0.34, dw * 0.12, dw * 0.22);
                    seg(&mut lines, (x + dw * 0.5, top - dw * 0.34), (x + dw * 0.5, top - dw * 0.5));
                    seg(&mut lines, (x + dw * 0.45, top - dw * 0.45), (x + dw * 0.55, top - dw * 0.45));
                    for c in 0..6 {
                        rect(&mut dark_w, x + dw * (0.16 + c as f32 * 0.12), top + dw * 0.42, dw * 0.05, dw * 0.12);
                    }
                    x += dw;
                    continue;
                } else if kind < 0.16 {
                    // a church: nave and spire with louvres
                    let top = b - layer.tall * rng.range(0.4, 0.55);
                    rect(&mut bodies[shade], x, top + w * 0.2, w * 0.5, b - top - w * 0.2);
                    let _ = write!(roofs, "M{} {}L{} {}L{} {}Z", n(x - w * 0.03), n(top + w * 0.22), n(x + w * 0.25), n(top - layer.tall * 0.45), n(x + w * 0.53), n(top + w * 0.22));
                    rect(&mut dark_w, x + w * 0.2, top + w * 0.32, w * 0.1, w * 0.2);
                    rect(&mut bodies[(shade + 1) % 3], x + w * 0.5, b - layer.tall * 0.28, w * 0.7, layer.tall * 0.28);
                    let _ = write!(roofs, "M{} {}L{} {}L{} {}Z", n(x + w * 0.48), n(b - layer.tall * 0.28), n(x + w * 0.85), n(b - layer.tall * 0.42), n(x + w * 1.22), n(b - layer.tall * 0.28));
                    x += w * 1.2;
                    continue;
                } else if kind < 0.24 {
                    // a factory chimney with its smoke
                    let top = b - layer.tall * rng.range(0.7, 1.0);
                    let cw = w * 0.22;
                    let _ = write!(bodies[shade], "M{} {}L{} {}L{} {}L{} {}Z", n(x), n(b), n(x + cw * 0.18), n(top), n(x + cw * 0.82), n(top), n(x + cw), n(b));
                    rect(&mut roofs, x + cw * 0.05, top - 3.0 * scale, cw * 0.9, 3.0 * scale);
                    if layer.detail > 0.5 {
                        smokes.push((x + cw * 0.5, top - 3.0 * scale, rng.next_u64() as u32 % 97));
                    }
                    rect(&mut bodies[(shade + 1) % 3], x + cw, b - layer.tall * 0.3, w * 0.9, layer.tall * 0.3);
                    for c in 0..((w * 0.9 / (9.0 * scale)) as usize) {
                        window(&mut rng, &mut lit, &mut dark_w, x + cw + 3.0 * scale + c as f32 * 9.0 * scale, b - layer.tall * 0.22, 4.0 * scale, 6.0 * scale);
                    }
                    x += cw + w * 0.9;
                    continue;
                } else if kind < 0.3 && layer.detail > 0.6 {
                    // a gasometer: a drum inside a lattice frame
                    let gw = w * 1.1;
                    let gh = layer.tall * 0.42;
                    rect(&mut bodies[shade], x + gw * 0.08, b - gh * 0.8, gw * 0.84, gh * 0.8);
                    for c in 0..6 {
                        let cx = x + gw * c as f32 / 5.0;
                        seg(&mut lines, (cx, b), (cx, b - gh));
                    }
                    for r in 1..4 {
                        seg(&mut lines, (x, b - gh * r as f32 / 3.0), (x + gw, b - gh * r as f32 / 3.0));
                    }
                    for c in 0..5 {
                        let cx = x + gw * c as f32 / 5.0;
                        seg(&mut lines, (cx, b - gh * 0.33), (cx + gw / 5.0, b - gh * 0.66));
                    }
                    x += gw + 4.0;
                    continue;
                }
                // a terrace house: pitched roof, chimney stack with pots, windows
                let floors = rng.range(2.0, 4.0).floor();
                let fh = (layer.tall * 0.22).max(9.0 * scale);
                let top = b - floors * fh;
                rect(&mut bodies[shade], x, top, w, b - top);
                let ridge = top - w * rng.range(0.18, 0.3);
                let _ = write!(roofs, "M{} {}L{} {}L{} {}L{} {}Z", n(x - 1.0), n(top), n(x + w * 0.2), n(ridge), n(x + w * 0.8), n(ridge), n(x + w + 1.0), n(top));
                if layer.detail > 0.6 {
                    // slates
                    let mut sy = ridge + 3.0 * scale;
                    while sy < top - 1.0 {
                        let u = (sy - ridge) / (top - ridge);
                        seg(&mut lines, (x + w * 0.2 * (1.0 - u), sy), (x + w * (0.8 + 0.2 * u), sy));
                        sy += 3.0 * scale;
                    }
                }
                let stack_x = x + w * rng.range(0.25, 0.7);
                let sh = 12.0 * scale * (0.6 + layer.detail * 0.4);
                rect(&mut bodies[(shade + 2) % 3], stack_x, ridge - sh, 9.0 * scale, sh + (top - ridge) * 0.5);
                rect(&mut roofs, stack_x - 1.0 * scale, ridge - sh - 2.0 * scale, 11.0 * scale, 2.0 * scale);
                for p in 0..3 {
                    rect(&mut roofs, stack_x + (0.6 + p as f32 * 2.8) * scale, ridge - sh - 5.5 * scale, 2.0 * scale, 3.5 * scale);
                }
                if layer.detail > 0.9 && rng.f() < 0.45 {
                    smokes.push((stack_x + 4.5 * scale, ridge - sh - 6.0 * scale, rng.next_u64() as u32 % 97));
                }
                let cols = ((w - 6.0 * scale) / (11.0 * scale)).max(1.0) as usize;
                for f in 0..floors as usize {
                    for c in 0..cols {
                        let wx = x + 5.0 * scale + c as f32 * 11.0 * scale;
                        let wy = top + 3.5 * scale + f as f32 * fh;
                        window(&mut rng, &mut lit, &mut dark_w, wx, wy, 5.0 * scale, fh * 0.55);
                    }
                }
                x += w + rng.f() * 2.0;
            }
            Era::Drowned => {
                if kind < 0.12 && layer.haze > 0.4 {
                    // offshore turbines stand in the far water
                    turbines.push((x + w * 0.5, b, layer.tall * rng.range(0.75, 1.0), layer.haze));
                    x += w * 0.8;
                    continue;
                }
                let tower = kind < 0.6;
                let height = if tower { layer.tall * rng.range(0.55, 1.15) } else { layer.tall * rng.range(0.25, 0.45) };
                let top = b - height;
                rect(&mut bodies[shade], x, top, w, height);
                if tower {
                    // mullions and floor bands of glass towers, a few floors still lit
                    let floors = (height / (8.0 * scale)) as usize;
                    for f in 0..floors {
                        let fy = top + 3.0 * scale + f as f32 * 8.0 * scale;
                        if fy > b - 6.0 * scale {
                            break;
                        }
                        if rng.f() < l.lit * 0.5 + 0.08 {
                            let lit_w = w * rng.range(0.2, 0.9);
                            rect(&mut lit, x + 2.0 * scale + rng.f() * (w - lit_w - 4.0 * scale).max(0.0), fy, lit_w, 4.0 * scale);
                        } else if layer.detail > 0.5 {
                            seg(&mut lines, (x + 1.0, fy + 4.5 * scale), (x + w - 1.0, fy + 4.5 * scale));
                        }
                    }
                    if layer.detail > 0.6 {
                        let mut mx = x + 6.0 * scale;
                        while mx < x + w - 2.0 {
                            seg(&mut lines, (mx, top + 2.0), (mx, b));
                            mx += 6.0 * scale;
                        }
                    }
                    // a mast or a broken crown
                    if rng.f() < 0.4 {
                        rect(&mut roofs, x + w * 0.45, top - 22.0 * scale, 2.0 * scale, 22.0 * scale);
                    } else if rng.f() < 0.3 {
                        let _ = write!(roofs, "M{} {}L{} {}L{} {}L{} {}Z", n(x), n(top), n(x + w * 0.3), n(top - 8.0 * scale), n(x + w * 0.55), n(top - 2.0 * scale), n(x + w), n(top - 10.0 * scale));
                    }
                } else {
                    // an older block, its lower windows dark below the flood line
                    let rows = (height / (11.0 * scale)) as usize;
                    let cols = ((w - 4.0 * scale) / (10.0 * scale)).max(1.0) as usize;
                    for r in 0..rows {
                        for c in 0..cols {
                            let wx = x + 4.0 * scale + c as f32 * 10.0 * scale;
                            let wy = top + 4.0 * scale + r as f32 * 11.0 * scale;
                            if wy > b - 14.0 * scale {
                                rect(&mut dark_w, wx, wy, 5.0 * scale, 6.0 * scale);
                            } else {
                                window(&mut rng, &mut lit, &mut dark_w, wx, wy, 5.0 * scale, 6.0 * scale);
                            }
                        }
                    }
                }
                // the flood marks: pale tide lines on every wall
                if layer.detail > 0.5 {
                    for m in 0..3 {
                        let fy = b - (4.0 + m as f32 * 5.0) * scale;
                        seg(&mut flood, (x, fy), (x + w, fy));
                    }
                }
                x += w + rng.range(2.0, 14.0) * scale;
            }
            Era::Mended => {
                if kind < 0.3 {
                    // a slender tower with planted terraces and a small turbine
                    let height = layer.tall * rng.range(0.75, 1.25);
                    let top = b - height;
                    let tw = w * 0.55;
                    let _ = write!(bodies[shade], "M{} {}L{} {}L{} {}L{} {}Z", n(x), n(b), n(x + tw * 0.15), n(top), n(x + tw * 0.85), n(top), n(x + tw), n(b));
                    let steps = (height / (22.0 * scale)) as usize;
                    for s in 1..steps {
                        let sy = top + s as f32 * 22.0 * scale;
                        let inset = tw * 0.15 * (1.0 - s as f32 / steps as f32);
                        let _ = write!(green, "M{} {}q{} {} {} 0q{} {} {} 0Z", n(x + inset - 2.0), n(sy), n(tw * 0.25), n(-7.0 * scale), n(tw * 0.5), n(tw * 0.25), n(-6.0 * scale), n(tw * 0.5 - 2.0 * inset + 4.0));
                        if rng.f() < l.lit + 0.1 {
                            rect(&mut lit, x + inset + 3.0, sy + 4.0 * scale, tw - 2.0 * inset - 6.0, 4.0 * scale);
                        } else {
                            seg(&mut lines, (x + inset, sy + 8.0 * scale), (x + tw - inset, sy + 8.0 * scale));
                        }
                    }
                    rect(&mut roofs, x + tw * 0.47, top - 26.0 * scale, 1.6 * scale, 26.0 * scale);
                    if layer.detail > 0.6 {
                        turbines.push((x + tw * 0.5, top - 20.0 * scale, 18.0 * scale, -1.0));
                    }
                    x += tw + rng.range(4.0, 16.0) * scale;
                    continue;
                }
                // houses and blocks with green or solar roofs
                let floors = rng.range(2.0, 5.0).floor();
                let fh = (layer.tall * 0.18).max(9.0 * scale);
                let top = b - floors * fh;
                rect(&mut bodies[shade], x, top, w, b - top);
                if rng.f() < 0.5 {
                    let ridge = top - w * 0.22;
                    let _ = write!(solar, "M{} {}L{} {}L{} {}L{} {}Z", n(x - 1.0), n(top), n(x + w * 0.2), n(ridge), n(x + w * 0.8), n(ridge), n(x + w + 1.0), n(top));
                    if layer.detail > 0.6 {
                        let mut sx = x + w * 0.24;
                        while sx < x + w * 0.8 {
                            seg(&mut lines, (sx, ridge + 1.0), (sx - w * 0.05, top - 1.0));
                            sx += 6.0 * scale;
                        }
                        let my = (ridge + top) * 0.5;
                        seg(&mut lines, (x + w * 0.1, my), (x + w * 0.9, my));
                    }
                } else {
                    let _ = write!(green, "M{} {}q{} {} {} {}q{} {} {} {}q{} {} {} {}Z", n(x - 1.0), n(top + 1.0), n(w * 0.2), n(-9.0 * scale), n(w * 0.38), n(-4.0 * scale), n(w * 0.2), n(-8.0 * scale), n(w * 0.38), n(0.0), n(w * 0.14), n(-5.0 * scale), n(w * 0.26), n(4.0 * scale));
                }
                let cols = ((w - 6.0 * scale) / (11.0 * scale)).max(1.0) as usize;
                for f in 0..floors as usize {
                    for c in 0..cols {
                        let wx = x + 5.0 * scale + c as f32 * 11.0 * scale;
                        let wy = top + 3.5 * scale + f as f32 * fh;
                        window(&mut rng, &mut lit, &mut dark_w, wx, wy, 5.0 * scale, fh * 0.55);
                    }
                }
                x += w + rng.range(0.0, 6.0) * scale;
            }
        }
    }
    let ink_op = 0.25 + 0.55 * (1.0 - layer.haze);
    let roof_c = match era {
        Era::Old => far("#3d3330", l, layer.haze),
        Era::Drowned => far("#2f363e", l, layer.haze),
        Era::Mended => far("#5c5048", l, layer.haze),
    };
    let window_lit = mix(l.window, l.haze, layer.haze * 0.4);
    let window_dark = far("#1c1f24", l, layer.haze * 0.8);
    let [b0, b1, b2] = bodies;
    let body_all = format!("{b0}{b1}{b2}");
    let smoke: Vec<Svgr> = smokes
        .iter()
        .map(|(sx, sy, s)| plume(*sx, *sy, t, *s, 0.35 * scale, &far("#77706a", l, layer.haze * 0.6), 0.5, 0.5))
        .collect();
    let turb: Vec<Svgr> = turbines
        .iter()
        .map(|(tx, ty, th, hz)| {
            if *hz < 0.0 {
                turbine(*tx, *ty + *th * 0.0, *th, t, if l.night { Sky::Night } else { Sky::Day }, layer.haze, (*tx as u64) % 31)
            } else {
                turbine(*tx, *ty, *th, t, if l.night { Sky::Night } else { Sky::Day }, *hz, (*tx as u64) % 31)
            }
        })
        .collect();
    let reflection = if reflect {
        svgr!(<g transform={format!("translate(0 {}) scale(1 -1)", n(2.0 * layer.base))} opacity="0.28">
            <path d={body_all.clone()} fill={tone[1].clone()} />
            <path d={lit.clone()} fill={window_lit.clone()} />
        </g>)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        {reflection}
        {turb}
        <path d={b0} fill={tone[0].clone()} />
        <path d={b1} fill={tone[1].clone()} />
        <path d={b2} fill={tone[2].clone()} />
        <path d={body_all.clone()} fill="url(#hatch-2)" opacity={0.12 * layer.detail} />
        <path d={body_all} fill="none" stroke={INK} stroke-width={0.9 * scale} opacity={ink_op} />
        <path d={roofs} fill={roof_c} stroke={INK} stroke-width={0.6 * scale} stroke-opacity={ink_op} />
        <path d={solar} fill={far("#3b4fa8", l, layer.haze)} stroke={INK} stroke-width={0.6 * scale} stroke-opacity={ink_op} />
        <path d={green} fill={far("#5f8a46", l, layer.haze)} stroke={INK} stroke-width={0.5 * scale} stroke-opacity={ink_op} />
        <path d={lines} fill="none" stroke={far("#1d1a18", l, layer.haze * 0.7)} stroke-width={0.5 * scale} opacity={0.6} />
        <path d={dark_w} fill={window_dark} />
        <path d={lit} fill={window_lit} />
        <path d={flood} fill="none" stroke={far("#d9d2c0", l, layer.haze * 0.5)} stroke-width={0.8 * scale} opacity="0.5" />
        {smoke}
    </g>)
}

/// A wind turbine standing on `base`, `height` tall at the hub, blades turning;
/// `haze` fades it into the distance.
pub fn turbine(x: f32, base: f32, height: f32, t: f32, sky: Sky, haze: f32, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let body = far("#d9d6cc", &l, haze);
    let shade = far("#8e8b84", &l, haze);
    let hub = (x, base - height);
    let angle = t * (18.0 + (seed % 7) as f32 * 3.0) + seed as f32 * 40.0;
    let r = height * 0.42;
    let mut blades = String::new();
    for k in 0..3 {
        let a = (angle + k as f32 * 120.0).to_radians();
        let (s, c) = a.sin_cos();
        let tip = (hub.0 + s * r, hub.1 - c * r);
        let side = (c * r * 0.05, s * r * 0.05);
        let _ = write!(blades, "M{} {}Q{} {} {} {}Q{} {} {} {}Z", n(hub.0 + side.0), n(hub.1 + side.1), n(hub.0 + s * r * 0.5 + side.0 * 1.6), n(hub.1 - c * r * 0.5 + side.1 * 1.6), n(tip.0), n(tip.1), n(hub.0 + s * r * 0.5 - side.0 * 0.2), n(hub.1 - c * r * 0.5 - side.1 * 0.2), n(hub.0 - side.0 * 0.4), n(hub.1 - side.1 * 0.4));
    }
    let tw = (height * 0.035).max(1.0);
    let tower = format!("M{} {}L{} {}L{} {}L{} {}Z", n(x - tw), n(base), n(x - tw * 0.45), n(hub.1), n(x + tw * 0.45), n(hub.1), n(x + tw), n(base));
    let blink = if l.night && (t * 1.2 + seed as f32).rem_euclid(2.0) < 0.5 {
        svgr!(<g>
            <circle cx={hub.0} cy={hub.1 - tw} r={tw * 4.0} fill="url(#glow-red)" opacity="0.8" />
            <circle cx={hub.0} cy={hub.1 - tw} r={tw * 0.7} fill="#ff6a4a" />
        </g>)
    } else {
        Svgr::default()
    };
    let ink = 0.3 + 0.5 * (1.0 - haze);
    svgr!(<g>
        <path d={tower} fill={body.clone()} stroke={INK} stroke-width="0.6" stroke-opacity={ink} />
        <path d={format!("M{} {}L{} {}", n(x + tw * 0.2), n(base), n(x + tw * 0.1), n(hub.1))} stroke={shade.clone()} stroke-width={tw * 0.6} />
        <path d={format!("M{} {}h{}v{}h{}Z", n(hub.0 - tw * 2.2), n(hub.1 - tw * 1.1), n(tw * 3.6), n(tw * 2.0), n(-tw * 3.6))} fill={body.clone()} stroke={INK} stroke-width="0.5" stroke-opacity={ink} />
        <path d={blades} fill={body} stroke={INK} stroke-width="0.5" stroke-opacity={ink} />
        <circle cx={hub.0} cy={hub.1} r={tw * 0.9} fill={shade} />
        {blink}
    </g>)
}

/// Long, low data halls glowing at night, their fans and their steam.
pub fn data_halls(x0: f32, x1: f32, base: f32, scale: f32, t: f32, sky: Sky, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let s = scale;
    let mut bodies = [String::new(), String::new()];
    let mut seams = String::new();
    let mut louvres = String::new();
    let mut plinth = String::new();
    let mut roofs = String::new();
    let mut units = String::new();
    let mut fans = String::new();
    let mut strips = String::new();
    let mut doors = String::new();
    let mut stacks = String::new();
    let mut beacons = Vec::new();
    let mut steam = Vec::new();
    let mut x = x0;
    let mut i = 0;
    while x < x1 {
        let w = rng.range(170.0, 300.0) * s;
        let h = rng.range(26.0, 40.0) * s;
        let top = base - h;
        rect(&mut bodies[i % 2], x, top, w, h);
        rect(&mut plinth, x, base - 4.0 * s, w, 4.0 * s);
        rect(&mut roofs, x - 2.0 * s, top - 3.0 * s, w + 4.0 * s, 3.0 * s);
        // cladding panels and louvre bands
        let mut sx = x + 9.0 * s;
        while sx < x + w - 2.0 {
            let _ = write!(seams, "M{} {}V{}", n(sx), n(top), n(base - 4.0 * s));
            sx += 9.0 * s;
        }
        for r in 0..3 {
            let y = top + h * (0.52 + 0.1 * r as f32);
            let _ = write!(louvres, "M{} {}H{}", n(x + 3.0 * s), n(y), n(x + w - 3.0 * s));
        }
        // the glowing band under the eaves, broken by piers
        let mut bx = x + 5.0 * s;
        while bx < x + w - 12.0 * s {
            let bw = rng.range(26.0, 48.0) * s;
            rect(&mut strips, bx, top + 5.0 * s, bw.min(x + w - 5.0 * s - bx), 2.6 * s);
            bx += bw + 5.0 * s;
        }
        // loading doors
        for _ in 0..(1 + (rng.next_u64() % 2) as usize) {
            let dx = x + w * rng.range(0.1, 0.85);
            rect(&mut doors, dx, base - 14.0 * s, 12.0 * s, 10.0 * s);
        }
        // cooling units on the roof, each with two fans
        let mut ux = x + 8.0 * s;
        while ux < x + w - 24.0 * s {
            rect(&mut units, ux, top - 10.0 * s, 18.0 * s, 7.0 * s);
            ell(&mut fans, ux + 5.0 * s, top - 10.0 * s, 3.4 * s, 1.1 * s);
            ell(&mut fans, ux + 13.0 * s, top - 10.0 * s, 3.4 * s, 1.1 * s);
            ux += 24.0 * s;
        }
        // an exhaust stack with a beacon, and its steam
        if rng.f() < 0.7 {
            let stx = x + w * rng.range(0.15, 0.85);
            let sth = rng.range(26.0, 46.0) * s;
            rect(&mut stacks, stx - 3.0 * s, top - sth, 6.0 * s, sth);
            let blink = ((t * 0.8 + i as f32 * 0.37).rem_euclid(1.0) < 0.25) as i32 as f32;
            beacons.push((stx, top - sth - 2.0 * s, blink));
            steam.push((stx, top - sth, rng.next_u64() as u32 % 50));
        }
        x += w + rng.range(18.0, 46.0) * s;
        i += 1;
    }
    // the fence and its lamps along the front
    let mut fence = String::new();
    let fence_y = base + 16.0 * s;
    let fence_h = 12.0 * s;
    let mut fx = x0 - 20.0 * s;
    while fx < x1 + 20.0 * s {
        let _ = write!(fence, "M{} {}v{}", n(fx), n(fence_y), n(-fence_h));
        fx += 14.0 * s;
    }
    let _ = write!(fence, "M{} {}H{}M{} {}H{}", n(x0 - 20.0 * s), n(fence_y - fence_h), n(x1 + 20.0 * s), n(x0 - 20.0 * s), n(fence_y - fence_h * 0.45), n(x1 + 20.0 * s));
    let mesh = format!("M{} {}H{}V{}H{}Z", n(x0 - 20.0 * s), n(fence_y - fence_h), n(x1 + 20.0 * s), n(fence_y), n(x0 - 20.0 * s));
    let mut lamps = Vec::new();
    let mut lx = x0 + 60.0 * s;
    while lx < x1 {
        let ly = fence_y - 34.0 * s;
        lamps.push(svgr!(<g>
            <path d={format!("M{} {}V{}h{}", n(lx), n(fence_y), n(ly), n(6.0 * s))} fill="none" stroke="#24262a" stroke-width={1.6 * s} />
            <ellipse cx={lx + 6.0 * s} cy={fence_y + 4.0 * s} rx={30.0 * s} ry={7.0 * s} fill="url(#glow-white)" opacity={if l.night { 0.5 } else { 0.0 }} />
            <circle cx={lx + 6.0 * s} cy={ly + 1.5 * s} r={10.0 * s} fill="url(#glow-white)" opacity={if l.night { 0.8 } else { 0.0 }} />
            <circle cx={lx + 6.0 * s} cy={ly + 1.5 * s} r={1.6 * s} fill="#f2f6ff" />
        </g>));
        lx += 220.0 * s;
    }
    let pulse = 0.65 + 0.35 * (t * 1.7).sin();
    let strip_c = if l.night { "#7ff0ff" } else { "#9fd6dc" };
    let glow = if l.night {
        svgr!(<g>
            <ellipse cx={(x0 + x1) * 0.5} cy={base - 60.0 * s} rx={(x1 - x0) * 0.62} ry={130.0 * s} fill="url(#glow-blue)" opacity={0.35 + 0.1 * pulse} />
            <path d={strips.clone()} stroke="#7ff0ff" stroke-width={8.0 * s} opacity={0.2 * pulse} fill="none" />
            <ellipse cx={(x0 + x1) * 0.5} cy={base + 10.0 * s} rx={(x1 - x0) * 0.55} ry={22.0 * s} fill="url(#glow-blue)" opacity="0.4" />
        </g>)
    } else {
        Svgr::default()
    };
    let beacon_svg: Vec<Svgr> = beacons
        .iter()
        .map(|(bx, by, on)| {
            svgr!(<g>
                <circle cx={*bx} cy={*by} r={7.0 * s} fill="url(#glow-red)" opacity={on * 0.9} />
                <circle cx={*bx} cy={*by} r={1.5 * s} fill={if *on > 0.5 { "#ff5a4a" } else { "#5a2622" }} />
            </g>)
        })
        .collect();
    let plumes: Vec<Svgr> = steam.iter().map(|(sx, sy, sd)| plume(*sx, *sy, t, *sd, 0.3 * s, &lt(l.haze, 0.45), 0.5, 0.6)).collect();
    let [b0, b1] = bodies;
    let clad = far("#2e353d", &l, 0.3);
    svgr!(<g>
        {glow}
        {plumes}
        <path d={stacks} fill={far("#3a4048", &l, 0.3)} stroke={INK} stroke-width={0.6 * s} />
        <path d={b0} fill={clad.clone()} stroke={INK} stroke-width={0.8 * s} />
        <path d={b1} fill={lt(&clad, 0.05)} stroke={INK} stroke-width={0.8 * s} />
        <path d={seams} stroke={dk(&clad, 0.3)} stroke-width={0.5 * s} opacity="0.7" />
        <path d={louvres} stroke={lt(&clad, 0.12)} stroke-width={0.9 * s} opacity="0.6" />
        <path d={plinth} fill={dk(&clad, 0.35)} />
        <path d={roofs} fill={far("#1d2228", &l, 0.3)} />
        <path d={units} fill={far("#4a535c", &l, 0.3)} stroke={INK} stroke-width={0.5 * s} />
        <path d={fans} fill="#15181c" />
        <path d={doors} fill={if l.night { "#cfe9f0" } else { "#20262c" }} opacity={if l.night { 0.7 } else { 1.0 }} stroke={INK} stroke-width={0.5 * s} />
        <path d={strips} fill={strip_c} opacity={if l.night { 0.95 * pulse } else { 0.6 }} />
        {beacon_svg}
        <path d={mesh} fill="url(#hatch-v)" opacity="0.35" />
        <path d={fence} fill="none" stroke="#2a2d31" stroke-width={0.8 * s} />
        {lamps}
    </g>)
}

// ----------------------------------------------------------------------------- water

/// Open water from `top` (its far edge) to `bottom`: the sky's reflection, ripples drawn
/// closer together with distance, and their drift.
pub fn river(sky: Sky, t: f32, top: f32, bottom: f32, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let id = format!("land-water-{}", sky_name(sky));
    let mut rng = Rng::new(seed);
    let mut light_r = String::new();
    let mut dark_r = String::new();
    let rows = 34;
    for k in 0..rows {
        let u = k as f32 / rows as f32;
        let y = top + (bottom - top) * u.powf(1.7) + 2.0;
        let len = 10.0 + 70.0 * u + rng.f() * 30.0 * u;
        let gap = 18.0 + 50.0 * u;
        let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
        let mut x = -80.0 + (t * (6.0 + 18.0 * u) * dir + rng.f() * 100.0).rem_euclid(len + gap) - (len + gap);
        while x < 1700.0 {
            let w = len * rng.range(0.5, 1.0);
            let bend = (2.0 + 4.0 * u) * if rng.f() > 0.5 { 1.0 } else { -1.0 };
            let target = if rng.f() < 0.45 { &mut light_r } else { &mut dark_r };
            let _ = write!(target, "M{} {}q{} {} {} 0", n(x), n(y), n(w * 0.5), n(bend * 0.3), n(w));
            x += w + gap * rng.range(0.6, 1.4);
        }
    }
    let shine = lt(l.low, 0.25);
    svgr!(<g>
        <defs>
            <linearGradient id={id.clone()} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color={mix(l.water_top, l.low, 0.35)} />
                <stop offset="0.35" stop-color={l.water_top} />
                <stop offset="1" stop-color={l.water_deep} />
            </linearGradient>
        </defs>
        <rect x="-20" y={top} width="1660" height={bottom - top + 20.0} fill={format!("url(#{id})")} />
        <rect x="-20" y={top} width="1660" height={(bottom - top) * 0.2} fill={l.low} opacity="0.18" />
        <path d={dark_r} fill="none" stroke={dk(l.water_deep, 0.2)} stroke-width="1.3" opacity="0.55" stroke-linecap="round" />
        <path d={light_r} fill="none" stroke={shine} stroke-width="1.1" opacity="0.6" stroke-linecap="round" />
        <path d={format!("M-20 {}H1640", n(top))} stroke={INK} stroke-width="1.0" opacity="0.4" />
    </g>)
}

/// The broken column of the sun's or moon's light on water below (x, top).
pub fn glint(x: f32, top: f32, bottom: f32, sky: Sky, t: f32, width: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut d = String::new();
    let mut rng = Rng::new(x as u64 + 5);
    let rows = 26;
    for k in 0..rows {
        let u = k as f32 / rows as f32;
        let y = top + 3.0 + (bottom - top) * u.powf(1.5);
        let w = width * (0.3 + 0.9 * u) * (0.5 + 0.5 * noise(t * 2.0 + k as f32, 3).abs() + 0.3 * rng.f());
        let off = noise(t * 1.3 + k as f32 * 0.7, 9) * width * 0.25;
        let _ = write!(d, "M{} {}h{}", n(x - w / 2.0 + off), n(y), n(w));
    }
    svgr!(<path d={d} stroke={lt(l.sun, 0.3)} stroke-width="2.2" opacity="0.75" stroke-linecap="round" />)
}

/// Reflections of shore lights (x positions) trembling on the water.
pub fn lights_on_water(xs: &[f32], top: f32, sky: Sky, t: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut d = String::new();
    for (i, x) in xs.iter().enumerate() {
        for k in 0..12 {
            let y = top + 6.0 + k as f32 * 9.0;
            let w = 4.0 + 10.0 * (0.5 + 0.5 * noise(t * 2.2 + k as f32 + i as f32 * 3.0, 4));
            let _ = write!(d, "M{} {}h{}", n(x - w / 2.0 + noise(t + k as f32, 7) * 3.0), n(y), n(w));
        }
    }
    svgr!(<path d={d} stroke={l.window} stroke-width="2.0" opacity="0.7" stroke-linecap="round" />)
}

/// A boat's mirror image below its waterline `y`, broken by ripples.
fn reflect(body: Svgr<'static>, y: f32, water: &str) -> Svgr<'static> {
    let mut gaps = String::new();
    for k in 0..10 {
        let gy = y + 4.0 + k as f32 * 5.0;
        let _ = write!(gaps, "M-2000 {}H4000", n(gy));
    }
    svgr!(<g>
        <g transform={format!("translate(0 {}) scale(1 -0.8)", n(y * 1.8))} opacity="0.32">{body}</g>
        <path d={gaps} stroke={water.to_owned()} stroke-width="1.6" opacity="0.7" />
    </g>)
}

/// A Thames barge lying low under its load, waterline at `y`, `s` scale (1 = about 220 px
/// long), bow to the right.
pub fn barge(x: f32, y: f32, s: f32, t: f32, sky: Sky, load: &str) -> Svgr<'static> {
    let l = light(sky);
    let bob = (t * 1.1 + x * 0.01).sin() * 1.2 * s;
    let y = y + bob;
    let hull = format!(
        "M{} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z",
        n(x - 110.0 * s), n(y - 16.0 * s), n(x + 92.0 * s), n(y - 16.0 * s), n(x + 112.0 * s), n(y - 15.0 * s), n(x + 106.0 * s), n(y + 2.0 * s),
        n(x - 100.0 * s), n(y + 2.0 * s), n(x - 114.0 * s), n(y - 2.0 * s), n(x - 110.0 * s), n(y - 16.0 * s)
    );
    let mut cargo = String::new();
    let mut lumps = 0.0;
    while lumps < 150.0 {
        let cx = x - 80.0 * s + lumps * s;
        let _ = write!(cargo, "M{} {}q{} {} {} 0", n(cx), n(y - 16.0 * s), n(9.0 * s), n(-12.0 * s - (lumps * 0.37).sin() * 3.0 * s), n(18.0 * s));
        lumps += 16.0;
    }
    let house = format!("M{} {}h{}v{}h{}Z", n(x - 106.0 * s), n(y - 34.0 * s), n(26.0 * s), n(18.0 * s), n(-26.0 * s));
    let body = svgr!(<g>
        <path d={hull.clone()} fill={far("#2b2420", &l, 0.15)} stroke={INK} stroke-width={1.2 * s} />
        <path d={format!("M{} {}H{}", n(x - 108.0 * s), n(y - 9.0 * s), n(x + 104.0 * s))} stroke={far("#8a2f22", &l, 0.15)} stroke-width={2.2 * s} />
        <path d={cargo} fill={far(load, &l, 0.1)} stroke={INK} stroke-width={0.8 * s} />
        <path d={house} fill={far("#5a4a3a", &l, 0.1)} stroke={INK} stroke-width={0.9 * s} />
        <path d={format!("M{} {}h{}v{}h{}Z", n(x - 100.0 * s), n(y - 30.0 * s), n(7.0 * s), n(6.0 * s), n(-7.0 * s))} fill={if l.night || l.lit > 0.4 { l.window } else { "#c9d3d6" }} />
        <path d={format!("M{} {}v{}", n(x - 84.0 * s), n(y - 34.0 * s), n(-14.0 * s))} stroke={INK} stroke-width={2.4 * s} />
        <path d={hull} fill="url(#hatch-2)" opacity="0.25" />
    </g>);
    let refl = reflect(body.clone(), y + 2.0 * s, l.water_top);
    svgr!(<g>{refl}{body}</g>)
}

/// A small sailing boat, waterline at `y`, sail lit on the light side.
pub fn sailboat(x: f32, y: f32, s: f32, t: f32, sky: Sky) -> Svgr<'static> {
    let l = light(sky);
    let bob = (t * 1.4 + x * 0.02).sin() * 1.4 * s;
    let heel = (t * 0.9 + x * 0.01).sin() * 2.5;
    let y = y + bob;
    let hull = format!("M{} {}L{} {}Q{} {} {} {}L{} {}Z", n(x - 40.0 * s), n(y - 10.0 * s), n(x + 44.0 * s), n(y - 12.0 * s), n(x + 34.0 * s), n(y + 3.0 * s), n(x + 18.0 * s), n(y + 3.0 * s), n(x - 34.0 * s), n(y + 2.0 * s));
    let main = format!("M{} {}L{} {}Q{} {} {} {}Z", n(x - 2.0 * s), n(y - 104.0 * s), n(x - 2.0 * s), n(y - 16.0 * s), n(x - 30.0 * s), n(y - 40.0 * s), n(x - 38.0 * s), n(y - 18.0 * s));
    let jib = format!("M{} {}L{} {}L{} {}Z", n(x + 2.0 * s), n(y - 96.0 * s), n(x + 40.0 * s), n(y - 16.0 * s), n(x + 2.0 * s), n(y - 18.0 * s));
    let flag = format!("M{} {}l{} {}l{} {}Z", n(x - 2.0 * s), n(y - 108.0 * s), n(14.0 * s), n(3.0 * s + (t * 6.0).sin() * 1.5 * s), n(-14.0 * s), n(4.0 * s));
    let body = svgr!(<g transform={format!("rotate({} {} {})", n(heel), n(x), n(y))}>
        <path d={main} fill={far("#efe4cc", &l, 0.1)} stroke={INK} stroke-width={1.0 * s} />
        <path d={format!("M{} {}Q{} {} {} {}", n(x - 3.0 * s), n(y - 70.0 * s), n(x - 18.0 * s), n(y - 40.0 * s), n(x - 30.0 * s), n(y - 22.0 * s))} stroke={dk("#efe4cc", 0.3)} stroke-width={0.7 * s} fill="none" />
        <path d={jib} fill={far("#e5d7b8", &l, 0.1)} stroke={INK} stroke-width={1.0 * s} />
        <path d={format!("M{} {}V{}", n(x), n(y - 110.0 * s), n(y - 10.0 * s))} stroke={INK} stroke-width={2.0 * s} />
        <path d={flag} fill="#a3221b" />
        <path d={hull} fill={far("#3d4a5a", &l, 0.1)} stroke={INK} stroke-width={1.1 * s} />
        <path d={format!("M{} {}H{}", n(x - 38.0 * s), n(y - 6.0 * s), n(x + 40.0 * s))} stroke="#e9e0c8" stroke-width={1.6 * s} />
    </g>);
    let refl = reflect(body.clone(), y + 2.0 * s, l.water_top);
    svgr!(<g>{refl}{body}</g>)
}

/// A tug with a smoking funnel.
pub fn tug(x: f32, y: f32, s: f32, t: f32, sky: Sky) -> Svgr<'static> {
    let l = light(sky);
    let y = y + (t * 1.3 + x * 0.03).sin() * 1.2 * s;
    let hull = format!("M{} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z", n(x - 50.0 * s), n(y - 12.0 * s), n(x + 40.0 * s), n(y - 14.0 * s), n(x + 58.0 * s), n(y - 14.0 * s), n(x + 50.0 * s), n(y + 2.0 * s), n(x - 44.0 * s), n(y + 2.0 * s), n(x - 54.0 * s), n(y - 2.0 * s), n(x - 50.0 * s), n(y - 12.0 * s));
    let body = svgr!(<g>
        <path d={hull} fill={far("#2d2a28", &l, 0.12)} stroke={INK} stroke-width={1.1 * s} />
        <path d={format!("M{} {}h{}v{}h{}Z", n(x - 24.0 * s), n(y - 32.0 * s), n(40.0 * s), n(19.0 * s), n(-40.0 * s))} fill={far("#e4dccb", &l, 0.12)} stroke={INK} stroke-width={1.0 * s} />
        <path d={format!("M{} {}h{}v{}h{}Z M{} {}h{}v{}h{}Z", n(x - 18.0 * s), n(y - 28.0 * s), n(8.0 * s), n(6.0 * s), n(-8.0 * s), n(x - 6.0 * s), n(y - 28.0 * s), n(8.0 * s), n(6.0 * s), n(-8.0 * s))} fill={if l.night { l.window } else { "#5a6a74" }} />
        <path d={format!("M{} {}h{}v{}h{}Z", n(x + 2.0 * s), n(y - 50.0 * s), n(10.0 * s), n(18.0 * s), n(-10.0 * s))} fill="#9a2a1c" stroke={INK} stroke-width={0.9 * s} />
        <path d={format!("M{} {}h{}", n(x + 2.0 * s), n(y - 46.0 * s), n(10.0 * s))} stroke="#1a1410" stroke-width={2.4 * s} />
        <path d={format!("M{} {}H{}", n(x - 50.0 * s), n(y - 6.0 * s), n(x + 50.0 * s))} stroke="#d9d0bc" stroke-width={1.4 * s} />
    </g>);
    let refl = reflect(body.clone(), y + 2.0 * s, l.water_top);
    let smoke = plume(x + 7.0 * s, y - 52.0 * s, t, (x as u32) % 41, 0.32 * s, &far("#55504a", &l, 0.2), 0.6, -0.8);
    svgr!(<g>{refl}{smoke}{body}</g>)
}

// ---------------------------------------------------------------------- marsh, reeds

/// Reeds along `base`: stems, blades and heads (bulrushes and feathery plumes), swaying.
/// `depth` 0 near .. 1 far fades and shrinks them.
pub fn reeds(x0: f32, x1: f32, base: f32, height: f32, t: f32, seed: u64, sky: Sky, density: f32, depth: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let count = ((x1 - x0) * density * 0.25) as usize;
    let mut stems = String::new();
    let mut blades = String::new();
    let mut rush = String::new();
    let mut plumes = String::new();
    for _ in 0..count {
        let x = x0 + rng.f() * (x1 - x0);
        let h = height * rng.range(0.45, 1.15);
        let lean = rng.range(-0.18, 0.18) * h;
        let sway = (t * 1.1 + x * 0.013).sin() * 0.06 * h + noise(t * 0.4 + x * 0.01, 5) * 0.03 * h;
        let tip = (x + lean + sway, base - h);
        let _ = write!(stems, "M{} {}Q{} {} {} {}", n(x), n(base), n(x + lean * 0.3), n(base - h * 0.55), n(tip.0), n(tip.1));
        // two blades from low on the stem
        for k in 0..2 {
            let side = if k == 0 { -1.0 } else { 1.0 } * rng.range(0.5, 1.0);
            let by = base - h * rng.range(0.05, 0.35);
            let bl = h * rng.range(0.35, 0.6);
            let end = (x + side * bl * 0.45 + sway * 0.6, by - bl * 0.8);
            let _ = write!(blades, "M{} {}Q{} {} {} {}Q{} {} {} {}Z", n(x), n(by), n(x + side * bl * 0.1), n(by - bl * 0.6), n(end.0), n(end.1), n(x + side * bl * 0.25), n(by - bl * 0.45), n(x + side * 1.2), n(by));
        }
        let kind = rng.f();
        if kind < 0.22 {
            // a bulrush head
            let hl = h * 0.14;
            let _ = write!(rush, "M{} {}q{} {} 0 {}q{} {} 0 {}Z", n(tip.0), n(tip.1 + hl * 0.25), n(h * 0.035), n(hl * 0.5), n(hl), n(-h * 0.035), n(-hl * 0.5), n(-hl));
        } else if kind < 0.6 {
            // a feathery plume
            for f in 0..5 {
                let a = (-60.0 + f as f32 * 25.0 + sway * 3.0).to_radians();
                let len = h * 0.12;
                let _ = write!(plumes, "M{} {}q{} {} {} {}", n(tip.0), n(tip.1), n(a.sin() * len * 0.5), n(-len * 0.2), n(a.sin() * len), n(len * 0.25));
            }
        }
    }
    let stem_c = far(if l.night { "#2a2c22" } else { "#6e6a44" }, &l, depth * 0.8);
    let blade_c = far(if l.night { "#243024" } else { "#5f7040" }, &l, depth * 0.8);
    let head_c = far(if l.night { "#2a1f18" } else { "#5a3b22" }, &l, depth * 0.6);
    let plume_c = far(if l.night { "#55504a" } else { "#b5a07a" }, &l, depth * 0.6);
    let w = 1.1 * (1.0 - depth * 0.5);
    svgr!(<g>
        <path d={blades} fill={blade_c} stroke={INK} stroke-width={0.35 * w} stroke-opacity={0.6 * (1.0 - depth)} />
        <path d={stems} fill="none" stroke={stem_c} stroke-width={1.2 * w} />
        <path d={rush} fill={head_c} stroke={INK} stroke-width={0.4 * w} stroke-opacity={0.7 * (1.0 - depth)} />
        <path d={plumes} fill="none" stroke={plume_c} stroke-width={0.8 * w} />
    </g>)
}

/// Tufts of grass along a line.
pub fn grass(x0: f32, x1: f32, base: f32, height: f32, t: f32, seed: u64, sky: Sky, density: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let mut d = String::new();
    let mut light_d = String::new();
    let count = ((x1 - x0) * density * 0.12) as usize;
    for _ in 0..count {
        let x = x0 + rng.f() * (x1 - x0);
        let y = base + rng.range(-4.0, 4.0);
        let blades = 4 + (rng.f() * 4.0) as usize;
        for b in 0..blades {
            let h = height * rng.range(0.4, 1.0);
            let spread = (b as f32 - blades as f32 / 2.0) * height * 0.12;
            let sway = (t * 1.4 + x * 0.02).sin() * height * 0.06;
            let target = if b % 3 == 0 { &mut light_d } else { &mut d };
            let _ = write!(target, "M{} {}q{} {} {} {}", n(x), n(y), n(spread * 0.4), n(-h * 0.5), n(spread + sway), n(-h));
        }
    }
    svgr!(<g fill="none" stroke-linecap="round">
        <path d={d} stroke={l.leaf_dark} stroke-width="1.0" />
        <path d={light_d} stroke={l.leaf} stroke-width="1.0" />
    </g>)
}

/// A puddle on mud reflecting the sky.
pub fn puddle(x: f32, y: f32, w: f32, sky: Sky, t: f32) -> Svgr<'static> {
    let l = light(sky);
    let h = w * 0.12;
    let shape = blob(&[(x - w * 0.5, y), (x - w * 0.3, y - h * 0.8), (x + w * 0.1, y - h), (x + w * 0.45, y - h * 0.5), (x + w * 0.5, y + h * 0.3), (x + w * 0.1, y + h), (x - w * 0.35, y + h * 0.7)]);
    let shine = format!("M{} {}h{}M{} {}h{}", n(x - w * 0.25 + (t * 0.8).sin() * 3.0), n(y - h * 0.2), n(w * 0.3), n(x - w * 0.05), n(y + h * 0.3), n(w * 0.2));
    svgr!(<g>
        <path d={shape.clone()} fill={if l.night { mix(l.low, l.cloud_lit, 0.4) } else { mix(l.mid, l.low, 0.5) }} stroke={INK} stroke-width="0.8" stroke-opacity="0.6" />
        <path d={shape} fill="url(#hatch-h)" opacity="0.18" />
        <path d={shine} stroke={lt(l.low, 0.5)} stroke-width="1.4" opacity="0.8" />
    </g>)
}

/// Mudflats and marsh from `top` to `bottom`: mud, winding channels and puddles holding the
/// sky, and reed beds at three depths.
pub fn marsh(sky: Sky, t: f32, seed: u64, top: f32, bottom: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let mud = far(if l.night { "#272b2a" } else { "#5f5646" }, &l, 0.15);
    let mud_dark = dk(&mud, 0.3);
    let mut channel = String::new();
    // two winding channels reaching back toward the horizon
    for c in 0..2 {
        let mut x = 200.0 + c as f32 * 900.0 + rng.range(-100.0, 100.0);
        let mut y = bottom + 10.0;
        let mut w = 60.0;
        let mut left = Vec::new();
        let mut right = Vec::new();
        while y > top + 6.0 {
            left.push((x - w / 2.0, y));
            right.push((x + w / 2.0, y));
            y -= (bottom - top) * 0.08;
            x += rng.range(-90.0, 90.0) * (y - top) / (bottom - top) + 20.0;
            w *= 0.82;
        }
        right.reverse();
        let mut pts = left;
        pts.extend(right);
        channel.push_str(&blob(&pts));
    }
    let mut streaks = String::new();
    for _ in 0..90 {
        let y = top + rng.f().powf(0.7) * (bottom - top);
        let x = rng.f() * 1620.0;
        let len = 8.0 + 40.0 * (y - top) / (bottom - top);
        let _ = write!(streaks, "M{} {}h{}", n(x), n(y), n(len));
    }
    let mut pools = Vec::new();
    for _ in 0..5 {
        let y = top + rng.range(0.25, 0.9) * (bottom - top);
        let w = 40.0 + 160.0 * (y - top) / (bottom - top);
        pools.push(puddle(rng.f() * 1620.0, y, w, sky, t));
    }
    let span = bottom - top;
    svgr!(<g>
        <rect x="-20" y={top} width="1660" height={span + 20.0} fill={mud.clone()} />
        <rect x="-20" y={top} width="1660" height={span + 20.0} fill="url(#stipple)" opacity="0.25" />
        <path d={channel.clone()} fill={if l.night { mix(l.low, l.cloud_lit, 0.35) } else { mix(l.water_top, l.mid, 0.4) }} stroke={INK} stroke-width="0.9" stroke-opacity="0.5" />
        <path d={channel} fill="url(#hatch-h)" opacity="0.2" />
        <path d={streaks} stroke={mud_dark} stroke-width="1.0" opacity="0.6" />
        {pools}
        {reeds(-20.0, 1640.0, top + 4.0, 24.0, t, seed + 1, sky, 0.9, 0.75)}
        {reeds(-20.0, 1640.0, top + span * 0.35, 60.0, t, seed + 2, sky, 0.55, 0.4)}
        {grass(-20.0, 1640.0, top + span * 0.62, 26.0, t, seed + 3, sky, 0.5)}
        {reeds(-20.0, 1640.0, bottom + 6.0, 150.0, t, seed + 4, sky, 0.28, 0.0)}
    </g>)
}

// ----------------------------------------------------------------------------- trees

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tree {
    Oak,
    Birch,
    Willow,
    Poplar,
    Fir,
    /// A fruit tree in blossom.
    Blossom,
}

/// A tree rooted at (x, y), `size` px tall when grown; `growth` 0 (a shoot) .. 1 (full).
/// The crown is built from leaf clusters scattered through its envelope, shaded in three
/// tones toward the light, with leaf marks; limbs show only low in the crown.
pub fn tree(kind: Tree, x: f32, y: f32, size: f32, growth: f32, t: f32, sky: Sky, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let g = clamp01(growth);
    if g <= 0.001 {
        return Svgr::default();
    }
    let mut rng = Rng::new(seed * 131 + 7);
    let h = size * (0.12 + 0.88 * g);
    let sway = (t * 0.7 + seed as f32).sin() * h * 0.01 + noise(t * 0.5 + seed as f32, 3) * h * 0.006;
    if g < 0.15 {
        // a sapling: a thin stem and a few leaves
        let top = (x + sway, y - h);
        let mut leaves = String::new();
        for k in 0..5 {
            let ly = y - h * (0.45 + k as f32 * 0.12);
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let _ = write!(leaves, "M{} {}q{} {} {} {}q{} {} {} {}Z", n(x + sway * 0.6), n(ly), n(side * h * 0.12), n(-h * 0.1), n(side * h * 0.24), n(-h * 0.03), n(-side * h * 0.1), n(h * 0.09), n(-side * h * 0.24), n(h * 0.03));
        }
        return svgr!(<g>
            <path d={format!("M{} {}Q{} {} {} {}", n(x), n(y), n(x), n(y - h * 0.5), n(top.0), n(top.1))} stroke="#5a4630" stroke-width={(h * 0.04).max(1.0)} fill="none" />
            <path d={leaves} fill={l.leaf} stroke={INK} stroke-width="0.4" />
        </g>);
    }
    let leaf = match kind {
        Tree::Birch => mix(l.leaf, "#c7c46a", 0.3),
        Tree::Poplar => mix(l.leaf, "#4f7036", 0.25),
        Tree::Willow => mix(l.leaf, "#a3b35c", 0.3),
        Tree::Blossom => mix(l.leaf, "#8aa860", 0.2),
        _ => l.leaf.to_owned(),
    };
    let leaf_dark = mix(&leaf, l.leaf_dark, 0.75);
    let leaf_lit = lt(&leaf, 0.32);
    let bark = match kind {
        Tree::Birch => "#e9e4d6",
        Tree::Fir => "#4a3a2a",
        _ => "#5b4732",
    };
    // crown envelope: centre, half width, half height; trunk visible below it
    let (crx, cry, trunk_top) = match kind {
        Tree::Oak => (0.5, 0.33, 0.42),
        Tree::Birch => (0.24, 0.36, 0.38),
        Tree::Willow => (0.46, 0.3, 0.4),
        Tree::Poplar => (0.13, 0.43, 0.16),
        Tree::Fir => (0.3, 0.46, 0.08),
        Tree::Blossom => (0.4, 0.28, 0.36),
    };
    let rx = h * crx * (0.75 + 0.25 * g);
    let ry = h * cry;
    let ccx = x + sway;
    let ccy = y - h + ry;
    let trunk_w = h * if kind == Tree::Poplar { 0.04 } else if kind == Tree::Birch { 0.045 } else { 0.065 };
    // trunk with a flare at the root
    let lean = rng.range(-0.04, 0.04) * h;
    let tt = (x + lean + sway * 0.4, y - h * (1.0 - trunk_top) * 0.0 - h * trunk_top - ry * 0.4);
    let mid_y = (y + tt.1) * 0.5;
    let trunk = format!(
        "M{} {}Q{} {} {} {}Q{} {} {} {}L{} {}Q{} {} {} {}Q{} {} {} {}Z",
        n(x - trunk_w * 1.1), n(y + 1.0),
        n(x - trunk_w * 0.45), n(y - h * 0.08), n(x - trunk_w * 0.5 + lean * 0.5), n(mid_y),
        n(x - trunk_w * 0.45 + lean * 0.8), n((mid_y + tt.1) * 0.5), n(tt.0 - trunk_w * 0.28), n(tt.1),
        n(tt.0 + trunk_w * 0.28), n(tt.1),
        n(x + trunk_w * 0.45 + lean * 0.8), n((mid_y + tt.1) * 0.5), n(x + trunk_w * 0.5 + lean * 0.5), n(mid_y),
        n(x + trunk_w * 0.45), n(y - h * 0.08), n(x + trunk_w * 1.1), n(y + 1.0)
    );
    // limbs fanning into the crown
    let mut limbs = String::new();
    if kind != Tree::Fir {
        let count = match kind {
            Tree::Poplar => 6,
            Tree::Birch => 5,
            _ => 5,
        };
        for k in 0..count {
            let u = (k as f32 + 0.5) / count as f32 - 0.5;
            let from = (lerp(x, tt.0, rng.range(0.55, 0.95)), lerp(y, tt.1, rng.range(0.55, 0.95)));
            let to = (ccx + u * rx * 1.5 + rng.range(-0.1, 0.1) * rx, ccy - ry * rng.range(0.1, 0.7));
            let mid = ((from.0 + to.0) * 0.5 + u * rx * 0.2, (from.1 + to.1) * 0.5 + ry * 0.12);
            let w0 = trunk_w * rng.range(0.28, 0.42);
            let _ = write!(
                limbs,
                "M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z",
                n(from.0 - w0), n(from.1), n(mid.0 - w0 * 0.6), n(mid.1), n(to.0), n(to.1), n(to.0 + 0.6), n(to.1), n(mid.0 + w0 * 0.6), n(mid.1), n(from.0 + w0), n(from.1)
            );
        }
    }
    let mut dark = String::new();
    let mut mid = String::new();
    let mut lit = String::new();
    let mut marks = String::new();
    let mut blossom = String::new();
    let mut strands = String::new();
    if kind == Tree::Fir {
        let tiers = 8;
        for k in 0..tiers {
            let u = k as f32 / (tiers - 1) as f32;
            let ty = y - h + h * (0.1 + u * 0.78);
            let half = rx * (0.18 + 0.82 * u);
            let tip_y = ty - h * 0.15;
            let sx = sway * (1.0 - u);
            let teeth = 5 + k;
            let mut d = format!("M{} {}", n(x + sx), n(tip_y));
            for j in 0..=teeth {
                let v = j as f32 / teeth as f32;
                let px = x + sx + lerp(half, -half, v);
                let py = ty + if j % 2 == 0 { 0.0 } else { -h * 0.03 };
                let _ = write!(d, "L{} {}", n(px), n(py));
            }
            d.push('Z');
            dark.push_str(&d);
            let _ = write!(lit, "M{} {}L{} {}L{} {}Z", n(x + sx), n(tip_y + 2.0), n(x + sx - l.from * half * 0.9), n(ty - 2.0), n(x + sx - l.from * half * 0.15), n(ty - h * 0.04));
            for j in 0..teeth {
                let px = x + sx + lerp(-half * 0.8, half * 0.8, (j as f32 + 0.5) / teeth as f32);
                let _ = write!(marks, "M{} {}l{} {}", n(px), n(ty - h * 0.06), n(-l.from * 2.0), n(h * 0.035));
            }
        }
    } else {
        let clusters = (14.0 + 26.0 * g * (h / 300.0).clamp(0.4, 1.4)) as usize;
        let cr = (rx.min(ry * 1.4)) * match kind {
            Tree::Poplar => 0.55,
            Tree::Birch => 0.32,
            _ => 0.3,
        };
        let mut placed: Vec<(f32, f32, f32)> = Vec::new();
        for _ in 0..clusters {
            // a point in the envelope, weighted toward the rim so the outline is lumpy
            let a = rng.f() * std::f32::consts::TAU;
            let rr = rng.f().sqrt().powf(0.7);
            let px = ccx + a.cos() * rx * rr * 0.86;
            let py = ccy + a.sin() * ry * rr * 0.86;
            let r = cr * rng.range(0.7, 1.15) * (0.75 + 0.25 * g);
            placed.push((px, py, r));
        }
        // back to front, high to low
        placed.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        for &(px, py, r) in &placed {
            circ(&mut dark, px, py, r);
            // light side: toward `from` and up
            let toward = -l.from * (px - ccx) / rx - (py - ccy) / ry;
            circ(&mut mid, px - l.from * r * 0.12, py - r * 0.14, r * 0.84);
            if toward > -0.2 {
                circ(&mut lit, px - l.from * r * 0.3, py - r * 0.34, r * (0.42 + 0.18 * toward.clamp(0.0, 1.0)));
            }
            // little scalloped leaf clumps
            for m in 0..3 {
                let a = rng.f() * std::f32::consts::TAU;
                let mx = px + a.cos() * r * 0.6;
                let my = py + a.sin() * r * 0.6;
                let s = r * 0.22;
                let _ = write!(marks, "M{} {}q{} {} {} 0", n(mx - s), n(my), n(s), n(-s * (0.6 + 0.1 * m as f32)), n(2.0 * s));
            }
            if kind == Tree::Blossom {
                for _ in 0..5 {
                    circ(&mut blossom, px + rng.range(-r, r) * 0.8, py + rng.range(-r, r) * 0.7, r * 0.11);
                }
            }
            if kind == Tree::Willow {
                for _ in 0..3 {
                    let sx = px + rng.range(-r, r);
                    let len2 = (y - py) * rng.range(0.5, 0.95);
                    let swing = sway * 3.0 + noise(t * 0.8 + sx * 0.02, 2) * 4.0;
                    let _ = write!(strands, "M{} {}q{} {} {} {}", n(sx), n(py), n(swing * 0.3), n(len2 * 0.5), n(swing), n(len2));
                }
            }
        }
    }
    let birch_marks = if kind == Tree::Birch {
        let mut m = String::new();
        for k in 0..10 {
            let u = (k as f32 + 0.5) / 10.0;
            let my = lerp(y, tt.1, u);
            let mx = lerp(x, tt.0, u);
            let w = trunk_w * rng.range(0.3, 0.8);
            let _ = write!(m, "M{} {}h{}", n(mx - w * 0.5), n(my), n(w));
        }
        svgr!(<path d={m} stroke="#2a221c" stroke-width={(h * 0.008).max(1.0)} />)
    } else {
        Svgr::default()
    };
    let stroke = (h * 0.004).max(0.6);
    svgr!(<g>
        <path d={trunk.clone()} fill={bark} stroke={INK} stroke-width={stroke * 1.4} stroke-linejoin="round" />
        <path d={trunk} fill="url(#hatch-2)" opacity="0.28" />
        {birch_marks}
        <path d={limbs} fill={bark} stroke={INK} stroke-width={stroke} />
        <path d={strands.clone()} fill="none" stroke={leaf_dark.clone()} stroke-width={(h * 0.006).max(1.0)} />
        <path d={dark.clone()} fill={leaf_dark.clone()} stroke={INK} stroke-width={stroke * 2.6} stroke-opacity="0.6" />
        <path d={dark} fill={leaf_dark.clone()} />
        <path d={mid} fill={leaf.clone()} />
        <path d={lit} fill={leaf_lit} opacity="0.9" />
        <path d={marks} fill="none" stroke={leaf_dark} stroke-width={stroke} opacity="0.75" />
        <path d={strands} fill="none" stroke={leaf} stroke-width={(h * 0.004).max(0.8)} opacity="0.9" />
        <path d={blossom} fill="#f6d9de" stroke="#c98a96" stroke-width="0.4" />
    </g>)
}

/// A hedge from x0 to x1 on `y`, `h` tall.
pub fn hedge(x0: f32, x1: f32, y: f32, h: f32, sky: Sky, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let mut dark = String::new();
    let mut lit = String::new();
    let mut x = x0;
    while x < x1 {
        let r = h * rng.range(0.4, 0.65);
        circ(&mut dark, x, y - r * 0.8, r);
        circ(&mut lit, x - l.from * r * 0.2, y - r * 1.05, r * 0.6);
        x += r * 1.1;
    }
    svgr!(<g>
        <path d={dark.clone()} fill={l.leaf_dark} stroke={INK} stroke-width="1.4" stroke-opacity="0.5" />
        <path d={dark} fill={l.leaf_dark} />
        <path d={lit} fill={l.leaf} opacity="0.85" />
        <path d={format!("M{} {}H{}", n(x0), n(y), n(x1))} stroke={INK} stroke-width="1.0" opacity="0.5" />
    </g>)
}

/// Wild flowers scattered between (x0, y0) and (x1, y1).
pub fn flowers(x0: f32, x1: f32, y0: f32, y1: f32, count: usize, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let colors = ["#e8d65a", "#f2efe6", "#c8506a", "#7a6ad0", "#e88a3a"];
    let mut sets: Vec<String> = vec![String::new(); colors.len()];
    let mut stems = String::new();
    for _ in 0..count {
        let x = x0 + rng.f() * (x1 - x0);
        let y = y0 + rng.f() * (y1 - y0);
        let r = 1.2 + rng.f() * 1.8;
        let c = (rng.next_u64() % colors.len() as u64) as usize;
        let _ = write!(stems, "M{} {}v{}", n(x), n(y), n(r * 4.0));
        circ(&mut sets[c], x, y, r);
    }
    let dots: Vec<Svgr> = sets.into_iter().zip(colors).map(|(d, c)| svgr!(<path d={d} fill={c} stroke={INK} stroke-width="0.3" />)).collect();
    svgr!(<g>
        <path d={stems} stroke="#4f6a34" stroke-width="0.8" />
        {dots}
    </g>)
}

// ----------------------------------------------------------------------------- birds

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bird {
    Gull,
    Sparrow,
    Crow,
}

/// A bird in flight at (x, y), `size` wingspan in px, flapping with `t`.
pub fn bird(kind: Bird, x: f32, y: f32, size: f32, t: f32, phase: f32, sky: Sky) -> Svgr<'static> {
    let l = light(sky);
    let rate = match kind {
        Bird::Gull => 3.2,
        Bird::Sparrow => 9.0,
        Bird::Crow => 4.0,
    };
    let f = (t * rate + phase).sin();
    let half = size * 0.5;
    let lift = f * half * 0.55;
    let (body, wing, tip) = match kind {
        Bird::Gull => ("#f2efe7", "#d9dcdc", "#2a2826"),
        Bird::Sparrow => ("#7a5a3e", "#5a4230", "#2a1f16"),
        Bird::Crow => ("#1e1c1d", "#252324", "#0e0d0d"),
    };
    let body = if l.night { mix(body, "#202833", 0.6) } else { body.to_owned() };
    let wings = format!(
        "M{} {}Q{} {} {} {}Q{} {} {} {}Q{} {} {} {}Q{} {} {} {}Z",
        n(x - half), n(y - lift), n(x - half * 0.5), n(y - lift * 0.6 - half * 0.15), n(x - 1.0), n(y),
        n(x + half * 0.5), n(y - lift * 0.6 - half * 0.15), n(x + half), n(y - lift),
        n(x + half * 0.45), n(y - lift * 0.3 + half * 0.05), n(x), n(y + half * 0.08),
        n(x - half * 0.45), n(y - lift * 0.3 + half * 0.05), n(x - half), n(y - lift)
    );
    if size < 14.0 {
        let d = format!("M{} {}Q{} {} {} {}Q{} {} {} {}", n(x - half), n(y - lift), n(x - half * 0.4), n(y - lift * 0.4 - half * 0.1), n(x), n(y), n(x + half * 0.4), n(y - lift * 0.4 - half * 0.1), n(x + half), n(y - lift));
        return svgr!(<path d={d} fill="none" stroke={if kind == Bird::Gull && !l.night { INK } else { tip }} stroke-width={(size * 0.08).max(0.9)} stroke-linecap="round" />);
    }
    svgr!(<g>
        <path d={wings} fill={wing} stroke={INK} stroke-width="0.6" />
        <path d={format!("M{} {}l{} {}M{} {}l{} {}", n(x - half), n(y - lift), n(half * 0.18), n(lift * 0.15), n(x + half), n(y - lift), n(-half * 0.18), n(lift * 0.15))} stroke={tip} stroke-width={size * 0.06} />
        <ellipse cx={x} cy={y + half * 0.02} rx={size * 0.12} ry={size * 0.05} fill={body} stroke={INK} stroke-width="0.5" />
        <circle cx={x + size * 0.12} cy={y - size * 0.01} r={size * 0.045} fill="#f2efe7" stroke={INK} stroke-width="0.4" />
    </g>)
}

/// A flock flying across (x0, y0, w, h), wrapping round.
pub fn flock(x0: f32, y0: f32, w: f32, h: f32, count: usize, size: f32, t: f32, seed: u64, kind: Bird, sky: Sky) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    for _ in 0..count {
        let speed = rng.range(14.0, 30.0);
        let bx = wrap(x0 + rng.f() * w + t * speed, x0 - 40.0, x0 + w + 40.0);
        let by = y0 + rng.f() * h + (t * 0.6 + rng.f() * 6.0).sin() * 6.0;
        out.push(bird(kind, bx, by, size * rng.range(0.7, 1.1), t, rng.f() * 6.0, sky));
    }
    Svgr::from(out)
}

// ---------------------------------------------------------------------------- the Heap

/// The summits of the Heap: (centre in -1..1, height 0..1, half-width).
fn heap_peaks(seed: u64) -> [(f32, f32, f32); 4] {
    let o = ((seed as f32) * 0.37).sin() * 0.06;
    [(-0.1 + o, 1.0, 0.98), (0.4 + o, 0.8, 0.62), (-0.6, 0.5, 0.48), (0.78, 0.34, 0.3)]
}

/// The height of the Heap at `u` (-1 left foot .. 1 right foot), 0..1, and which summit's
/// slope that is: spoil lies steep at the top and spreads at the feet; `rough` adds the
/// ragged crest.
fn heap_shape(u: f32, seed: u64, rough: bool) -> (f32, usize) {
    let s = seed as f32;
    let mut h: f32 = 0.0;
    let mut which = 0;
    for (i, (c, ph, w)) in heap_peaks(seed).into_iter().enumerate() {
        let d = (((u - c) / w).powi(2) + 0.012).sqrt().min(1.0);
        let v = ph * (1.0 - d).powf(1.45) / 0.852;
        if v > h {
            h = v;
            which = i;
        }
    }
    h = h.min((1.0 - u.abs()).max(0.0).powf(0.9) * 1.6);
    if rough {
        let r = 0.02 * (u * 41.0 + s).sin() + 0.013 * (u * 97.0 + s * 2.0).sin() + 0.008 * (u * 233.0 + s * 3.1).sin();
        h += r * h.sqrt().min(1.0);
    }
    (h.max(0.0), which)
}

/// The ridge of the Heap at `u` (-1 left foot .. 1 right foot), 0..1 of its height.
fn heap_ridge(u: f32, seed: u64) -> f32 {
    heap_shape(u, seed, true).0
}

/// The Heap at Erith: an alp of dead batteries over the marsh, several summits high, its
/// slopes engraved with fall lines and glittering with thousands of cells (mostly black and
/// grey, some rust, blue, red and yellow, with caps, labels and sheens), car batteries and
/// packs among them; wires draped down it, the pickers' switchback paths, the conveyor
/// climbing to its hopper, fires with their smoke, the sorting sheds at its foot and a spill
/// of cells over the marsh. `overgrowth` 0..1 brings turf up from the foot, then shrubs,
/// flowers and a wood, until the Heap is a green hill.
pub fn heap(cx: f32, base: f32, width: f32, height: f32, t: f32, sky: Sky, seed: u64, overgrowth: f32) -> Svgr<'static> {
    let l = light(sky);
    let g = clamp01(overgrowth);
    let half = width / 2.0;
    let left = cx - half;
    let cell = (width / 900.0).clamp(0.6, 1.6);
    let apron = height * 0.06;
    let s = seed as f32;
    let summit = base - height;
    let ridge_y = move |x: f32| base - height * heap_shape((x - cx) / half, seed, true).0;
    let smooth_y = move |x: f32| base - height * heap_shape((x - cx) / half, seed, false).0;
    // the footing seen from a little above: an arc bulging toward us
    let foot_y = move |x: f32| {
        let u = (x - cx) / half;
        base + apron * (1.0 - u * u).max(0.0).sqrt() * (0.8 + 0.2 * (u * 13.0 + s).sin())
    };
    let cols = 120;
    let col_x = move |i: usize| left + width * i as f32 / cols as f32;
    let mut shape = String::new();
    let mut ridge_line = String::new();
    for i in 0..=cols {
        let x = col_x(i);
        let _ = write!(shape, "{}{} {}", if i == 0 { "M" } else { "L" }, n(x), n(ridge_y(x)));
        let _ = write!(ridge_line, "{}{} {}", if i == 0 { "M" } else { "L" }, n(x), n(ridge_y(x)));
    }
    for i in (0..=cols).rev() {
        let x = col_x(i);
        let _ = write!(shape, "L{} {}", n(x), n(foot_y(x)));
    }
    shape.push('Z');
    // the slopes turned from the light: the terminator runs down from each summit
    let from = l.from;
    let away = move |x: f32| {
        let u = (x - cx) / half;
        let dh = heap_shape(u + 0.01, seed, false).0 - heap_shape(u - 0.01, seed, false).0;
        dh * from > 0.0
    };
    let column = |d: &mut String, a: usize, b: usize, top: &dyn Fn(f32) -> f32| {
        for k in a..=b {
            let x = col_x(k);
            let _ = write!(d, "{}{} {}", if k == a { "M" } else { "L" }, n(x), n(top(x).min(foot_y(x))));
        }
        for k in (a..=b).rev() {
            let x = col_x(k);
            let _ = write!(d, "L{} {}", n(x), n(foot_y(x)));
        }
        d.push('Z');
    };
    // the shade turned from the light, and a softer band either side of each terminator
    let runs = |top: &dyn Fn(f32) -> f32| -> (String, String) {
        let mut d = String::new();
        let mut soft = String::new();
        let mut i = 0;
        while i <= cols {
            if !away(col_x(i)) {
                i += 1;
                continue;
            }
            let start = i;
            while i <= cols && away(col_x(i)) {
                i += 1;
            }
            let end = i.min(cols);
            column(&mut d, start, end, top);
            if start > 0 {
                column(&mut soft, start.saturating_sub(3), start, top);
            }
            if end < cols {
                column(&mut soft, end, (end + 3).min(cols), top);
            }
        }
        (d, soft)
    };
    let (shade, shade_soft) = runs(&ridge_y);

    // cells: thousands, batched by colour; mostly black and grey, a few bright
    let palette: [(&str, u32); 10] = [
        ("#2b2723", 22), ("#413c36", 18), ("#5d564c", 13), ("#7a7262", 8), ("#5c3b26", 10),
        ("#2f3e53", 9), ("#35462f", 6), ("#7c2f22", 5), ("#a4852f", 5), ("#4b3d5d", 4),
    ];
    let total: u64 = palette.iter().map(|p| p.1 as u64).sum();
    let pick = |r: u64| {
        let mut v = r % total;
        for (i, p) in palette.iter().enumerate() {
            if v < p.1 as u64 {
                return i;
            }
            v -= p.1 as u64;
        }
        0
    };
    let mut cells: Vec<String> = vec![String::new(); palette.len()];
    let mut shine = String::new();
    let mut caps = String::new();
    let mut labels = String::new();
    let mut glints = [String::new(), String::new(), String::new()];
    let mut rng = Rng::new(seed * 97 + 11);
    let count = (width * height / 100.0).min(2600.0) as usize;
    for i in 0..count {
        // most on the slopes, one in nine spilt over the marsh in front of the foot
        let spill = i % 9 == 0;
        let x = if spill { left - width * 0.08 + rng.f() * width * 1.16 } else { left + rng.f() * width };
        let top = ridge_y(x);
        let foot = foot_y(x);
        let y = if spill {
            foot.max(base) - 2.0 + rng.f().powi(2) * 26.0 * cell
        } else {
            if foot - top < 3.0 {
                continue;
            }
            top - 1.5 + rng.f().powf(1.3) * (foot - top + 1.0)
        };
        // smaller towards the summit, which stands further off
        let sc = cell * (0.62 + 0.38 * clamp01((y - summit) / height));
        let len = rng.range(5.0, 11.0) * sc;
        let wid = len * rng.range(0.32, 0.5);
        let ang = if spill { rng.range(-25.0, 25.0) } else { rng.range(-80.0, 80.0) };
        let c = pick(rng.next_u64());
        if rng.f() < 0.15 {
            circ(&mut cells[c], x, y, wid * 0.7);
            circ(&mut shine, x - wid * 0.2, y - wid * 0.25, wid * 0.22);
        } else {
            turned(&mut cells[c], x, y, len, wid, ang);
            let (sn, co) = ang.to_radians().sin_cos();
            // a sheen along the edge turned up to the sky
            turned(&mut shine, x + sn * wid * 0.28, y - co * wid * 0.28, len * 0.8, wid * 0.2, ang);
            circ(&mut caps, x + co * len * 0.5, y + sn * len * 0.5, wid * 0.3);
            if i % 4 == 0 {
                turned(&mut labels, x - co * len * 0.1, y - sn * len * 0.1, len * 0.2, wid * 0.98, ang);
            }
        }
        if i % 13 == 0 {
            let r = (1.4 + rng.f() * 2.4) * sc;
            let _ = write!(glints[i % 3], "M{} {}l{} {}l{} {}l{} {}l{} {}Z", n(x), n(y - r * 2.0), n(r * 0.4), n(r * 1.6), n(r * 1.6), n(r * 0.4), n(-r * 1.6), n(r * 0.4), n(-r * 0.4), n(r * 1.6));
        }
    }
    // car batteries and packs: boxes with a lit top and two terminals
    let mut boxes = [String::new(), String::new(), String::new()];
    let mut box_tops = String::new();
    for k in 0..(count / 60) {
        let x = left + width * rng.range(0.06, 0.94);
        let top = ridge_y(x);
        let foot = foot_y(x);
        let r1 = rng.f();
        let bw0 = rng.range(10.0, 18.0);
        let bh_k = rng.range(0.55, 0.8);
        let tilt = rng.range(-14.0, 14.0);
        if foot - top < 24.0 {
            continue;
        }
        let y = top + 6.0 + r1.powf(1.2) * (foot - top - 10.0);
        let sc = cell * (0.62 + 0.38 * clamp01((y - summit) / height));
        let bw = bw0 * sc;
        let bh = bw * bh_k;
        let (sn, co) = tilt.to_radians().sin_cos();
        let p = |dx: f32, dy: f32| (x + dx * co - dy * sn, y + dx * sn + dy * co);
        let dp = bh * 0.38;
        quad(&mut boxes[k % 3], [p(-bw / 2.0, 0.0), p(bw / 2.0, 0.0), p(bw / 2.0, bh), p(-bw / 2.0, bh)]);
        quad(&mut box_tops, [p(-bw / 2.0, 0.0), p(-bw / 2.0 + dp * 0.6, -dp), p(bw / 2.0 + dp * 0.6, -dp), p(bw / 2.0, 0.0)]);
        let t1 = p(-bw * 0.26 + dp * 0.3, -dp * 0.5);
        let t2 = p(bw * 0.26 + dp * 0.3, -dp * 0.5);
        circ(&mut caps, t1.0, t1.1 - sc, 1.7 * sc);
        circ(&mut caps, t2.0, t2.1 - sc, 1.7 * sc);
    }
    // the engraver's fall lines, radiating down from each summit
    let peaks = heap_peaks(seed);
    let apex = |i: usize| (cx + peaks[i].0 * half, base - height * peaks[i].1);
    let fall_lines = |rng: &mut Rng, count: usize, top_of: &dyn Fn(f32) -> f32| -> String {
        let mut d = String::new();
        for _ in 0..count {
            let x = left + width * rng.range(0.02, 0.98);
            let top = top_of(x);
            let foot = foot_y(x);
            let r1 = rng.f();
            let r2 = rng.range(14.0, 46.0);
            if foot - top < 6.0 {
                continue;
            }
            let y = top + 3.0 + r1.powf(0.8) * (foot - top - 3.0);
            let a = apex(heap_shape((x - cx) / half, seed, false).1);
            let (dx, dy) = (x - a.0, y - a.1);
            let dl = (dx * dx + dy * dy).sqrt().max(1.0);
            let dir = (dx / dl, dy / dl);
            let len = r2 * cell;
            let mut s0 = (x - dir.0 * len * 0.3, y - dir.1 * len * 0.3);
            if s0.1 < top_of(s0.0) + 2.0 {
                s0 = (x, y);
            }
            let mut e = (x + dir.0 * len * 0.7, y + dir.1 * len * 0.7);
            e.1 = e.1.min(foot_y(e.0));
            seg(&mut d, s0, e);
        }
        d
    };
    let hachures = fall_lines(&mut rng, (width / 2.6) as usize, &ridge_y);
    // the pickers' switchback paths, worn pale
    let mut tracks = String::new();
    for k in 0..3 {
        let mut x = left + width * (0.22 + 0.27 * k as f32);
        let mut y = foot_y(x) - 2.0;
        let mut dir = if k % 2 == 0 { 1.0 } else { -1.0 };
        let _ = write!(tracks, "M{} {}", n(x), n(y));
        for _ in 0..12 {
            let run = rng.range(28.0, 90.0) * cell;
            let nx = x + dir * run;
            let ny = y - run * rng.range(0.3, 0.55);
            if ny < ridge_y(nx) + 14.0 * cell {
                break;
            }
            // a sagging traverse, then a tight turn
            let mid = (x + dir * run * 0.5, y - run * 0.2 + rng.range(2.0, 6.0) * cell);
            let _ = write!(tracks, "Q{} {} {} {}", n(mid.0), n(mid.1), n(nx), n(ny));
            x = nx;
            y = ny;
            dir = -dir;
        }
    }
    // wires draped over the slope
    let mut wires = [String::new(), String::new(), String::new()];
    for k in 0..9 {
        let x = left + width * rng.range(0.15, 0.85);
        let top = ridge_y(x);
        let mut pts = Vec::new();
        let mut px = x;
        let mut py = top + rng.range(4.0, 30.0);
        for _ in 0..6 {
            pts.push((px, py));
            px += rng.range(-40.0, 40.0) * cell;
            py += rng.range(8.0, 30.0) * cell;
            if py > foot_y(px) {
                break;
            }
        }
        if pts.len() > 2 {
            wires[k % 3].push_str(&curve(&pts));
        }
    }
    // conveyor: a truss climbing the right flank to a hopper near the second summit
    let c_base = (left + width * 0.93, base + 2.0);
    let c_top_x = left + width * 0.66;
    let c_top = (c_top_x, ridge_y(c_top_x) - 30.0 * cell);
    let mut truss = String::new();
    let off = (0.0, -10.0 * cell);
    seg(&mut truss, c_base, c_top);
    seg(&mut truss, (c_base.0 + off.0, c_base.1 + off.1), (c_top.0 + off.0, c_top.1 + off.1));
    let segs = 14;
    for k in 0..segs {
        let u0 = k as f32 / segs as f32;
        let u1 = (k + 1) as f32 / segs as f32;
        let a = (lerp(c_base.0, c_top.0, u0), lerp(c_base.1, c_top.1, u0));
        let b = (lerp(c_base.0, c_top.0, u1) + off.0, lerp(c_base.1, c_top.1, u1) + off.1);
        seg(&mut truss, a, b);
        if k % 3 == 0 {
            let ground = ridge_y(a.0).max(a.1);
            if ground - a.1 > 8.0 {
                seg(&mut truss, a, (a.0, ground));
            }
        }
    }
    let mut belt_cells = String::new();
    for k in 0..12 {
        let u = ((k as f32 / 12.0) + t * 0.035).rem_euclid(1.0);
        let p = (lerp(c_base.0, c_top.0, u) + off.0, lerp(c_base.1, c_top.1, u) + off.1 - 3.0 * cell);
        turned(&mut belt_cells, p.0, p.1, 7.0 * cell, 3.0 * cell, -18.0);
    }
    let hopper = format!("M{} {}l{} {}l{} 0l{} {}Z", n(c_top.0 - 14.0 * cell), n(c_top.1 - 18.0 * cell), n(10.0 * cell), n(20.0 * cell), n(8.0 * cell), n(10.0 * cell), n(-20.0 * cell));
    let motor = format!("M{} {}h{}v{}h{}Z", n(c_base.0 - 6.0 * cell), n(c_base.1 - 14.0 * cell), n(22.0 * cell), n(14.0 * cell), n(-22.0 * cell));
    // the sorting sheds at the left foot, with a stovepipe and a lamp
    let shed_h = height * 0.075;
    let mut walls = String::new();
    let mut roofs = String::new();
    let mut doors = String::new();
    let mut windows = String::new();
    let mut posts = String::new();
    let mut pipe_top = (0.0, 0.0);
    for k in 0..2 {
        let sw = shed_h * (1.7 + 0.5 * k as f32);
        let sx = left - width * 0.07 + k as f32 * shed_h * 2.4;
        let sy = base + apron * 0.35 + k as f32 * shed_h * 0.25;
        let sh = shed_h * (1.0 - 0.15 * k as f32);
        rect(&mut walls, sx, sy - sh, sw, sh);
        let _ = write!(roofs, "M{} {}L{} {}L{} {}L{} {}Z", n(sx - sh * 0.12), n(sy - sh + 1.0), n(sx + sw * 0.15), n(sy - sh * 1.42), n(sx + sw * 1.02), n(sy - sh * 1.32), n(sx + sw + sh * 0.1), n(sy - sh + 1.0));
        rect(&mut doors, sx + sw * 0.12, sy - sh * 0.72, sw * 0.2, sh * 0.72);
        rect(&mut windows, sx + sw * 0.55, sy - sh * 0.7, sw * 0.18, sh * 0.26);
        if k == 1 {
            let px = sx + sw * 0.8;
            rect(&mut posts, px, sy - sh * 1.95, sh * 0.08, sh * 0.6);
            pipe_top = (px + sh * 0.04, sy - sh * 1.95);
        }
    }
    let lamp = (left - width * 0.09, base + apron * 0.2);
    rect(&mut posts, lamp.0, lamp.1 - shed_h * 2.6, shed_h * 0.06, shed_h * 2.6);
    // fires and their smoke, gone out once the grass comes
    let fire_k = clamp01(1.0 - g * 2.2);
    let mut fires = Vec::new();
    let mut smokes = Vec::new();
    for k in 0..3 {
        let x = left + width * (0.3 + 0.19 * k as f32 + rng.range(-0.04, 0.04));
        let top = ridge_y(x);
        let y = top + (foot_y(x) - top) * rng.range(0.25, 0.55);
        if fire_k <= 0.0 {
            continue;
        }
        let flick = 0.8 + 0.2 * noise(t * 7.0 + k as f32 * 3.0, 11);
        let fh = 16.0 * cell * flick * fire_k;
        let fw = 7.0 * cell * fire_k;
        let tip = x + noise(t * 5.0 + k as f32, 2) * 3.0 * cell;
        let flame = format!(
            "M{} {}Q{} {} {} {}Q{} {} {} {}Q{} {} {} {}Z",
            n(x - fw), n(y), n(x - fw * 1.1), n(y - fh * 0.6), n(tip), n(y - fh),
            n(x + fw), n(y - fh * 0.5), n(x + fw), n(y), n(x), n(y + 2.0), n(x - fw), n(y)
        );
        let inner = format!("M{} {}Q{} {} {} {}Q{} {} {} {}Z", n(x - fw * 0.5), n(y), n(x - fw * 0.4), n(y - fh * 0.45), n(tip * 0.5 + x * 0.5), n(y - fh * 0.68), n(x + fw * 0.5), n(y - fh * 0.35), n(x - fw * 0.5), n(y));
        fires.push(svgr!(<g>
            <circle cx={x} cy={y - fh * 0.3} r={fh * 4.2} fill="url(#glow-lamp)" opacity={0.75 * flick * fire_k} />
            <path d={flame} fill="#e8762a" stroke={INK} stroke-width="0.6" />
            <path d={inner} fill="#ffd27a" />
        </g>));
        let smoke_c = if l.night { "#3a3d42" } else { "#4f4a43" };
        smokes.push(plume(x, y - fh, t, 30 + k as u32, 0.95 * cell, smoke_c, 0.75 * fire_k, 0.45));
    }
    // overgrowth: turf rising from the foot over the crest, shrubs, flowers, a wood
    let green = if g > 0.01 {
        let rise = clamp01(g * 1.25);
        let level = move |x: f32| {
            let crest = ridge_y(x).min(smooth_y(x)) - 3.0;
            let wob = ((x * 0.031 + s).sin() * 0.6 + (x * 0.093).sin() * 0.4) * 14.0 * (1.0 - rise);
            (lerp(foot_y(x), crest, rise) + wob).max(crest)
        };
        let mut turf = String::new();
        for i in 0..=cols {
            let x = col_x(i);
            let _ = write!(turf, "{}{} {}", if i == 0 { "M" } else { "L" }, n(x), n(level(x).min(foot_y(x))));
        }
        for i in (0..=cols).rev() {
            let x = col_x(i);
            let _ = write!(turf, "L{} {}", n(x), n(foot_y(x)));
        }
        turf.push('Z');
        let (turf_shade, turf_soft) = runs(&level);
        let mut grng = Rng::new(seed * 13 + 5);
        let lines = fall_lines(&mut grng, (width / 3.0 * g) as usize, &level);
        // tufts along the edge of the turf
        let mut tufts = String::new();
        let mut x = left + 4.0;
        while x < left + width - 4.0 {
            let y = level(x);
            if foot_y(x) - y > 3.0 {
                for b in 0..3 {
                    let hgt = grng.range(4.0, 11.0) * cell;
                    let lean = (b as f32 - 1.0) * 2.5 * cell + (t * 1.3 + x * 0.05).sin() * 1.2;
                    let _ = write!(tufts, "M{} {}q{} {} {} {}", n(x + b as f32 * 1.5), n(y + 1.5), n(lean * 0.3), n(-hgt * 0.5), n(lean), n(-hgt));
                }
            }
            x += grng.range(4.0, 9.0);
        }
        // shrubs and flowers on the turf
        let mut shrub_dark = String::new();
        let mut shrub_lit = String::new();
        let mut blooms = [String::new(), String::new(), String::new()];
        let shrubs = (180.0 * g) as usize;
        for k in 0..shrubs {
            let x = left + width * grng.range(0.04, 0.96);
            let y0 = level(x) + 5.0;
            let foot = foot_y(x);
            let r1 = grng.f();
            let r = grng.range(5.0, 12.0) * cell;
            if foot - y0 < 6.0 {
                continue;
            }
            let y = y0 + r1 * (foot - y0);
            let sc = 0.62 + 0.38 * clamp01((y - summit) / height);
            let r = r * sc;
            circ(&mut shrub_dark, x, y - r * 0.6, r);
            circ(&mut shrub_dark, x - r * 0.8, y - r * 0.35, r * 0.75);
            circ(&mut shrub_dark, x + r * 0.8, y - r * 0.35, r * 0.7);
            circ(&mut shrub_lit, x + from * r * 0.35, y - r * 0.9, r * 0.55);
            if k % 2 == 0 {
                for f in 0..4 {
                    let fx = x + grng.range(-3.0, 3.0) * r;
                    let fy = y + grng.range(0.0, 2.0) * r;
                    if fy < foot {
                        circ(&mut blooms[(k + f) % 3], fx, fy, 1.5 * cell * sc);
                    }
                }
            }
        }
        let mut meadow_light = String::new();
        let mut meadow_dark = String::new();
        for k in 0..40 {
            let x = left + width * grng.range(0.05, 0.95);
            let y0 = level(x) + 8.0;
            let foot = foot_y(x);
            let r1 = grng.f();
            let w = grng.range(30.0, 90.0) * cell;
            if foot - y0 < 10.0 {
                continue;
            }
            let y = y0 + r1 * (foot - y0);
            let pts: Vec<(f32, f32)> = (0..7)
                .map(|j| {
                    let a = j as f32 / 7.0 * std::f32::consts::TAU;
                    let r = 0.7 + 0.3 * ((j as f32 * 2.3 + x).sin());
                    (x + a.cos() * w * 0.5 * r, (y + a.sin() * w * 0.16 * r).min(foot_y(x + a.cos() * w * 0.5 * r)))
                })
                .collect();
            if k % 2 == 0 { meadow_light.push_str(&blob(&pts)); } else { meadow_dark.push_str(&blob(&pts)); }
        }
        let old_paths = if g > 0.6 { tracks.clone() } else { String::new() };
        let mut tree_list = Vec::new();
        let mut trng = Rng::new(seed * 5 + 2);
        let trees = 26;
        for k in 0..trees {
            let x = left + width * trng.range(0.08, 0.92);
            let top = ridge_y(x);
            let y = (top + (foot_y(x) - top) * trng.range(0.05, 0.75)).max(level(x) + 4.0);
            let start = 0.35 + 0.5 * (k as f32 / trees as f32);
            let grow = clamp01((g - start) / 0.35);
            let kind = *trng.pick(&[Tree::Oak, Tree::Birch, Tree::Oak, Tree::Poplar, Tree::Blossom, Tree::Fir]);
            let size = height * trng.range(0.22, 0.4) * (0.62 + 0.38 * clamp01((y - summit) / height));
            if grow > 0.0 && y < foot_y(x) {
                tree_list.push((y, tree(kind, x, y, size, grow, t, sky, seed + k as u64)));
            }
        }
        tree_list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let trees_svg: Vec<Svgr> = tree_list.into_iter().map(|(_, s)| s).collect();
        let [b0, b1, b2] = blooms;
        let turf_op = clamp01(g * 2.0);
        svgr!(<g>
            <g opacity={turf_op}>
                <path d={turf.clone()} fill={l.leaf} stroke={l.leaf_dark} stroke-width="1.2" />
                <path d={meadow_light} fill={lt(l.leaf, 0.18)} opacity="0.5" />
                <path d={meadow_dark} fill={l.leaf_dark} opacity="0.22" />
                <path d={turf_shade.clone()} fill={format!("url(#land-turfshade-{})", sky_name(sky))} opacity={0.75 * l.shadow + 0.2} />
                <path d={turf_soft} fill={format!("url(#land-turfshade-{})", sky_name(sky))} opacity={0.35 * l.shadow + 0.1} />
                <path d={turf_shade} fill="url(#hatch-3)" opacity={0.25 * l.shadow} />
                <path d={old_paths} fill="none" stroke={lt(l.ground, 0.35)} stroke-width={2.2 * cell} stroke-linejoin="round" opacity={0.55 * g} />
                <path d={turf} fill="url(#stipple)" opacity="0.35" />
                <path d={lines} stroke={l.leaf_dark} stroke-width="0.8" opacity="0.55" />
                <path d={tufts} fill="none" stroke={l.leaf_dark} stroke-width="1.0" stroke-linecap="round" />
            </g>
            <path d={shrub_dark} fill={l.leaf_dark} stroke={INK} stroke-width="0.5" stroke-opacity="0.5" />
            <path d={shrub_lit} fill={l.leaf} opacity="0.85" />
            <path d={b0} fill="#f3ecd8" />
            <path d={b1} fill="#e7c25a" />
            <path d={b2} fill="#d98aa0" />
            {trees_svg}
        </g>)
    } else {
        Svgr::default()
    };
    let mound = if l.night { "#1b1c1e".to_owned() } else { far("#3d372f", &l, 0.06) };
    let tw = |k: f32| (((t * (1.3 + k * 0.4) + k * 2.0).sin()) * 0.5 + 0.5).powf(4.0);
    let cell_op = clamp01(1.0 - 1.1 * g);
    let cells_svg: Vec<Svgr> = cells
        .into_iter()
        .zip(palette)
        .map(|(d, (c, _))| svgr!(<path d={d} fill={far(c, &l, 0.08)} stroke="#0d0b09" stroke-width="0.4" />))
        .collect();
    let [g0, g1, g2] = glints;
    let [w0, w1, w2] = wires;
    let [bx0, bx1, bx2] = boxes;
    let wall_c = far(if l.night { "#2b2a28" } else { "#6b5d4a" }, &l, 0.1);
    let roof_c = far(if l.night { "#25272a" } else { "#59595a" }, &l, 0.1);
    let shed_op = clamp01(1.0 - g * 1.6);
    let pipe_smoke = if shed_op > 0.0 { plume(pipe_top.0, pipe_top.1, t, 77, 0.45 * cell, "#5d574e", 0.6 * shed_op, 0.5) } else { Svgr::default() };
    let turf_id = format!("land-turfshade-{}", sky_name(sky));
    svgr!(<g>
        <defs>
            <linearGradient id="land-heapshade" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#0c0a08" stop-opacity="1" />
                <stop offset="1" stop-color="#0c0a08" stop-opacity="0.3" />
            </linearGradient>
            <linearGradient id={turf_id} x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color={l.leaf_dark} stop-opacity="1" />
                <stop offset="1" stop-color={l.leaf_dark} stop-opacity="0.35" />
            </linearGradient>
        </defs>
        <path d={shape.clone()} fill={mound} />
        <path d={shape} fill="url(#stipple)" opacity="0.35" />
        <g opacity={cell_op}>
            {cells_svg}
            <path d={shine} fill="#d8d6cc" opacity="0.4" />
            <path d={labels} fill="#e9e4d4" opacity="0.4" />
            <path d={bx0} fill={far("#2c2a27", &l, 0.08)} stroke={INK} stroke-width="0.6" />
            <path d={bx1} fill={far("#3d4a5a", &l, 0.08)} stroke={INK} stroke-width="0.6" />
            <path d={bx2} fill={far("#5a4a36", &l, 0.08)} stroke={INK} stroke-width="0.6" />
            <path d={box_tops} fill={far("#77736a", &l, 0.08)} stroke={INK} stroke-width="0.6" />
            <path d={caps} fill="#c9c6bb" opacity="0.75" />
        </g>
        <path d={shade.clone()} fill="url(#land-heapshade)" opacity={0.5 * l.shadow} />
        <path d={shade_soft} fill="url(#land-heapshade)" opacity={0.25 * l.shadow} />
        <path d={shade} fill="url(#hatch-3)" opacity={0.3 * l.shadow} />
        <path d={hachures} stroke={INK} stroke-width="0.7" opacity={0.3 * cell_op + 0.1} />
        <g opacity={cell_op}>
            <path d={tracks.clone()} fill="none" stroke={far("#8c8270", &l, 0.1)} stroke-width={2.4 * cell} stroke-linejoin="round" opacity="0.5" />
            <path d={tracks} fill="none" stroke={INK} stroke-width="0.6" opacity="0.4" transform={format!("translate(0 {})", n(1.5 * cell))} />
            <path d={w0} fill="none" stroke="#8a2a1c" stroke-width={1.3 * cell} />
            <path d={w1} fill="none" stroke="#141210" stroke-width={1.3 * cell} />
            <path d={w2} fill="none" stroke="#a88a38" stroke-width={1.1 * cell} />
            <path d={truss} fill="none" stroke="#3a3430" stroke-width={2.0 * cell} />
            <path d={format!("M{} {}L{} {}", n(c_base.0 + off.0), n(c_base.1 + off.1 - 1.0), n(c_top.0 + off.0), n(c_top.1 + off.1 - 1.0))} stroke="#1a1714" stroke-width={3.2 * cell} />
            <path d={belt_cells} fill="#4a5a7a" stroke={INK} stroke-width="0.4" />
            <path d={hopper} fill="#4a413a" stroke={INK} stroke-width="0.9" />
            <path d={motor} fill="#5a5048" stroke={INK} stroke-width="0.9" />
        </g>
        <g fill="#fffbe8" opacity={cell_op}>
            <path d={g0} opacity={tw(0.0)} />
            <path d={g1} opacity={tw(1.0)} />
            <path d={g2} opacity={tw(2.0)} />
        </g>
        <path d={ridge_line} fill="none" stroke={mix(INK, l.leaf_dark, g * 0.8)} stroke-width="1.6" />
        {fires}
        {smokes}
        {green}
        <g opacity={shed_op}>
            {pipe_smoke}
            <path d={walls.clone()} fill={wall_c} stroke={INK} stroke-width="1" />
            <path d={walls} fill="url(#hatch-v)" opacity="0.25" />
            <path d={roofs.clone()} fill={roof_c} stroke={INK} stroke-width="1" />
            <path d={roofs} fill="url(#hatch-v)" opacity="0.4" />
            <path d={doors} fill="#1a1612" />
            <path d={windows} fill={if l.night || l.lit > 0.1 { l.window } else { "#3a3630" }} stroke={INK} stroke-width="0.6" />
            <path d={posts} fill="#2a2420" />
            <circle cx={lamp.0 + shed_h * 0.03} cy={lamp.1 - shed_h * 2.6} r={shed_h * 0.9} fill="url(#glow-lamp)" opacity={if l.night || l.lit > 0.1 { 0.8 } else { 0.0 }} />
            <circle cx={lamp.0 + shed_h * 0.03} cy={lamp.1 - shed_h * 2.6} r={shed_h * 0.1} fill={l.window} stroke={INK} stroke-width="0.6" />
        </g>
    </g>)
}

// ----------------------------------------------------------------------- the sea wall

/// A sea wall of living concrete seen face on from the sea, from x0 to x1 between `top` (the
/// coping) and `bottom` (where the sea meets it): cast panels with lift lines, expansion
/// joints and tie holes, grime and rust weeping down from the coping, a wet tide band with
/// green weed, barnacles and wrack at the foot, weep holes and an outfall, a railing with
/// lamps. Its cracks branch from where the wall was struck and close, one after another,
/// as `heal` goes 0 .. 1: from the tips inward, leaving pale mineral seams with green
/// colonies and a glow at each healing front.
pub fn sea_wall(x0: f32, x1: f32, top: f32, bottom: f32, t: f32, sky: Sky, heal: f32, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let heal = clamp01(heal);
    let mut rng = Rng::new(seed);
    let wall_h = bottom - top;
    let cap_h = (wall_h * 0.07).max(14.0);
    let face_top = top + cap_h;
    let concrete = far("#b9b3a2", &l, 0.05);
    // panels between expansion joints, poured in lifts
    let panel_w = wall_h * 0.62;
    let lifts = 4;
    let lift_h = (bottom - face_top) / lifts as f32;
    let mut panels = [String::new(), String::new(), String::new()];
    let mut joints = String::new();
    let mut ties = String::new();
    let mut rust = String::new();
    let mut lime = String::new();
    let mut x = x0 - rng.f() * panel_w;
    let mut idx = 0;
    while x < x1 {
        let w = panel_w * rng.range(0.9, 1.1);
        for r in 0..lifts {
            let y = face_top + r as f32 * lift_h;
            let k = (idx + r + (rng.next_u64() % 2) as usize) % 3;
            rect(&mut panels[k], x, y, w, lift_h);
            for row in 0..2 {
                let ty = y + lift_h * (0.28 + 0.44 * row as f32);
                let mut tx = x + w * 0.1;
                while tx < x + w - 6.0 {
                    circ(&mut ties, tx, ty, 1.7);
                    if rng.f() < 0.2 {
                        let len = rng.range(8.0, 34.0);
                        let _ = write!(rust, "M{} {}L{} {}L{} {}Z", n(tx - 1.5), n(ty + 1.0), n(tx + 1.5), n(ty + 1.0), n(tx + rng.range(-1.0, 1.0)), n(ty + len));
                    }
                    tx += w * 0.2;
                }
            }
        }
        seg(&mut joints, (x, face_top), (x, bottom + 4.0));
        // lime weeping white from the joint
        let lw = rng.range(14.0, 60.0);
        let _ = write!(lime, "M{} {}q{} {} {} {}q{} {} {} {}Z", n(x - 3.0), n(face_top + lift_h * rng.range(0.5, 2.5)), n(-2.0), n(lw * 0.5), n(2.5), n(lw), n(2.5), n(-lw * 0.5), n(3.5), n(-lw));
        x += w;
        idx += 1;
    }
    let mut lift_lines = String::new();
    for r in 1..lifts {
        let y = face_top + r as f32 * lift_h;
        let _ = write!(lift_lines, "M{} {}H{}", n(x0), n(y), n(x1));
    }
    // grime running down from the coping
    let mut grime = String::new();
    let streaks = ((x1 - x0) / 9.0) as usize;
    for _ in 0..streaks {
        let sx = x0 + rng.f() * (x1 - x0);
        let len = wall_h * rng.range(0.08, 0.5) * rng.f();
        let w = rng.range(1.5, 6.0);
        let _ = write!(grime, "M{} {}h{}l{} {}Z", n(sx), n(face_top), n(w), n(-w * 0.5), n(len));
    }
    // the tide band: wet and dark, a ragged green line of weed at its top, barnacles below
    let tide_y = bottom - wall_h * 0.27;
    let mut tide = format!("M{} {}", n(x0), n(bottom + 6.0));
    let mut algae = String::new();
    let mut algae_pts = Vec::new();
    let mut xx = x0;
    while xx <= x1 + 12.0 {
        let ty = tide_y + (xx * 0.013 + seed as f32).sin() * 9.0 + (xx * 0.051).sin() * 4.0 + rng.range(-2.0, 2.0);
        let _ = write!(tide, "L{} {}", n(xx), n(ty));
        algae_pts.push((xx, ty));
        xx += 12.0;
    }
    let _ = write!(tide, "L{} {}Z", n(x1 + 12.0), n(bottom + 6.0));
    for (i, p) in algae_pts.iter().enumerate() {
        let _ = write!(algae, "{}{} {}", if i == 0 { "M" } else { "L" }, n(p.0), n(p.1 + rng.range(-3.0, 6.0)));
    }
    for p in algae_pts.iter().rev() {
        let _ = write!(algae, "L{} {}", n(p.0), n(p.1 + rng.range(10.0, 26.0)));
    }
    algae.push('Z');
    let mut barnacles = String::new();
    let mut barnacle_dark = String::new();
    for _ in 0..((x1 - x0) / 3.0) as usize {
        let bx = x0 + rng.f() * (x1 - x0);
        let by = bottom - rng.f().powf(1.6) * wall_h * 0.2;
        let r = rng.range(1.0, 2.6);
        circ(&mut barnacles, bx, by, r);
        circ(&mut barnacle_dark, bx, by, r * 0.35);
    }
    // wrack draping at the waterline, swaying
    let mut wrack = String::new();
    let mut wx = x0;
    while wx < x1 {
        let top_y = bottom - wall_h * rng.range(0.025, 0.08);
        let fronds = 2 + (rng.next_u64() % 4) as usize;
        for j in 0..fronds {
            let fx = wx + j as f32 * rng.range(1.5, 4.0);
            let fy = top_y + rng.range(-3.0, 4.0);
            let sway = (t * 1.3 + fx * 0.04).sin() * 4.0 + j as f32 * 1.5;
            let w = rng.range(2.0, 4.5);
            let _ = write!(wrack, "M{} {}Q{} {} {} {}Q{} {} {} {}Z", n(fx), n(fy), n(fx - w + sway * 0.5), n((fy + bottom) * 0.5), n(fx + sway), n(bottom + 6.0), n(fx + w * 1.4 + sway * 0.5), n((fy + bottom) * 0.5), n(fx + w), n(fy));
        }
        wx += rng.range(8.0, 30.0);
    }
    // weep holes and an outfall
    let mut weeps = String::new();
    let mut weep_stain = String::new();
    let mut wpx = x0 + panel_w * 0.5;
    let weep_y = tide_y - lift_h * 0.45;
    while wpx < x1 {
        rect(&mut weeps, wpx - 4.0, weep_y - 3.0, 8.0, 6.0);
        let _ = write!(weep_stain, "M{} {}h{}l{} {}h{}Z", n(wpx - 4.0), n(weep_y + 3.0), n(8.0), n(3.0), n(lift_h * 0.5), n(-14.0));
        wpx += panel_w;
    }
    let out = (x0 + (x1 - x0) * 0.71, bottom - wall_h * 0.2);
    let out_r = wall_h * 0.045;
    let mut trickle = String::new();
    for k in 0..8 {
        let a = ((t * 1.6 + k as f32 / 8.0) % 1.0) * (bottom - out.1 - out_r);
        let _ = write!(trickle, "M{} {}v{}", n(out.0 + (k % 3) as f32 * 2.0 - 2.0), n(out.1 + out_r * 0.6 + a), n(8.0));
    }
    // cracks, branching from the points where the wall was struck
    let mut open = [String::new(), String::new(), String::new()];
    let mut seam = String::new();
    let mut colonies = String::new();
    let mut craters = String::new();
    let mut scars = String::new();
    let mut fronts = Vec::new();
    let mut filling = Vec::new();
    let cracks = 6;
    let pulse = 0.6 + 0.4 * (t * 3.0).sin();
    for c in 0..cracks {
        let ox = x0 + (x1 - x0) * ((c as f32 + rng.range(0.2, 0.8)) / cracks as f32);
        let oy = face_top + (tide_y - face_top) * rng.range(0.15, 0.6);
        let hk = clamp01((heal - c as f32 * 0.07) / 0.58);
        // walk out from the origin: two or three arms, branching as they go
        let mut segs: Vec<((f32, f32), (f32, f32), usize)> = Vec::new();
        let arms = 2 + (rng.next_u64() % 2) as usize;
        let mut stack: Vec<((f32, f32), f32, usize, usize)> = Vec::new();
        for a in 0..arms {
            let (heading, steps) = match a {
                0 => (rng.range(65.0, 115.0), 14 + (rng.f() * 8.0) as usize),
                1 => (rng.range(-140.0, -40.0), 5 + (rng.f() * 5.0) as usize),
                _ => (if rng.f() < 0.5 { rng.range(-25.0, 25.0) } else { rng.range(155.0, 205.0) }, 7 + (rng.f() * 6.0) as usize),
            };
            stack.push(((ox, oy), heading, 0, steps));
        }
        while let Some((p, heading, step0, steps)) = stack.pop() {
            let mut p = p;
            let mut heading = heading;
            for s in step0..steps {
                // jagged about a heading that wanders only slowly
                let ang = heading + rng.range(-30.0, 30.0);
                let len = rng.range(5.0, 12.0);
                let (sn, co) = ang.to_radians().sin_cos();
                let q = (p.0 + co * len, p.1 + sn * len);
                if q.1 < face_top + 8.0 || q.1 > bottom - 6.0 {
                    break;
                }
                segs.push((p, q, s));
                heading += rng.range(-7.0, 7.0);
                if rng.f() < 0.09 && s + 3 < steps && stack.len() < 8 {
                    stack.push((q, heading + rng.range(30.0, 55.0) * if rng.f() < 0.5 { -1.0 } else { 1.0 }, s + 1, s + 1 + (steps - s) / 2));
                }
                p = q;
            }
        }
        let max_s = segs.iter().map(|s| s.2).max().unwrap_or(1).max(1) as f32;
        // the healing front: the open segment nearest to closing
        let mut front: Option<((f32, f32), f32)> = None;
        for (a, b, s) in &segs {
            let f = *s as f32 / max_s;
            // the tips close first
            if f < 1.0 - hk {
                let class = if f < 0.25 { 0 } else if f < 0.6 { 1 } else { 2 };
                seg(&mut open[class], *a, *b);
                if hk > 0.0 && front.map_or(true, |(_, ff)| f > ff) {
                    front = Some((*b, f));
                }
            } else {
                seg(&mut seam, *a, *b);
                if (s + c) % 3 == 0 {
                    circ(&mut colonies, b.0 + 2.5, b.1 + 1.5, 1.8);
                    circ(&mut colonies, b.0 - 2.0, b.1 + 3.0, 1.2);
                }
            }
        }
        // the glow at the front comes up as healing starts and dies away as it finishes,
        // rather than vanishing with the last open segment
        let glow_k = ramp(hk, 0.0, 0.06) * (1.0 - ramp(hk, 0.86, 0.12));
        if let Some((fp, _)) = front {
            if glow_k > 0.002 {
                fronts.push(svgr!(<circle cx={fp.0} cy={fp.1} r="12" fill="url(#glow-green)" opacity={0.7 * pulse * glow_k} />));
            }
        }
        let cr = rng.range(8.0, 15.0);
        let crater = blob(&[(ox - cr, oy), (ox - cr * 0.4, oy - cr * 0.8), (ox + cr * 0.6, oy - cr * 0.7), (ox + cr, oy + cr * 0.1), (ox + cr * 0.3, oy + cr * 0.9), (ox - cr * 0.7, oy + cr * 0.6)]);
        // the crater fills in over the last part of the healing
        let crater_k = 1.0 - ramp(hk, 0.72, 0.28);
        if crater_k >= 0.999 {
            craters.push_str(&crater);
        } else if crater_k > 0.002 {
            filling.push(svgr!(<path d={crater.clone()} fill="#2a2620" opacity={0.55 * crater_k} />));
        }
        if hk > 0.3 {
            scars.push_str(&crater);
        }
    }
    let heal_mean = clamp01(heal * 1.2);
    let tones = [concrete.clone(), dk(&concrete, 0.06), lt(&concrete, 0.05)];
    let [k0, k1, k2] = panels;
    let [o0, o1, o2] = open;
    // the railing and lamps on the coping
    let rail_h = wall_h * 0.13;
    let mut rail = String::new();
    let mut rx = x0;
    while rx < x1 {
        seg(&mut rail, (rx, top), (rx, top - rail_h));
        rx += 30.0;
    }
    let _ = write!(rail, "M{} {}H{}M{} {}H{}", n(x0), n(top - rail_h), n(x1), n(x0), n(top - rail_h * 0.5), n(x1));
    let mut lamps = Vec::new();
    let mut lx = x0 + 160.0;
    let lamp_on = l.night || l.lit > 0.25;
    while lx < x1 {
        let ph = top - rail_h * 2.6;
        lamps.push(svgr!(<g>
            <path d={format!("M{} {}V{}q0 {} {} {}", n(lx), n(top), n(ph), n(-10.0), n(9.0), n(-12.0))} fill="none" stroke="#2a2622" stroke-width="2.6" />
            <circle cx={lx + 10.0} cy={ph - 10.0} r="26" fill="url(#glow-lamp)" opacity={if lamp_on { 0.85 } else { 0.0 }} />
            <path d={format!("M{} {}h{}l{} {}h{}Z", n(lx + 5.0), n(ph - 15.0), n(10.0), n(2.0), n(9.0), n(-14.0))} fill={if lamp_on { l.window } else { "#4a4640" }} stroke={INK} stroke-width="0.9" />
        </g>));
        lx += 420.0;
    }
    let wet = dk(&mix(&concrete, "#3c4a36", 0.35), 0.35);
    svgr!(<g>
        <rect x={x0} y={face_top} width={x1 - x0} height={bottom - face_top + 6.0} fill={dk(&concrete, 0.2)} />
        <path d={k0} fill={tones[0].clone()} />
        <path d={k1} fill={tones[1].clone()} />
        <path d={k2} fill={tones[2].clone()} />
        <rect x={x0} y={face_top} width={x1 - x0} height={bottom - face_top} fill="url(#stipple)" opacity="0.3" />
        <path d={grime} fill="#4a463c" opacity="0.22" />
        <path d={lime} fill="#f1eee2" opacity="0.35" />
        <path d={rust} fill="#8a4a24" opacity="0.45" />
        <path d={joints} stroke={INK} stroke-width="1.6" opacity="0.7" />
        <path d={lift_lines} stroke={dk(&concrete, 0.3)} stroke-width="1.0" opacity="0.6" />
        <path d={ties} fill={dk(&concrete, 0.45)} />
        <path d={weep_stain} fill="#3a372e" opacity="0.3" />
        <path d={weeps} fill="#15120f" />
        <path d={tide.clone()} fill={wet} opacity="0.85" />
        <path d={tide} fill="url(#hatch-h)" opacity="0.3" />
        <path d={algae} fill="#4c6a34" opacity="0.75" />
        <path d={barnacles} fill="#d9d4c4" stroke={INK} stroke-width="0.3" />
        <path d={barnacle_dark} fill="#2a2620" />
        <circle cx={out.0} cy={out.1} r={out_r * 1.3} fill={dk(&concrete, 0.1)} stroke={INK} stroke-width="1.2" />
        <circle cx={out.0} cy={out.1} r={out_r} fill="#120f0c" />
        <path d={trickle} stroke="#dfe6e2" stroke-width="2.0" opacity="0.6" />
        {if craters.is_empty() { Svgr::default() } else { svgr!(<path d={craters} fill="#2a2620" opacity="0.55" />) }}
        {filling}
        <path d={scars} fill="#e9e3cf" opacity={0.75 * heal_mean} />
        <path d={o0} fill="none" stroke="#14110e" stroke-width="3.2" stroke-linejoin="round" stroke-linecap="round" />
        <path d={o1} fill="none" stroke="#14110e" stroke-width="2.0" stroke-linejoin="round" stroke-linecap="round" />
        <path d={o2} fill="none" stroke="#14110e" stroke-width="1.0" stroke-linejoin="round" stroke-linecap="round" />
        <path d={seam.clone()} fill="none" stroke="#9cff8a" stroke-width="6" opacity={0.16 * pulse} stroke-linecap="round" />
        <path d={seam} fill="none" stroke="#f3f0e2" stroke-width="2.0" stroke-linecap="round" opacity="0.95" />
        <path d={colonies} fill="#5fae45" opacity="0.85" />
        {fronts}
        <path d={wrack} fill="#3b3a1c" stroke={INK} stroke-width="0.3" stroke-opacity="0.6" />
        <rect x={x0 - 6.0} y={face_top} width={x1 - x0 + 12.0} height={cap_h * 0.6} fill="#1a1612" opacity="0.35" />
        <rect x={x0 - 8.0} y={top} width={x1 - x0 + 16.0} height={cap_h} fill={lt(&concrete, 0.12)} stroke={INK} stroke-width="1.2" />
        <rect x={x0 - 8.0} y={top + cap_h * 0.72} width={x1 - x0 + 16.0} height={cap_h * 0.28} fill={dk(&concrete, 0.12)} />
        <path d={rail} fill="none" stroke="#2f2b27" stroke-width="2.2" />
        {lamps}
    </g>)
}

/// A rough sea from `y` (where it meets the wall or the shore) down past the bottom of the
/// plate: three rows of swell, the nearer larger and darker, with lit faces under the
/// crests, foam along them and lace between, and spray thrown up to `height` against the
/// wall every few seconds.
pub fn waves(x0: f32, x1: f32, y: f32, height: f32, t: f32, sky: Sky, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    // (depth below y, amplitude, wavenumber, speed, haze)
    let rows = [(0.0, 9.0, 0.013, 1.7, 0.3), (38.0, 16.0, 0.0095, 1.35, 0.15), (92.0, 28.0, 0.0068, 1.05, 0.0)];
    let mut layers = Vec::new();
    for (ri, (off, amp, k, speed, hz)) in rows.into_iter().enumerate() {
        let base = y + off;
        let phase0 = rng.f() * 6.0;
        let mut pts = Vec::new();
        let mut x = x0;
        while x <= x1 + 8.0 {
            let ph = x * k - t * speed + phase0;
            let swell = (ph.sin() * 0.5 + 0.5).powf(2.2) * 2.0 - 0.6;
            let chop = (x * k * 3.1 + t * 2.2 + phase0 * 2.0).sin() * 0.18 + (x * k * 7.3 - t * 3.0).sin() * 0.08;
            pts.push((x, base - amp * (swell + chop), swell));
            x += 8.0;
        }
        let mut body = String::new();
        let mut face = String::new();
        let mut crest_line = String::new();
        let mut foam = String::new();
        for (i, p) in pts.iter().enumerate() {
            let _ = write!(body, "{}{} {}", if i == 0 { "M" } else { "L" }, n(p.0), n(p.1));
            let _ = write!(face, "{}{} {}", if i == 0 { "M" } else { "L" }, n(p.0), n(p.1));
        }
        let _ = write!(body, "L{} {}L{} {}Z", n(x1 + 8.0), n(y + 420.0), n(x0), n(y + 420.0));
        for p in pts.iter().rev() {
            let _ = write!(face, "L{} {}", n(p.0), n(p.1 + (base - p.1).max(0.0) * 1.3 + 2.0));
        }
        face.push('Z');
        let mut stretch: Vec<(f32, f32)> = Vec::new();
        let sc = 1.0 + ri as f32 * 0.35;
        for (i, p) in pts.iter().enumerate() {
            if p.2 > 0.9 {
                stretch.push((p.0, p.1));
            }
            if (p.2 <= 0.9 || i + 1 == pts.len()) && !stretch.is_empty() {
                if stretch.len() > 1 {
                    let m = stretch.len() as f32;
                    let mut cap = String::new();
                    for (k, q) in stretch.iter().enumerate() {
                        let _ = write!(cap, "{}{} {}", if k == 0 { "M" } else { "L" }, n(q.0), n(q.1 - 1.0));
                    }
                    for (k, q) in stretch.iter().enumerate().rev() {
                        let th = (1.5 + 4.5 * (std::f32::consts::PI * (k as f32 + 0.5) / m).sin() + rng.range(-1.0, 1.5)) * sc;
                        let _ = write!(cap, "L{} {}", n(q.0 + rng.range(-2.0, 2.0)), n(q.1 + th));
                    }
                    cap.push('Z');
                    foam.push_str(&cap);
                    crest_line.push_str(&polyline(&stretch));
                    for q in &stretch {
                        if rng.f() < 0.4 {
                            circ(&mut foam, q.0 + rng.range(-4.0, 4.0), q.1 + rng.range(5.0, 12.0) * sc, rng.range(0.8, 1.8) * sc);
                        }
                    }
                }
                stretch.clear();
            }
        }
        // lace: loops of foam drifting in the troughs
        let mut lace = String::new();
        for _ in 0..((x1 - x0) / 26.0) as usize {
            let lx = wrap(x0 + rng.f() * (x1 - x0) + t * 14.0 * (ri as f32 + 1.0), x0, x1);
            let ly = base + rng.range(0.2, 1.6) * amp + 4.0;
            let w = rng.range(6.0, 18.0) * (1.0 + ri as f32 * 0.4);
            let _ = write!(lace, "M{} {}q{} {} {} 0", n(lx), n(ly), n(w * 0.5), n(rng.range(-3.0, 3.0)), n(w));
        }
        let water = far(&mix(l.water_top, l.water_deep, 0.15 + 0.3 * ri as f32), &l, hz);
        let face_c = far(&lt(&mix(l.water_top, "#7fa08e", 0.35), 0.12), &l, hz);
        let sw = 1.0 + ri as f32 * 0.4;
        layers.push(svgr!(<g>
            <path d={body.clone()} fill={water} stroke={INK} stroke-width={0.8 * sw} stroke-opacity="0.55" />
            <path d={face} fill={face_c} opacity="0.55" />
            <path d={body} fill="url(#hatch-h)" opacity="0.2" />
            <path d={lace} fill="none" stroke="#efece2" stroke-width={0.8 * sw} opacity="0.45" />
            <path d={foam} fill="#f1eee4" opacity="0.88" />
            <path d={crest_line} fill="none" stroke="#fbf9f2" stroke-width={0.9 * sw} stroke-linecap="round" opacity="0.9" />
        </g>));
    }
    // spray bursts against the wall, each on its own beat
    let mut column = String::new();
    let mut mist = String::new();
    let mut drops = String::new();
    let bursts = (((x1 - x0) / 380.0) as usize).max(2);
    let cycle = 3.2;
    for b in 0..bursts {
        let sx = x0 + (x1 - x0) * ((b as f32 + 0.5 + rng.range(-0.2, 0.2)) / bursts as f32);
        let age = (t + b as f32 * 1.37 + rng.f()).rem_euclid(cycle) / cycle;
        let rise = (std::f32::consts::PI * age).sin().powf(0.6);
        let h = height * rise;
        let fade = (1.0 - age).powf(0.7);
        // a fan of water flung up the wall: a dense core of droplets, thinning and
        // spreading into mist at the crown, leaning downwind
        let lean = 0.22;
        for _ in 0..46 {
            let f: f32 = rng.f();
            let side = rng.f() - 0.5;
            let rr = rng.range(0.7, 1.3);
            if fade <= 0.05 || h < 6.0 {
                continue;
            }
            let spread = 10.0 + h * 0.6 * f * (0.7 + 0.6 * age);
            let px = sx + side * spread + lean * h * f;
            let py = y - h * f.powf(0.8) + age * age * 30.0 * f;
            let r = (2.5 + 10.0 * f) * rr * (0.6 + 0.5 * age);
            if f < 0.55 {
                circ(&mut column, px, py, r * fade.max(0.4));
            } else {
                circ(&mut mist, px, py, r * 1.4);
            }
        }
        let g = 2.0 * height / (0.9 * 0.9);
        let tau = age * cycle;
        for _ in 0..18 {
            let vx = rng.range(-90.0, 90.0);
            let vy = -g * 0.9 * rng.range(0.7, 1.05);
            let px = sx + vx * tau;
            let py = y + vy * tau + 0.5 * g * tau * tau;
            if py < y + 4.0 {
                circ(&mut drops, px, py, 2.2 * (1.0 - age * 0.5));
            }
        }
    }
    svgr!(<g>
        <path d={mist} fill="#f4f1e8" opacity="0.3" />
        <path d={column} fill="#f4f1e8" opacity="0.6" />
        <path d={drops} fill="#f4f1e8" opacity="0.85" />
        {layers}
    </g>)
}

/// The sea wall in section, the sea on the left up to `water`, the land on the right lower.
pub fn sea_wall_section(x: f32, top: f32, bottom: f32, thick: f32, water: f32, t: f32, sky: Sky, heal: f32, seed: u64) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let concrete = far("#b9b3a2", &l, 0.05);
    let body = format!("M{} {}L{} {}Q{} {} {} {}L{} {}L{} {}Z", n(x), n(bottom), n(x + thick * 0.15), n(top + 24.0), n(x + thick * 0.15), n(top), n(x + thick * 0.4), n(top), n(x + thick), n(top), n(x + thick * 1.25), n(bottom));
    let mut blocks = String::new();
    let mut y = top + 30.0;
    while y < bottom {
        let _ = write!(blocks, "M{} {}H{}", n(x + thick * 0.15), n(y), n(x + thick + (y - top) / (bottom - top) * thick * 0.25));
        y += 34.0;
    }
    let mut cracks = String::new();
    let mut healed = String::new();
    for c in 0..3 {
        let mut px = x + thick * rng.range(0.3, 0.9);
        let mut py = top + 40.0 + c as f32 * 80.0;
        let steps = 6;
        for s in 0..steps {
            let nx = px + rng.range(-12.0, 12.0);
            let ny = py + rng.range(12.0, 22.0);
            if (s as f32) < (1.0 - heal) * steps as f32 {
                let _ = write!(cracks, "M{} {}L{} {}", n(px), n(py), n(nx), n(ny));
            } else {
                let _ = write!(healed, "M{} {}L{} {}", n(px), n(py), n(nx), n(ny));
            }
            px = nx;
            py = ny;
        }
    }
    svgr!(<g>
        <rect x="-20" y={water} width={x + 20.0} height={bottom - water + 20.0} fill={l.water_top} />
        {waves(-20.0, x + 10.0, water, 120.0, t, sky, seed + 1)}
        <path d={body.clone()} fill={concrete} stroke={INK} stroke-width="1.6" />
        <path d={body} fill="url(#stipple)" opacity="0.3" />
        <path d={blocks} stroke="#7a7466" stroke-width="1.0" />
        <path d={cracks} stroke="#1a1612" stroke-width="2.4" fill="none" />
        <path d={healed} stroke="#f3f1e6" stroke-width="2.2" fill="none" />
    </g>)
}

// ---------------------------------------------------------------------------- desert

/// Dunes to the horizon under a hot sky, five ranks deep: each dune with a sharp crest, a
/// long lit windward slope rippled by the wind and a steep slip face in cool shadow (the
/// slip faces turn from the light), sand smoking off the near crests; far mountains and
/// mesas in the haze, a mirage at the horizon with heat shimmer, stones, dry scrub and a
/// line of footprints over the nearest dune.
pub fn desert(sky: Sky, t: f32, seed: u64, horizon: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let lee = -l.from; // the slip faces turn away from the light
    let base_sand = mix(SAND, l.low, 0.18);
    // far mountains and mesas
    let mut range = format!("M-40 {}", n(horizon + 2.0));
    let mut x: f32 = -40.0;
    while x <= 1660.0 {
        let y = horizon - 10.0 - 26.0 * (0.5 + 0.5 * (x * 0.006 + 1.3).sin()).powf(2.0) - 9.0 * (x * 0.021).sin().abs();
        let _ = write!(range, "L{} {}", n(x), n(y));
        x += 24.0;
    }
    let _ = write!(range, "L1660 {}Z", n(horizon + 2.0));
    let mut mesas = String::new();
    for k in 0..3 {
        let mx = rng.range(0.1, 0.9) * 1620.0;
        let mw = rng.range(90.0, 220.0) * (1.0 - 0.2 * k as f32);
        let mh = rng.range(26.0, 50.0);
        let _ = write!(mesas, "M{} {}L{} {}L{} {}L{} {}L{} {}L{} {}Z", n(mx - mw * 0.62), n(horizon + 2.0), n(mx - mw * 0.48), n(horizon - mh * 0.55), n(mx - mw * 0.42), n(horizon - mh), n(mx + mw * 0.4), n(horizon - mh * 0.97), n(mx + mw * 0.47), n(horizon - mh * 0.5), n(mx + mw * 0.65), n(horizon + 2.0));
    }
    let mut out = Vec::new();
    let layers = 5;
    for k in 0..layers {
        let near = k as f32 / (layers - 1) as f32; // 0 far .. 1 near
        let depth = 1.0 - near;
        let y0 = horizon + 6.0 + (792.0 - horizon + 40.0) * ((k + 1) as f32 / layers as f32).powf(1.45);
        let dh = 10.0 + 150.0 * near.powf(1.3);
        let dw = 140.0 + 760.0 * near.powf(1.2);
        // the dunes of this rank: (crest x, height, windward reach, slip reach)
        let mut dunes = Vec::new();
        let mut cx = -120.0 + rng.f() * dw * 0.5;
        while cx < 1760.0 {
            let gap = dw * rng.range(0.55, 1.3);
            let h = dh * rng.range(0.45, 1.25) * (gap / dw).sqrt();
            dunes.push((cx, h, gap * rng.range(0.75, 1.05), h * rng.range(1.1, 1.5)));
            cx += gap;
        }
        let profile = |d: &(f32, f32, f32, f32), x: f32| {
            let (cx, h, ww, sw) = *d;
            let s = (x - cx) * -lee; // positive on the windward side
            if s >= 0.0 {
                let u = (s / ww).min(1.0);
                h * (1.0 - u).powf(1.35) * (1.0 + 0.35 * u)
            } else {
                h * (1.0 + s / sw).max(0.0)
            }
        };
        let height_at = |x: f32| dunes.iter().map(|d| profile(d, x)).fold(0.0f32, f32::max);
        let step = (4.0 + 6.0 * depth).round();
        let mut top = Vec::new();
        let mut x = -60.0;
        while x <= 1680.0 {
            top.push((x, y0 - height_at(x) + (x * 0.05 + k as f32).sin() * 0.8 * near));
            x += step;
        }
        let mut body = format!("M-60 {}", n(820.0));
        for (x, y) in &top {
            let _ = write!(body, "L{} {}", n(*x), n(*y));
        }
        body.push_str("L1680 820Z");
        let mut slip = String::new();
        let mut sheen = String::new();
        let mut ripples = String::new();
        let mut ripple_lit = String::new();
        let mut blowing = String::new();
        for (i, d) in dunes.iter().enumerate() {
            let (cx, h, ww, sw) = *d;
            if height_at(cx) > h + 0.5 {
                continue; // hidden behind a taller neighbour
            }
            let crest = (cx, y0 - h);
            // the slip face: down the silhouette while this dune is in front, then back up
            // to the crest along the foot of the face, seen a little from above
            let mut face = format!("M{} {}", n(crest.0), n(crest.1));
            let mut fx = cx;
            let mut s = 0.0;
            while s < sw {
                s = (s + step * 0.5).min(sw);
                let xx = cx + lee * s;
                let v = profile(d, xx);
                if height_at(xx) > v + 0.5 {
                    break;
                }
                let _ = write!(face, "L{} {}", n(xx), n(y0 - v));
                fx = xx;
            }
            let foot = (fx, y0 - profile(d, fx));
            // the face curls round below the brink toward us, as a barchan's horn does
            let _ = write!(face, "Q{} {} {} {}Q{} {} {} {}Z", n(cx + lee * sw * 0.95), n(y0 + h * 0.34), n(cx - lee * ww * 0.07), n(y0 + h * 0.24), n(cx - lee * ww * 0.1), n(y0 - h * 0.32), n(crest.0), n(crest.1));
            let _ = foot;
            slip.push_str(&face);
            // the sheen on the windward slope just below the crest
            let wx = cx - lee * ww * 0.55;
            let _ = write!(sheen, "M{} {}Q{} {} {} {}Q{} {} {} {}Z", n(crest.0), n(crest.1), n(cx - lee * ww * 0.25), n(y0 - h * 0.55), n(wx), n(y0 - profile(d, wx)), n(cx - lee * ww * 0.3), n(y0 - h * 0.3), n(cx + lee * 2.0), n(y0 - h * 0.62));
            // ripples across the windward slope
            if near > 0.2 {
                let gap = 3.0 + 7.0 * near;
                let rows = ((h * 0.9) / gap) as usize;
                for r in 1..rows {
                    let mut first = true;
                    let mut s = 4.0 + r as f32 * 2.0;
                    while s < ww * 0.95 {
                        let xx = cx - lee * s;
                        let v = profile(d, xx);
                        let y = y0 - v + r as f32 * gap * (0.6 + 0.4 * s / ww) + (xx * 0.09 + r as f32 * 1.7).sin() * 1.4 * near;
                        if height_at(xx) > v + 0.5 || y > y0 + 2.0 {
                            break;
                        }
                        let _ = write!(ripples, "{}{} {}", if first { "M" } else { "L" }, n(xx), n(y));
                        let _ = write!(ripple_lit, "{}{} {}", if first { "M" } else { "L" }, n(xx), n(y - 1.1));
                        first = false;
                        s += step;
                    }
                }
            }
            // sand smoking off the crest, downwind
            if near > 0.45 {
                for j in 0..14 {
                    let age = (t * 0.7 + j as f32 / 14.0 + i as f32 * 0.31).rem_euclid(1.0);
                    let px = cx + lee * age * sw * 1.4 + noise(j as f32 + i as f32 * 3.0, 4) * 4.0;
                    let py = crest.1 - (std::f32::consts::PI * age).sin() * h * 0.07 + age * h * 0.25;
                    circ(&mut blowing, px, py, (0.7 + 0.7 * (1.0 - age)) * near);
                }
            }
        }
        let sand = far(&base_sand, &l, depth * 0.62);
        let shadow = far(&mix(&dk(&base_sand, 0.44), "#5e4058", 0.3), &l, depth * 0.55);
        let slip_id = format!("land-slip-{}-{}", k, sky_name(sky));
        let lit = far(&lt(&base_sand, 0.14), &l, depth * 0.6);
        let ink_op = 0.18 + 0.55 * near;
        out.push(svgr!(<g>
            <path d={body.clone()} fill={sand.clone()} />
            <path d={body.clone()} fill="url(#land-trough)" />
            <path d={sheen} fill={lit} opacity="0.7" />
            <path d={ripples} fill="none" stroke={dk(&sand, 0.22)} stroke-width={0.5 + 0.5 * near} opacity="0.65" />
            <path d={ripple_lit} fill="none" stroke={lt(&sand, 0.25)} stroke-width={0.4 + 0.4 * near} opacity="0.5" />
            <defs>
                <linearGradient id={slip_id.clone()} x1="0" y1="0" x2="0" y2="1">
                    <stop offset="0" stop-color={shadow.clone()} stop-opacity="0.95" />
                    <stop offset="0.7" stop-color={shadow.clone()} stop-opacity="0.7" />
                    <stop offset="1" stop-color={shadow} stop-opacity="0.35" />
                </linearGradient>
            </defs>
            <path d={slip.clone()} fill={format!("url(#{})", slip_id)} opacity={if k == 0 { 0.0 } else if k == 1 { 0.6 } else { 1.0 }} />
            <path d={slip} fill="url(#hatch-2)" opacity={0.25 * near} />
            <path d={body} fill="none" stroke={INK} stroke-width={0.6 + 0.8 * near} stroke-opacity={ink_op} />
            <path d={blowing} fill={lt(&sand, 0.2)} opacity="0.6" />
        </g>));
    }
    // the mirage and the shimmer above the horizon
    let mut shimmer = String::new();
    for k in 0..6 {
        let y = horizon - 4.0 + k as f32 * 5.0;
        let mut first = true;
        let mut x = -20.0;
        while x < 1640.0 {
            let yy = y + (x * 0.03 + t * 3.0 + k as f32).sin() * 1.6;
            let _ = write!(shimmer, "{}{} {}", if first { "M" } else { "L" }, n(x), n(yy));
            first = false;
            x += 16.0;
        }
    }
    // stones, scrub and footprints on the nearest ground
    let mut stones = String::new();
    let mut stone_lit = String::new();
    for _ in 0..22 {
        let x = rng.f() * 1620.0;
        let y = horizon + 120.0 + rng.f() * (760.0 - horizon - 120.0);
        let r = 2.0 + rng.f() * 7.0 * (y - horizon) / 400.0;
        ell(&mut stones, x, y, r, r * 0.55);
        ell(&mut stone_lit, x + l.from * r * 0.3, y - r * 0.2, r * 0.5, r * 0.25);
    }
    let mut scrub = String::new();
    for _ in 0..7 {
        let x = rng.f() * 1620.0;
        let y = horizon + 200.0 + rng.f() * (780.0 - horizon - 200.0);
        let s = 0.4 + (y - horizon) / 300.0;
        for b in 0..11 {
            let a = (-160.0 + b as f32 * 14.0 + rng.range(-6.0, 6.0)).to_radians();
            let len = rng.range(8.0, 18.0) * s;
            let _ = write!(scrub, "M{} {}q{} {} {} {}", n(x), n(y), n(a.cos() * len * 0.3), n(a.sin() * len * 0.6), n(a.cos() * len), n(a.sin() * len));
        }
    }
    let mut prints = String::new();
    let mut fx: f32 = 120.0;
    while fx < 1500.0 {
        let u = (fx - 120.0) / 1380.0;
        let fy = 760.0 - u * 90.0 + (u * 9.0).sin() * 12.0;
        let side = if ((fx / 15.0) as i32) % 2 == 0 { -2.5 } else { 2.5 };
        let sc = 1.2 - u * 0.6;
        ell(&mut prints, fx, fy + side * sc, 2.6 * sc, 1.3 * sc);
        fx += 15.0 * sc;
    }
    svgr!(<g>
        <defs>
            <linearGradient id="land-trough" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#5a3a1c" stop-opacity="0" />
                <stop offset="0.35" stop-color="#5a3a1c" stop-opacity="0.22" />
                <stop offset="1" stop-color="#5a3a1c" stop-opacity="0.35" />
            </linearGradient>
        </defs>
        <path d={range} fill={far("#a8836a", &l, 0.78)} />
        <path d={mesas.clone()} fill={far("#b9805a", &l, 0.62)} stroke={INK} stroke-width="0.6" stroke-opacity="0.25" />
        <path d={mesas} fill="url(#hatch-v)" opacity="0.12" />
        <rect x="-20" y={horizon - 3.0} width="1660" height="9" fill={lt(l.low, 0.35)} opacity="0.55" />
        {out}
        <path d={shimmer} fill="none" stroke={lt(l.low, 0.3)} stroke-width="1.0" opacity="0.35" />
        <path d={prints} fill={dk(SAND, 0.35)} opacity="0.55" />
        <path d={stones} fill="#7a5f45" stroke={INK} stroke-width="0.6" />
        <path d={stone_lit} fill="#b59a76" opacity="0.6" />
        <path d={scrub} fill="none" stroke="#4a3b28" stroke-width="1.1" stroke-linecap="round" />
    </g>)
}

// --------------------------------------------------------------------------- country

/// English country in true perspective down from `horizon`: a patchwork of fields (plough
/// with its furrows, wheat, barley, mown pasture with sheep, a yellow field of rape) bounded
/// by hedgerows running away to the vanishing point and across, hedgerow oaks, a winding
/// lane, a farm with its barn and silo, and a village with a spire on the horizon.
pub fn fields(sky: Sky, t: f32, seed: u64, horizon: f32) -> Svgr<'static> {
    let l = light(sky);
    let mut rng = Rng::new(seed);
    let bottom = 812.0;
    let vx = 810.0;
    let kz = bottom - horizon; // y = horizon + kz / z
    let kx = 520.0; // x = vx + X * kx / z
    let to_screen = |xw: f32, z: f32| (vx + xw * kx / z, horizon + kz / z);
    let depths: Vec<f32> = (0..13).map(|j| 0.8 * 1.55f32.powi(j)).collect();
    let cols: Vec<f32> = (-9..=9).map(|i| i as f32 * 1.0 + rng.range(-0.3, 0.3)).collect();
    // a gentle wobble so hedges are not ruled lines
    let wob = |xw: f32, z: f32| xw + 0.08 * (z * 1.7 + xw * 2.3).sin();
    let palette: [(&str, u8); 7] = [("#8a6a46", 0), ("#c9b26a", 1), ("#b5ad6c", 1), ("#7f9a4e", 2), ("#6f8f46", 2), ("#d6c44c", 1), ("#9aa05a", 2)];
    let mut field_fill: Vec<String> = vec![String::new(); palette.len()];
    let mut furrows = String::new();
    let mut rows_lit = String::new();
    let mut stripes = String::new();
    let mut sheep = String::new();
    let mut hedges = String::new();
    let mut hedge_tops = String::new();
    let mut far_trees = String::new();
    let mut far_tree_lit = String::new();
    let mut near_trees = Vec::new();
    for j in 0..depths.len() - 1 {
        let (z0, z1) = (depths[j + 1], depths[j]); // far edge, near edge
        for i in 0..cols.len() - 1 {
            let (xa, xb) = (cols[i], cols[i + 1]);
            let p = [to_screen(wob(xa, z0), z0), to_screen(wob(xb, z0), z0), to_screen(wob(xb, z1), z1), to_screen(wob(xa, z1), z1)];
            if p[1].0 < -200.0 || p[0].0 > 1820.0 {
                continue;
            }
            let r1 = rng.next_u64();
            let k = (r1 % palette.len() as u64) as usize;
            let k = if k == 5 && rng.f() < 0.6 { 1 } else { k };
            quad(&mut field_fill[k], p);
            let kind = palette[k].1;
            let lines = (10.0 + 30.0 / z1) as usize;
            for f in 0..lines {
                let u = (f as f32 + 0.5) / lines as f32;
                let xw = lerp(xa, xb, u);
                let a = to_screen(wob(xw, z0), z0);
                let b = to_screen(wob(xw, z1), z1);
                match kind {
                    0 => seg(&mut furrows, a, b),
                    1 if f % 2 == 0 => seg(&mut rows_lit, a, b),
                    2 if f % 6 < 3 && lines > 14 => {
                        let a2 = to_screen(wob(xw + (xb - xa) / lines as f32, z0), z0);
                        let b2 = to_screen(wob(xw + (xb - xa) / lines as f32, z1), z1);
                        quad(&mut stripes, [a, a2, b2, b]);
                    }
                    _ => {}
                }
            }
            if kind == 2 && rng.f() < 0.35 {
                for _ in 0..(3 + (rng.f() * 6.0) as usize) {
                    let zs = lerp(z0, z1, rng.range(0.2, 0.8));
                    let (sx, sy) = to_screen(lerp(xa, xb, rng.range(0.15, 0.85)), zs);
                    let s = 9.0 / zs;
                    ell(&mut sheep, sx, sy - s * 0.3, s * 0.55, s * 0.32);
                }
            }
            // hedgerows: along the field's left side and its far side, most of the time
            let th = 0.022;
            if rng.f() < 0.6 {
                let mut z = z1;
                while z < z0 {
                    let (hx, hy) = to_screen(wob(xa, z), z);
                    let r = th * kx / z * rng.range(0.75, 1.25);
                    circ(&mut hedges, hx, hy - r * 0.6, r);
                    circ(&mut hedge_tops, hx - r * 0.25 * l.from, hy - r, r * 0.45);
                    z += th * 0.7 * z;
                }
            }
            if rng.f() < 0.55 {
                let steps = (((p[1].0 - p[0].0).abs() / (th * kx / z0 * 1.1)) as usize).max(2);
                for s in 0..=steps {
                    let xw = lerp(xa, xb, s as f32 / steps as f32);
                    let (hx, hy) = to_screen(wob(xw, z0), z0);
                    let r = th * kx / z0 * rng.range(0.75, 1.25);
                    circ(&mut hedges, hx, hy - r * 0.6, r);
                    circ(&mut hedge_tops, hx - r * 0.25 * l.from, hy - r, r * 0.45);
                }
            }
            // an oak in the hedge now and then
            if rng.f() < 0.22 {
                let zt = lerp(z1, z0, rng.f());
                let (tx, ty) = to_screen(wob(xa, zt), zt);
                let size = 0.5 * kx / zt * 0.55;
                if size > 240.0 {
                    // too near: it would hide the country
                } else if size > 70.0 && near_trees.len() < 4 && (-60.0..1680.0).contains(&tx) {
                    let kind = if near_trees.len() % 2 == 0 { Tree::Oak } else { Tree::Poplar };
                    near_trees.push((ty, tree(kind, tx, ty, size, 1.0, t, sky, seed + 60 + near_trees.len() as u64)));
                } else if size <= 70.0 {
                    let r = size * 0.32;
                    seg(&mut far_trees, (tx, ty), (tx, ty - size * 0.45));
                    circ(&mut far_trees, tx, ty - size * 0.62, r);
                    circ(&mut far_trees, tx - r * 0.7, ty - size * 0.5, r * 0.75);
                    circ(&mut far_trees, tx + r * 0.7, ty - size * 0.52, r * 0.7);
                    circ(&mut far_tree_lit, tx - l.from * r * 0.3, ty - size * 0.72, r * 0.55);
                }
            }
        }
    }
    // the lane winding away to the left of the vanishing point
    let mut lane_l = Vec::new();
    let mut lane_r = Vec::new();
    let mut z: f32 = 0.75;
    while z < 60.0 {
        let xw = -1.4 + 0.5 * (z * 0.55).sin() + 0.02 * z;
        lane_l.push(to_screen(xw - 0.09, z));
        lane_r.push(to_screen(xw + 0.09, z));
        z *= 1.12;
    }
    lane_r.reverse();
    let mut lane_pts = lane_l.clone();
    lane_pts.extend(lane_r);
    let lane = polygon_path(&lane_pts);
    // the farm, middle distance
    let zf = 4.2;
    let (fx, fy) = to_screen(2.3, zf);
    let fs = kx / zf * 0.12;
    let mut farm_walls = String::new();
    let mut farm_roofs = String::new();
    let mut barn_roof = String::new();
    let mut farm_dark = String::new();
    rect(&mut farm_walls, fx, fy - fs, fs * 1.4, fs);
    let _ = write!(farm_roofs, "M{} {}L{} {}L{} {}L{} {}Z", n(fx - fs * 0.08), n(fy - fs), n(fx + fs * 0.2), n(fy - fs * 1.55), n(fx + fs * 1.2), n(fy - fs * 1.55), n(fx + fs * 1.48), n(fy - fs));
    rect(&mut farm_dark, fx + fs * 0.15, fy - fs * 0.75, fs * 0.2, fs * 0.25);
    rect(&mut farm_dark, fx + fs * 0.9, fy - fs * 0.75, fs * 0.2, fs * 0.25);
    rect(&mut farm_dark, fx + fs * 0.55, fy - fs * 0.5, fs * 0.22, fs * 0.5);
    rect(&mut farm_dark, fx + fs * 1.05, fy - fs * 1.75, fs * 0.12, fs * 0.3);
    let bx = fx + fs * 1.9;
    rect(&mut farm_walls, bx, fy - fs * 1.1, fs * 2.2, fs * 1.1);
    let _ = write!(barn_roof, "M{} {}L{} {}L{} {}L{} {}Z", n(bx - fs * 0.1), n(fy - fs * 1.1), n(bx + fs * 0.25), n(fy - fs * 1.9), n(bx + fs * 1.95), n(fy - fs * 1.9), n(bx + fs * 2.3), n(fy - fs * 1.1));
    rect(&mut farm_dark, bx + fs * 0.8, fy - fs * 0.8, fs * 0.6, fs * 0.8);
    let silo = format!("M{} {}V{}A{} {} 0 0 1 {} {}V{}Z", n(bx + fs * 2.5), n(fy), n(fy - fs * 2.2), n(fs * 0.3), n(fs * 0.3), n(bx + fs * 3.1), n(fy - fs * 2.2), n(fy));
    // the village and its spire on the horizon
    let mut village = String::new();
    let vxx = 1180.0;
    for k in 0..9 {
        let hx = vxx + (k as f32 - 4.0) * 16.0 + rng.range(-4.0, 4.0);
        let hh = rng.range(5.0, 9.0);
        let _ = write!(village, "M{} {}v{}l{} {}l{} {}v{}Z", n(hx), n(horizon + 1.0), n(-hh), n(7.0), n(-5.0), n(7.0), n(5.0), n(hh));
    }
    let _ = write!(village, "M{} {}v{}l{} {}l{} {}v{}Z", n(vxx + 10.0), n(horizon + 1.0), n(-18.0), n(4.0), n(-30.0), n(4.0), n(30.0), n(18.0));
    let mut treeline = format!("M-20 {}", n(horizon + 2.0));
    let mut tx: f32 = -20.0;
    while tx < 1660.0 {
        let r = rng.range(2.0, 5.5);
        let _ = write!(treeline, "L{} {}A{} {} 0 0 1 {} {}", n(tx), n(horizon - r * 0.6), n(r), n(r), n(tx + r * 1.6), n(horizon - r * 0.4));
        tx += r * 1.6;
    }
    let _ = write!(treeline, "L1660 {}Z", n(horizon + 2.0));
    let field_svg: Vec<Svgr> = field_fill
        .into_iter()
        .zip(palette)
        .map(|(d, (c, _))| svgr!(<path d={d} fill={far(c, &l, 0.18)} stroke={INK} stroke-width="0.5" stroke-opacity="0.35" />))
        .collect();
    near_trees.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let near_svg: Vec<Svgr> = near_trees.into_iter().map(|(_, s)| s).collect();
    let smoke = plume(fx + fs * 1.11, fy - fs * 1.75, t, 61, 0.25, "#8a857a", 0.5, 0.6);
    svgr!(<g>
        <rect x="-20" y={horizon - 1.0} width="1660" height={bottom - horizon + 10.0} fill={far("#8a9a4e", &l, 0.5)} />
        {field_svg}
        <path d={stripes} fill="#e8edc8" opacity="0.13" />
        <path d={furrows} stroke="#4d3a24" stroke-width="0.7" opacity="0.45" />
        <path d={rows_lit} stroke="#f0e2a0" stroke-width="0.7" opacity="0.4" />
        <rect x="-20" y={horizon - 1.0} width="1660" height={(bottom - horizon) * 0.25} fill={l.haze} opacity="0.35" />
        <path d={treeline} fill={far(l.leaf_dark, &l, 0.6)} />
        <path d={village} fill={far("#7a6a5a", &l, 0.55)} stroke={far(INK, &l, 0.6)} stroke-width="0.5" />
        <path d={lane} fill={far("#c9b88e", &l, 0.15)} stroke={INK} stroke-width="0.7" stroke-opacity="0.45" />
        <path d={sheep} fill="#f2efe4" stroke={INK} stroke-width="0.4" />
        <path d={hedges} fill={l.leaf_dark} />
        <path d={hedge_tops} fill={l.leaf} opacity="0.6" />
        <path d={far_trees} fill={l.leaf_dark} stroke={l.leaf_dark} stroke-width="1.2" />
        <path d={far_tree_lit} fill={l.leaf} opacity="0.6" />
        {smoke}
        <path d={farm_walls} fill="#d8ccb0" stroke={INK} stroke-width="0.8" />
        <path d={farm_roofs} fill="#6e5a4c" stroke={INK} stroke-width="0.8" />
        <path d={barn_roof} fill="#7a3e2c" stroke={INK} stroke-width="0.8" />
        <path d={silo} fill="#b9b8b0" stroke={INK} stroke-width="0.8" />
        <path d={farm_dark} fill="#2a2420" />
        {near_svg}
    </g>)
}

fn polygon_path(pts: &[(f32, f32)]) -> String {
    let mut d = String::new();
    for (i, p) in pts.iter().enumerate() {
        let _ = write!(d, "{}{} {}", if i == 0 { "M" } else { "L" }, n(p.0), n(p.1));
    }
    d.push('Z');
    d
}

/// A lattice pylon of the English kind standing on `base`, `h` tall: splayed legs braced in
/// X panels up to a waist, a cage carrying three cross arms a side (the middle longest),
/// each a braced triangle with an insulator string hanging from its tip, and the earth-wire
/// peak. Returns its drawing and the wire points (each arm's left then right, top to
/// bottom, then the peak).
pub fn pylon(x: f32, base: f32, h: f32, sky: Sky, haze: f32) -> (Svgr<'static>, Vec<(f32, f32)>) {
    let l = light(sky);
    let steel = far("#3e3f3d", &l, haze);
    let mut legs = String::new();
    let mut brace = String::new();
    let y = |f: f32| base - h * f;
    let half = |f: f32| {
        if f < 0.5 {
            lerp(0.115, 0.04, (f / 0.5).powf(0.8))
        } else if f < 0.88 {
            0.04 - (f - 0.5) * 0.02
        } else {
            lerp(0.032, 0.004, (f - 0.88) / 0.12)
        }
    };
    // legs and body, sampled
    let levels = [0.0, 0.09, 0.18, 0.27, 0.36, 0.44, 0.5, 0.56, 0.63, 0.7, 0.77, 0.84, 0.88, 0.94, 1.0];
    for w in levels.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (la, lb) = ((x - h * half(a), y(a)), (x - h * half(b), y(b)));
        let (ra, rb) = ((x + h * half(a), y(a)), (x + h * half(b), y(b)));
        seg(&mut legs, la, lb);
        seg(&mut legs, ra, rb);
        if b < 0.99 {
            seg(&mut brace, la, rb);
            seg(&mut brace, ra, lb);
            seg(&mut brace, lb, rb);
        }
    }
    // cross arms: (height fraction, reach)
    let arms = [(0.84, 0.17), (0.7, 0.2), (0.56, 0.17)];
    let mut insul = String::new();
    let mut tips = Vec::new();
    for (f, reach) in arms {
        let ay = y(f);
        let depth = h * 0.035;
        let bw = h * half(f);
        for side in [-1.0f32, 1.0] {
            let root_top = (x + side * bw, ay);
            let root_bot = (x + side * h * half(f - 0.035), ay + depth);
            let tip = (x + side * h * reach, ay + depth * 0.15);
            seg(&mut legs, root_top, tip);
            seg(&mut legs, root_bot, tip);
            // braced in a zig-zag
            let panels = 4;
            for p in 0..panels {
                let u0 = p as f32 / panels as f32;
                let u1 = (p + 1) as f32 / panels as f32;
                let top0 = (lerp(root_top.0, tip.0, u0), lerp(root_top.1, tip.1, u0));
                let bot1 = (lerp(root_bot.0, tip.0, u1), lerp(root_bot.1, tip.1, u1));
                let top1 = (lerp(root_top.0, tip.0, u1), lerp(root_top.1, tip.1, u1));
                seg(&mut brace, top0, bot1);
                seg(&mut brace, bot1, top1);
            }
            // the insulator string: a stack of discs
            let len = h * 0.06;
            let discs = 6;
            for dsk in 0..discs {
                let dy = tip.1 + len * (dsk as f32 + 0.5) / discs as f32;
                ell(&mut insul, tip.0, dy, h * 0.007, h * 0.0025);
            }
            tips.push((tip.0, tip.1 + len));
        }
    }
    tips.push((x, y(1.0)));
    let stroke = (h * 0.006).max(0.5);
    (
        svgr!(<g fill="none" stroke={steel.clone()} stroke-linecap="round">
            <path d={legs} stroke-width={stroke * 1.4} />
            <path d={brace} stroke-width={stroke * 0.6} opacity="0.85" />
            <path d={insul} fill={far("#c9c4b4", &l, haze)} stroke-width={stroke * 0.4} />
        </g>),
        tips,
    )
}

/// A line of pylons marching from (x0, base) toward (x1, base_far) in true perspective
/// (each farther one smaller by the same distance, fading into the haze), strung with
/// sagging conductors and an earth wire, the near wires running out of the picture; `pulse`
/// sends a glow of that colour travelling along them.
pub fn pylons(x0: f32, base: f32, x1: f32, base_far: f32, h: f32, count: usize, sky: Sky, t: f32, pulse: Option<&'static str>) -> Svgr<'static> {
    let l = light(sky);
    let last = (count.max(2) - 1) as f32;
    let c = (1.0 / 0.22 - 1.0) / last; // the farthest stands at 0.22 of the nearest
    let scale = |k: f32| 1.0 / (1.0 + k * c);
    let place = |k: f32| {
        let s = scale(k);
        let p = (1.0 - s) / (1.0 - scale(last));
        (lerp(x0, x1, p), lerp(base, base_far, p), s)
    };
    let mut drawings = Vec::new();
    let mut all_tips: Vec<Vec<(f32, f32)>> = Vec::new();
    let mut scales = Vec::new();
    // a pylon behind the viewer, off the picture, for the near wires to run to
    let (bx, bb, bs) = place((1.0 / 1.8 - 1.0) / c);
    all_tips.push(pylon(bx, bb, h * bs, sky, 0.0).1);
    scales.push(bs);
    for k in 0..count {
        let (x, b, s) = place(k as f32);
        let (svg, tips) = pylon(x, b, h * s, sky, (1.0 - s) * 0.75);
        drawings.push(svg);
        all_tips.push(tips);
        scales.push(s);
    }
    drawings.reverse();
    let mut wires = String::new();
    let mut glows = String::new();
    for k in 0..all_tips.len() - 1 {
        let s_avg = (scales[k] + scales[k + 1]) * 0.5;
        for w in 0..all_tips[k].len().min(all_tips[k + 1].len()) {
            let a = all_tips[k][w];
            let b = all_tips[k + 1][w];
            let sag = h * 0.07 * s_avg;
            let ctrl = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5 + sag * 2.0);
            let _ = write!(wires, "M{} {}Q{} {} {} {}", n(a.0), n(a.1), n(ctrl.0), n(ctrl.1), n(b.0), n(b.1));
            if pulse.is_some() && k > 0 {
                let u = (t * 0.45 + w as f32 * 0.13 + k as f32 * 0.5).rem_euclid(1.0);
                let qx = (1.0 - u).powi(2) * a.0 + 2.0 * (1.0 - u) * u * ctrl.0 + u * u * b.0;
                let qy = (1.0 - u).powi(2) * a.1 + 2.0 * (1.0 - u) * u * ctrl.1 + u * u * b.1;
                circ(&mut glows, qx, qy, 3.2 * s_avg.sqrt());
            }
        }
    }
    let glow_svg = pulse.map_or_else(Svgr::default, |col| {
        svgr!(<g>
            <path d={glows.clone()} fill={col} opacity="0.35" stroke={col} stroke-width="6" />
            <path d={glows} fill="#ffffff" />
        </g>)
    });
    svgr!(<g>
        {drawings}
        <path d={wires} fill="none" stroke={far("#2a2a28", &l, 0.15)} stroke-width="0.9" />
        {glow_svg}
    </g>)
}

// ---------------------------------------------------------------------------- maglev

/// An elevated maglev guideway from x0 to x1 at `y` (its top), on T-shaped piers down to
/// `ground`, and a train floating over it with its lead car's nose at `train_x`.
pub fn maglev(x0: f32, x1: f32, y: f32, ground: f32, scale: f32, t: f32, sky: Sky, train_x: f32) -> Svgr<'static> {
    let l = light(sky);
    let beam = far("#d6d0c2", &l, 0.05);
    let mut piers = String::new();
    let mut px = x0 + 40.0 * scale;
    while px < x1 {
        let _ = write!(piers, "M{} {}h{}l{} {}v{}h{}v{}l{} {}Z", n(px - 26.0 * scale), n(y + 22.0 * scale), n(52.0 * scale), n(-16.0 * scale), n(14.0 * scale), n(ground - y - 36.0 * scale), n(-20.0 * scale), n(-(ground - y - 36.0 * scale)), n(-16.0 * scale), n(-14.0 * scale));
        px += 220.0 * scale;
    }
    let cars = 4;
    let car_l = 150.0 * scale;
    let gap = 6.0 * scale;
    let ty = y - 8.0 * scale;
    let mut bodies = String::new();
    let mut windows = String::new();
    let mut stripe = String::new();
    for c in 0..cars {
        let back = train_x - (c as f32 + 1.0) * (car_l + gap);
        let front = back + car_l;
        if c == 0 {
            let _ = write!(bodies, "M{} {}L{} {}Q{} {} {} {}Q{} {} {} {}L{} {}Z", n(back), n(ty), n(back), n(ty - 34.0 * scale), n(front - 40.0 * scale), n(ty - 36.0 * scale), n(front - 18.0 * scale), n(ty - 24.0 * scale), n(front + 8.0 * scale), n(ty - 10.0 * scale), n(front), n(ty), n(back), n(ty));
        } else {
            let _ = write!(bodies, "M{} {}h{}q{} 0 {} {}v{}q0 {} {} {}h{}q{} 0 {} {}v{}q0 {} {} {}Z", n(back + 6.0 * scale), n(ty - 36.0 * scale), n(car_l - 12.0 * scale), n(6.0 * scale), n(6.0 * scale), n(6.0 * scale), n(30.0 * scale), n(0.0), n(0.0), n(0.0), n(-(car_l)), n(0.0), n(0.0), n(0.0), n(-30.0 * scale), n(-6.0 * scale), n(6.0 * scale), n(-6.0 * scale));
        }
        let mut wx = back + 14.0 * scale;
        while wx < front - (if c == 0 { 46.0 } else { 14.0 }) * scale {
            rect(&mut windows, wx, ty - 28.0 * scale, 14.0 * scale, 9.0 * scale);
            wx += 20.0 * scale;
        }
        rect(&mut stripe, back + 2.0 * scale, ty - 14.0 * scale, car_l - (if c == 0 { 20.0 } else { 4.0 }) * scale, 3.0 * scale);
    }
    let speed_lines = {
        let mut d = String::new();
        for k in 0..6 {
            let yy = ty - 30.0 * scale + k as f32 * 5.0 * scale;
            let len = 60.0 * scale + (t * 7.0 + k as f32).sin().abs() * 60.0 * scale;
            let start = train_x - cars as f32 * (car_l + gap) - len - 10.0;
            let _ = write!(d, "M{} {}h{}", n(start), n(yy), n(len));
        }
        d
    };
    let gap_glow = format!("M{} {}H{}", n(train_x - cars as f32 * (car_l + gap)), n(ty + 3.0 * scale), n(train_x));
    svgr!(<g>
        <path d={piers} fill={dk(&beam, 0.1)} stroke={INK} stroke-width={1.0 * scale} />
        <rect x={x0} y={y} width={x1 - x0} height={22.0 * scale} fill={beam.clone()} stroke={INK} stroke-width={1.2 * scale} />
        <rect x={x0} y={y + 14.0 * scale} width={x1 - x0} height={8.0 * scale} fill={dk(&beam, 0.15)} />
        <path d={gap_glow.clone()} stroke="#9fe3ff" stroke-width={7.0 * scale} opacity="0.3" />
        <path d={gap_glow} stroke="#e8fbff" stroke-width={2.0 * scale} opacity="0.9" />
        <path d={bodies.clone()} fill={far("#f1efe6", &l, 0.05)} stroke={INK} stroke-width={1.2 * scale} />
        <path d={bodies} fill="url(#hatch-1)" opacity="0.1" />
        <path d={stripe} fill="#2f6b4a" />
        <path d={windows} fill={if l.night { l.window } else { "#3d5a6e" }} stroke={INK} stroke-width={0.6 * scale} />
        <path d={speed_lines} stroke={INK} stroke-width={0.8 * scale} opacity="0.3" />
    </g>)
}

// --------------------------------------------------------------------------- gallery

fn label(text: &'static str) -> Svgr<'static> {
    svgr!(<g>
        <rect x="18" y="18" width="560" height="40" fill="#efe2c6" opacity="0.88" stroke={INK} stroke-width="1" />
        <text x="32" y="46" font-family={SERIF} font-style="italic" font-size="24" fill={INK}>{text}</text>
    </g>)
}

/// A review of the pieces: a different landscape every four seconds.
pub fn gallery(t: f32) -> Svgr<'static> {
    let panel = ((t / 4.0) as usize) % 9;
    match panel {
        0 => {
            let s = Sky::Night;
            svgr!(<g>
                {sky(s, t)}
                {moon(1260.0, 140.0, 34.0, 1.0)}
                {clouds(s, t, 3, 60.0, 260.0, 6, 1.0)}
                {city(Era::Drowned, s, t, 11, 410.0, 1.0, true)}
                {river(s, t, 455.0, 560.0, 5)}
                {glint(1260.0, 455.0, 560.0, s, t, 60.0)}
                {lights_on_water(&[420.0, 760.0, 980.0], 455.0, s, t)}
                {marsh(s, t, 9, 540.0, 792.0)}
                {label("Canvey Marsh by night: the drowned city, turbines")}
            </g>)
        }
        1 => {
            let s = Sky::Smog;
            svgr!(<g>
                {sky(s, t)}
                {sun(330.0, 170.0, 30.0, s, t)}
                {clouds(s, t, 4, 40.0, 220.0, 5, 1.2)}
                {city(Era::Drowned, s, t, 12, 560.0, 0.7, false)}
                {marsh(s, t, 10, 562.0, 792.0)}
                {heap(840.0, 700.0, 1150.0, 540.0, t, s, 3, 0.0)}
                {reeds(-20.0, 1640.0, 806.0, 120.0, t, 31, s, 0.3, 0.0)}
                {flock(200.0, 80.0, 1200.0, 160.0, 7, 26.0, t, 2, Bird::Gull, s)}
                {label("The Heap at Erith, in smog")}
            </g>)
        }
        2 => {
            let s = Sky::Dusk;
            svgr!(<g>
                {sky(s, t)}
                {sun(1240.0, 400.0, 40.0, s, t)}
                {clouds(s, t, 5, 50.0, 330.0, 7, 1.0)}
                {city(Era::Old, s, t, 13, 430.0, 1.1, true)}
                {river(s, t, 470.0, 792.0, 6)}
                {glint(1240.0, 470.0, 792.0, s, t, 90.0)}
                {barge(520.0, 640.0, 1.6, t, s, "#2a2724")}
                {sailboat(1100.0, 560.0, 1.0, t, s)}
                {tug(260.0, 540.0, 0.9, t, s)}
                {flock(300.0, 120.0, 900.0, 120.0, 6, 28.0, t, 3, Bird::Gull, s)}
                {label("The Thames at dusk: Old London, barge, sail, tug")}
            </g>)
        }
        3 => {
            let s = Sky::Day;
            svgr!(<g>
                {sky(s, t)}
                {sun(260.0, 110.0, 32.0, s, t)}
                {clouds(s, t, 6, 40.0, 260.0, 6, 1.1)}
                {city(Era::Mended, s, t, 14, 400.0, 1.1, true)}
                {river(s, t, 445.0, 792.0, 7)}
                {maglev(-20.0, 1640.0, 470.0, 560.0, 0.8, t, s, 300.0 + (t % 4.0) * 260.0)}
                {sailboat(980.0, 690.0, 1.3, t, s)}
                {tree(Tree::Oak, 120.0, 792.0, 330.0, 1.0, t, s, 4)}
                {tree(Tree::Birch, 1500.0, 792.0, 300.0, 1.0, t, s, 5)}
                {label("The mended city: green roofs, solar roofs, the maglev")}
            </g>)
        }
        4 => {
            let s = Sky::Gold;
            svgr!(<g>
                {sky(s, t)}
                {sun(1180.0, 210.0, 46.0, s, t)}
                {clouds(s, t, 7, 40.0, 160.0, 3, 0.9)}
                {desert(s, t, 3, 430.0)}
                {label("The desert")}
            </g>)
        }
        5 => {
            let s = Sky::Day;
            svgr!(<g>
                {sky(s, t)}
                {clouds(s, t, 8, 40.0, 240.0, 6, 1.0)}
                {fields(s, t, 2, 380.0)}
                {pylons(330.0, 770.0, 1250.0, 468.0, 560.0, 6, s, t, Some("#9fe3ff"))}
                {flock(100.0, 140.0, 900.0, 120.0, 9, 12.0, t, 9, Bird::Sparrow, s)}
                {label("Country, pylons, a pulse along the wires")}
            </g>)
        }
        6 => {
            let s = Sky::Storm;
            let heal = ((t % 4.0) / 4.0).clamp(0.0, 1.0);
            svgr!(<g>
                {sky(s, t)}
                {overcast(s, t, 9, 150.0)}
                {clouds(s, t, 9, 120.0, 230.0, 3, 1.1)}
                {rain(s, t, 3, (-20.0, 0.0, 1660.0, 660.0), 0.25)}
                {sea_wall(-20.0, 1640.0, 290.0, 640.0, t, s, heal, 4)}
                {waves(-20.0, 1640.0, 640.0, 260.0, t, s, 5)}
                {label("The living sea wall, healing")}
            </g>)
        }
        7 => {
            let s = Sky::Gold;
            svgr!(<g>
                {sky(s, t)}
                {sun(1320.0, 260.0, 40.0, s, t)}
                {clouds(s, t, 10, 40.0, 220.0, 5, 1.0)}
                {city(Era::Mended, s, t, 15, 560.0, 0.7, false)}
                {river(s, t, 600.0, 792.0, 8)}
                {heap(760.0, 700.0, 1150.0, 520.0, t, s, 3, 0.4 + 0.6 * ((t % 4.0) / 4.0))}
                {flock(200.0, 80.0, 1200.0, 140.0, 8, 14.0, t, 4, Bird::Sparrow, s)}
                {label("The Heap, overgrown")}
            </g>)
        }
        _ => {
            let s = Sky::Night;
            svgr!(<g>
                {sky(s, t)}
                {clouds(s, t, 11, 60.0, 240.0, 5, 1.0)}
                {moon(300.0, 150.0, 22.0, 0.8)}
                {city(Era::Old, s, t, 16, 470.0, 0.45, false)}
                {marsh(s, t, 12, 488.0, 792.0)}
                {data_halls(140.0, 1500.0, 590.0, 1.35, t, s, 3)}
                {reeds(-20.0, 1640.0, 800.0, 110.0, t, 33, s, 0.3, 0.0)}
                {label("Data halls dreaming at night, the old city far off")}
            </g>)
        }
    }
}
