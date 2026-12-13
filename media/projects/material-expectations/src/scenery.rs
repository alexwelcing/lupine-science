//! Landscape pieces drawn in the engraver's manner: skies, weather, water, reeds, smoke,
//! skylines, wind turbines and the Heap.
#![allow(dead_code)]

use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

/// A sky filled with a gradient from `book::defs` and ruled with horizontal hatching.
pub fn sky(gradient: &str, hatch: f32) -> Svgr<'static> {
    svgr!(<g>
        <rect x="-200" y="-200" width={PLATE_W + 400.0} height={PLATE_H + 400.0} fill={format!("url(#{gradient})")} />
        <rect x="-200" y="-200" width={PLATE_W + 400.0} height={PLATE_H + 400.0} fill="url(#hatch-h)" opacity={hatch} />
    </g>)
}

/// Twinkling stars in the rectangle `area` (x, y, w, h).
pub fn stars(seed: u64, count: usize, t: f32, area: (f32, f32, f32, f32), color: &str) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut d = String::new();
    let mut bright = String::new();
    for i in 0..count {
        let x = area.0 + rng.f() * area.2;
        let y = area.1 + rng.f() * area.3;
        let r = 0.6 + rng.f() * 1.3;
        let tw = noise(t * (0.6 + rng.f()), i as u32 + 7);
        let r = r * (0.75 + 0.35 * tw);
        let target = if rng.f() > 0.85 { &mut bright } else { &mut d };
        let _ = write!(target, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
    }
    svgr!(<g fill={color.to_owned()}>
        <path d={d} opacity="0.75" />
        <path d={bright} />
    </g>)
}

pub fn moon(x: f32, y: f32, r: f32, glow: f32) -> Svgr<'static> {
    svgr!(<g>
        <circle cx={x} cy={y} r={r * 4.0} fill="url(#glow-white)" opacity={0.35 * glow} />
        <circle cx={x} cy={y} r={r} fill="#f3ead2" />
        <circle cx={x - r * 0.3} cy={y - r * 0.2} r={r * 0.18} fill="#d9ccae" />
        <circle cx={x + r * 0.25} cy={y + r * 0.3} r={r * 0.12} fill="#d9ccae" />
        <circle cx={x + r * 0.35} cy={y - r * 0.35} r={r * 0.08} fill="#d9ccae" />
    </g>)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fall {
    Snow,
    Sleet,
    Rain,
}

/// Falling weather over the whole plate, looping forever.
pub fn precipitation(seed: u64, count: usize, t: f32, kind: Fall, color: &str, opacity: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut d = String::with_capacity(count * 24);
    let (speed, drift, len) = match kind {
        Fall::Snow => (55.0, 22.0, 0.0),
        Fall::Sleet => (420.0, -120.0, 14.0),
        Fall::Rain => (900.0, -160.0, 26.0),
    };
    let span_h = PLATE_H + 80.0;
    let span_w = PLATE_W + 160.0;
    for _ in 0..count {
        let x0 = rng.f() * span_w - 80.0;
        let y0 = rng.f() * span_h;
        let depth = 0.45 + rng.f() * 0.55;
        let y = (y0 + t * speed * depth).rem_euclid(span_h) - 40.0;
        let wob = if kind == Fall::Snow { (t * 1.3 + x0).sin() * 10.0 * depth } else { 0.0 };
        let x = (x0 + t * drift * depth + wob).rem_euclid(span_w) - 80.0;
        match kind {
            Fall::Snow => {
                let r = 1.2 + depth * 2.4;
                let _ = write!(d, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
            }
            _ => {
                let l = len * depth;
                let _ = write!(d, "M{} {} l{} {} ", n(x), n(y), n(drift / speed * l), n(l));
            }
        }
    }
    match kind {
        Fall::Snow => svgr!(<path d={d} fill={color.to_owned()} opacity={opacity} />),
        _ => svgr!(<path d={d} stroke={color.to_owned()} stroke-width="1.3" stroke-linecap="round" fill="none" opacity={opacity} />),
    }
}

/// A plume of smoke rising from (x, y).
pub fn smoke(x: f32, y: f32, t: f32, seed: u32, scale: f32, color: &str, opacity: f32) -> Svgr<'static> {
    let mut puffs = Vec::new();
    for i in 0..9 {
        let life = 9.0;
        let age = (t + i as f32 * life / 9.0 + seed as f32 * 0.37).rem_euclid(life) / life;
        let px = x + noise(age * 3.0 + i as f32, seed) * 30.0 * scale + age * 90.0 * scale;
        let py = y - age * 260.0 * scale;
        let r = (10.0 + age * 55.0) * scale;
        let a = (1.0 - age) * smooth(age * 6.0) * opacity;
        puffs.push(svgr!(<circle cx={px} cy={py} r={r} fill={color.to_owned()} opacity={a} />));
    }
    Svgr::from(puffs)
}

/// Water from `y` down to the plate bottom: a gradient, drifting ripple lines and the
/// reflections of `lights` (x, colour).
pub fn water(y: f32, t: f32, gradient: &str, ripple: &str, lights: &[(f32, &str)]) -> Svgr<'static> {
    let mut d = String::new();
    let mut rng = Rng::new(31);
    let rows = ((PLATE_H - y) / 9.0) as usize + 1;
    for row in 0..rows {
        let yy = y + 6.0 + row as f32 * 9.0 * (1.0 + row as f32 * 0.03);
        if yy > PLATE_H + 10.0 {
            break;
        }
        let mut x = -40.0 + rng.f() * 60.0 + (t * (8.0 + row as f32 * 2.0)).rem_euclid(60.0);
        while x < PLATE_W + 40.0 {
            let len = 18.0 + rng.f() * 60.0 + row as f32 * 3.0;
            let _ = write!(d, "M{} {} h{} ", n(x), n(yy), n(len));
            x += len + 14.0 + rng.f() * 40.0;
        }
    }
    let mut glints = Vec::new();
    for (lx, color) in lights {
        let mut g = String::new();
        let mut r2 = Rng::new(*lx as u64 + 3);
        for k in 0..14 {
            let yy = y + 8.0 + k as f32 * 12.0;
            let w = 4.0 + r2.f() * 18.0 + (t * 2.0 + k as f32).sin() * 4.0;
            let _ = write!(g, "M{} {} h{} ", n(lx - w / 2.0 + noise(t + k as f32, 5) * 4.0), n(yy), n(w));
        }
        glints.push(svgr!(<path d={g} stroke={(*color).to_owned()} stroke-width="2.4" opacity="0.7" />));
    }
    svgr!(<g>
        <rect x="-200" y={y} width={PLATE_W + 400.0} height={PLATE_H - y + 300.0} fill={format!("url(#{gradient})")} />
        <path d={d} stroke={ripple.to_owned()} stroke-width="1.1" opacity="0.55" fill="none" />
        {glints}
    </g>)
}

/// Reeds and marsh grass along `y`, swaying.
pub fn reeds(seed: u64, x0: f32, x1: f32, y: f32, t: f32, count: usize, height: f32, color: &str) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut d = String::with_capacity(count * 40);
    let mut heads = String::new();
    for _ in 0..count {
        let x = x0 + rng.f() * (x1 - x0);
        let h = height * (0.45 + rng.f() * 0.7);
        let lean = (rng.f() - 0.5) * 12.0 + (t * 0.9 + x * 0.01).sin() * 5.0 * (h / height);
        let _ = write!(d, "M{} {} q{} {} {} {} ", n(x), n(y), n(lean * 0.3), n(-h * 0.5), n(lean), n(-h));
        if rng.f() > 0.72 {
            let _ = write!(heads, "M{} {} l1.6 7 l-3.2 0 z ", n(x + lean), n(y - h - 6.0));
        }
    }
    svgr!(<g>
        <path d={d} stroke={color.to_owned()} stroke-width="1.3" fill="none" />
        <path d={heads} fill={color.to_owned()} />
    </g>)
}

/// A wind turbine with three turning blades; its hub at (x, y).
pub fn turbine(x: f32, y: f32, scale: f32, t: f32, speed: f32, color: &str) -> Svgr<'static> {
    let angle = t * speed * 57.3;
    let blade = "M0 0 C3 -20 2 -60 0 -88 C-2 -60 -3 -20 0 0 Z";
    svgr!(<g transform={place(x, y, scale)} fill={color.to_owned()}>
        <path d="M-2.4 0 L-5 190 L5 190 L2.4 0 Z" />
        <g transform={format!("rotate({:.1})", angle)}>
            <path d={blade} />
            <path d={blade} transform="rotate(120)" />
            <path d={blade} transform="rotate(240)" />
        </g>
        <circle r="4.5" />
    </g>)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Era {
    /// Old London: chimneys, slates, a dome or two.
    Old,
    /// The drowned 2030s: towers, turbines, flood marks.
    Drowned,
    /// The mended city: green roofs, solar roofs, slender towers.
    Mended,
}

/// A deterministic skyline between `x0` and `x1` standing on `base`.
#[allow(clippy::too_many_arguments)]
pub fn skyline(
    seed: u64,
    x0: f32,
    x1: f32,
    base: f32,
    height: f32,
    era: Era,
    fill: &str,
    window: &str,
    lit: f32,
    t: f32,
) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut body = String::new();
    let mut lights = String::new();
    let mut x = x0;
    while x < x1 {
        let w = 26.0 + rng.f() * 70.0;
        let tall = match era {
            Era::Old => height * (0.25 + rng.f() * 0.5),
            Era::Drowned => height * (0.2 + rng.f().powf(1.8) * 1.0),
            Era::Mended => height * (0.25 + rng.f().powf(1.5) * 0.9),
        };
        let top = base - tall;
        let roof = rng.f();
        // building body
        if era == Era::Old && roof < 0.3 {
            let _ = write!(body, "M{} {} V{} L{} {} L{} {} V{} Z ", n(x), n(base), n(top + 14.0), n(x + w / 2.0), n(top - 4.0), n(x + w), n(top + 14.0), n(base));
        } else if roof < 0.12 && w > 50.0 {
            // dome
            let _ = write!(body, "M{} {} V{} A{} {} 0 0 1 {} {} V{} Z ", n(x), n(base), n(top + w * 0.4), n(w / 2.0), n(w * 0.45), n(x + w), n(top + w * 0.4), n(base));
        } else {
            let _ = write!(body, "M{} {} V{} H{} V{} Z ", n(x), n(base), n(top), n(x + w), n(base));
        }
        // chimneys and masts
        if era == Era::Old && rng.f() > 0.35 {
            let cx = x + 6.0 + rng.f() * (w - 16.0);
            let _ = write!(body, "M{} {} v-{} h7 v{} Z ", n(cx), n(top + 2.0), n(10.0 + rng.f() * 12.0), n(10.0 + 12.0));
        }
        if era != Era::Old && tall > height * 0.75 {
            let _ = write!(body, "M{} {} v-{} h2 v{} Z ", n(x + w / 2.0), n(top), n(20.0 + rng.f() * 30.0), n(50.0));
        }
        // windows
        let cols = ((w - 8.0) / 9.0).max(1.0) as usize;
        let rows = ((tall - 12.0) / 13.0).max(0.0) as usize;
        for r in 0..rows {
            for c in 0..cols {
                let seed_w = rng.f();
                if seed_w < lit * (0.55 + 0.45 * noise(t * 0.2 + (r * 7 + c) as f32, seed as u32)) * 0.6 {
                    let wx = x + 5.0 + c as f32 * 9.0;
                    let wy = top + 8.0 + r as f32 * 13.0;
                    let _ = write!(lights, "M{} {} h4 v6 h-4 Z ", n(wx), n(wy));
                }
            }
        }
        x += w + rng.f() * 6.0 - 2.0;
    }
    svgr!(<g>
        <path d={body} fill={fill.to_owned()} />
        <path d={lights} fill={window.to_owned()} />
    </g>)
}

/// The Heap at Erith: a black, glittering alp of dead batteries.
/// `peak` is the summit, `width` the base width, `glints` 0..1 how much it sparkles.
pub fn heap(peak: (f32, f32), width: f32, base: f32, t: f32, glints: f32, green: f32) -> Svgr<'static> {
    let (px, py) = peak;
    let left = px - width * 0.55;
    let right = px + width * 0.45;
    let outline = curve(&[
        (left - 60.0, base + 4.0),
        (left + width * 0.12, base - (base - py) * 0.28),
        (px - width * 0.18, py + (base - py) * 0.22),
        (px - 18.0, py + 6.0),
        (px + 10.0, py),
        (px + width * 0.16, py + (base - py) * 0.3),
        (right - width * 0.08, base - (base - py) * 0.2),
        (right + 60.0, base + 4.0),
    ]);
    let shape = format!("{outline} L{} {} L{} {} Z", n(right + 60.0), n(PLATE_H + 50.0), n(left - 60.0), n(PLATE_H + 50.0));
    // cells strewn over the slope
    let mut rng = Rng::new(77);
    let mut cells = String::new();
    let mut caps = String::new();
    let mut sparkle = String::new();
    for i in 0..340 {
        let u = rng.f();
        let v = rng.f().powf(0.7);
        let x = left - 30.0 + u * (right - left + 60.0);
        let ridge = if x < px {
            base - (base - py) * smooth((x - left + 60.0) / (px - left + 60.0)).powf(1.1)
        } else {
            base - (base - py) * smooth((right + 60.0 - x) / (right + 60.0 - px)).powf(1.1)
        };
        let y = ridge + 8.0 + v * (base - ridge + 20.0);
        let a = rng.range(-70.0, 70.0);
        let len = rng.range(9.0, 22.0);
        let w = len * rng.range(0.32, 0.48);
        let (s, c) = (a.to_radians().sin(), a.to_radians().cos());
        let corner = |dx: f32, dy: f32| (x + dx * c - dy * s, y + dx * s + dy * c);
        let p = [corner(-len / 2.0, -w / 2.0), corner(len / 2.0, -w / 2.0), corner(len / 2.0, w / 2.0), corner(-len / 2.0, w / 2.0)];
        let _ = write!(cells, "M{} {} L{} {} L{} {} L{} {} Z ", n(p[0].0), n(p[0].1), n(p[1].0), n(p[1].1), n(p[2].0), n(p[2].1), n(p[3].0), n(p[3].1));
        let cap = corner(len / 2.0, 0.0);
        let _ = write!(caps, "M{} {} m-1.8 0 a1.8 1.8 0 1 0 3.6 0 a1.8 1.8 0 1 0 -3.6 0 ", n(cap.0), n(cap.1));
        let tw = ((t * (1.3 + (i % 5) as f32 * 0.4) + i as f32 * 1.7).sin() * 0.5 + 0.5).powf(14.0);
        if tw * glints > 0.25 {
            let r = 2.0 + tw * 5.0;
            let _ = write!(sparkle, "M{} {} l{r:.1} {r:.1} l-{r:.1} {r:.1} l-{r:.1} -{r:.1} Z M{} {} h{:.1} M{} {} v{:.1} ", n(cap.0), n(cap.1 - r), n(cap.0 - r * 2.0), n(cap.1), r * 4.0, n(cap.0), n(cap.1 - r * 2.0), r * 4.0);
        }
    }
    let green_glow = if green > 0.01 {
        svgr!(<path d={shape.clone()} fill={LEAF} opacity={green * 0.85} />)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <path d={shape.clone()} fill="#1c1813" />
        <path d={shape.clone()} fill="url(#hatch-3)" opacity="0.6" />
        {green_glow}
        <path d={cells} fill="#3a342b" stroke="#0d0b08" stroke-width="0.8" opacity={1.0 - green * 0.8} />
        <path d={caps} fill="#8c8576" opacity={(1.0 - green) * 0.8} />
        <path d={sparkle} fill="#fffbe8" stroke="#fffbe8" stroke-width="0.8" opacity={glints} />
        <path d={outline} fill="none" stroke={INK} stroke-width="2.2" />
    </g>)
}

/// Clouds as soft blobs with a hatched underside.
pub fn cloud(x: f32, y: f32, scale: f32, fill: &str, opacity: f32) -> Svgr<'static> {
    let d = blob(&[
        (-120.0, 10.0),
        (-95.0, -18.0),
        (-50.0, -30.0),
        (-10.0, -46.0),
        (40.0, -34.0),
        (85.0, -28.0),
        (125.0, 4.0),
        (60.0, 18.0),
        (-40.0, 20.0),
    ]);
    svgr!(<g transform={place(x, y, scale)} opacity={opacity}>
        <path d={d.clone()} fill={fill.to_owned()} />
        <path d={d} fill="url(#hatch-1)" opacity="0.35" />
    </g>)
}
