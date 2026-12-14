//! Section two: the Heap.
//! The world's hunger for metal; the Heap at Erith, a black and glittering alp over the
//! marshes; the cell-larks on its slope under the overseer's stick; soup at its foot; and
//! Selenium Brack singing to the dead cells on the summit as the moon comes up.
use super::cut;
use crate::cast::face::Hat;
use crate::cast::people::{self, Character, Place, COOK, OVERSEER, SELENIUM_GIRL, TALLY_BOY};
use crate::cast::rig::{self, Anchor, Arm, Hand, Leg, Pose};
use crate::cast::wear;
use crate::sets::land::{self, Bird, Era, Sky};
use crate::style::*;
use crate::{Art, book};
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 7] = [
        (0.0, hungry),
        (cue(a, 1, 2) - 0.3, heap_wide),
        (a.beat(2) - 0.2, slope),
        (a.beat(4) - 0.2, hands),
        (a.beat(4) + 3.9, soup),
        (a.beat(5) - 0.2, summit),
        (cue(a, 5, 1) - 0.3, song),
    ];
    svgr!(<g>
        {defs()}
        {cut(a.t, &shots, 1.1, a)}
    </g>)
}

/// Start of caption cue `c` of narration line `line`, in scene seconds.
fn cue(a: &Art, line: usize, c: usize) -> f32 {
    a.timing.lines.get(line).and_then(|l| l.cues.get(c)).map_or_else(|| a.beat(line), |c| c.start)
}

fn defs() -> Svgr<'static> {
    svgr!(<defs>
        // turns whatever it is laid over into flat night: figures in the dark
        <filter id="ch02-shade" x="-5%" y="-5%" width="110%" height="110%" color-interpolation-filters="sRGB">
            <feColorMatrix type="matrix" values="0 0 0 0 0.05 0 0 0 0 0.06 0 0 0 0 0.09 0 0 0 1 0" />
        </filter>
        <linearGradient id="ch02-smog" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#5f5a50" />
            <stop offset="0.55" stop-color="#9a8f78" />
            <stop offset="1" stop-color="#c7b48c" />
        </linearGradient>
        <linearGradient id="ch02-dusk" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#232a40" />
            <stop offset="0.45" stop-color="#5d4a5c" />
            <stop offset="0.8" stop-color="#b87a62" />
            <stop offset="1" stop-color="#e3a670" />
        </linearGradient>
        <linearGradient id="ch02-moonset" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#0c1119" />
            <stop offset="0.6" stop-color="#1c2534" />
            <stop offset="0.85" stop-color="#3a3a48" />
            <stop offset="1" stop-color="#6a5250" />
        </linearGradient>
        <linearGradient id="ch02-river" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#4a4350" />
            <stop offset="1" stop-color="#16151b" />
        </linearGradient>
    </defs>)
}

/// A figure drawn, then laid over with flat dark at `amount`: people at dusk and by night.
fn shaded(who: &Character, at: Place, pose: &Pose, t: f32, amount: f32) -> Svgr<'static> {
    let body = who.draw(at, pose, t);
    if amount < 0.01 {
        return body;
    }
    let shade = who.draw(at, pose, t);
    svgr!(<g>
        {body}
        <g filter="url(#ch02-shade)" opacity={amount}>{shade}</g>
    </g>)
}

// ---------------------------------------------------------------------------- pieces

/// Where a character's mouth is on the plate, for breath, coughs and songs.
fn mouth_at(who: &Character, at: Place, pose: &Pose) -> (f32, f32) {
    let j = rig::solve(&who.build, pose);
    let k = who.build.head / 31.0;
    let (s, c) = (pose.lean * 0.55 + pose.head).to_radians().sin_cos();
    let (mx, my) = (13.5 * k, -11.0 * k);
    at.to_plate((j.neck.0 + mx * c - my * s, j.neck.1 + mx * s + my * c + j.lift))
}

/// A hand drawn again over whatever it holds, at `size` times its usual size.
fn hand_over(who: &Character, at: Place, pose: &Pose, near: bool, size: f32) -> Svgr<'static> {
    let j = rig::solve(&who.build, pose);
    let w = if near { j.near_wrist } else { j.far_wrist };
    let arm = if near { pose.near_arm } else { pose.far_arm };
    let p = at.to_plate((w.0, w.1 + j.lift));
    let sx = if at.flip { -at.scale } else { at.scale };
    svgr!(<g transform={format!("translate({} {}) scale({} {}) rotate({})", n(p.0), n(p.1), sx, at.scale, n(-(arm.shoulder + arm.elbow + arm.wrist)))}>
        {wear::hand(arm.hand, who.face.skin, who.build.hand * size, who.outfit.mittens)}
    </g>)
}

/// The Heap close to: dead cells packed under `top(x)` from `x0` to `x1`, down to
/// `bottom`, growing from `s0` at the top line to `s1` at the bottom as they come nearer;
/// `night` sinks them into the dark, `sparkle` lights their caps.
#[allow(clippy::too_many_arguments)]
fn heap_close(seed: u64, top: &dyn Fn(f32) -> f32, x0: f32, x1: f32, bottom: f32, s0: f32, s1: f32, t: f32, night: f32, sparkle: f32) -> Svgr<'static> {
    const TONES: [&str; 8] = ["#2b2723", "#413c36", "#5d564c", "#5c3b26", "#2f3e53", "#35462f", "#7c2f22", "#a4852f"];
    const WEIGHT: [f32; 8] = [0.34, 0.25, 0.14, 0.09, 0.07, 0.05, 0.035, 0.025];
    let mut rng = Rng::new(seed);
    let mut outline = String::new();
    for i in 0..=60 {
        let x = lerp(x0, x1, i as f32 / 60.0);
        let _ = write!(outline, "{}{} {} ", if i == 0 { "M" } else { "L" }, n(x), n(top(x)));
    }
    let body = format!("{outline} L{} {} L{} {} Z", n(x1), n(bottom), n(x0), n(bottom));
    let ymin = (0..=20).map(|i| top(lerp(x0, x1, i as f32 / 20.0))).fold(f32::MAX, f32::min);
    // three depth bands, each a path per tone of round-capped strokes: cells on their sides
    let mut bands: Vec<[String; 8]> = (0..3).map(|_| Default::default()).collect();
    let mut caps = [String::new(), String::new(), String::new()];
    let mut points = Vec::new();
    let counts = [1500, 700, 320];
    for (b, count) in counts.iter().enumerate() {
        for _ in 0..*count {
            let x = rng.range(x0, x1);
            let ty = top(x);
            let lo = lerp(ty, bottom, b as f32 / 3.0);
            let hi = lerp(ty, bottom, (b + 1) as f32 / 3.0);
            let y = rng.range(lo, hi);
            let f = clamp01((y - ymin) / (bottom - ymin).max(1.0));
            let s = lerp(s0, s1, f);
            let len = s * rng.range(3.0, 6.0);
            let a = rng.range(-1.3_f32, 1.3);
            let (dx, dy) = (len * a.cos(), len * a.sin());
            let mut pick = rng.f();
            let mut k = 0;
            while k < 7 && pick > WEIGHT[k] {
                pick -= WEIGHT[k];
                k += 1;
            }
            let _ = write!(bands[b][k], "M{} {} l{} {} ", n(x - dx / 2.0), n(y - dy / 2.0), n(dx), n(dy));
            if rng.f() > 0.55 {
                let _ = write!(caps[b], "M{} {} l{} {} ", n(x + dx * 0.5), n(y + dy * 0.5), n(dx * 0.06), n(dy * 0.06));
            }
            if rng.f() > 0.93 {
                points.push((x + dx * 0.5, y + dy * 0.5));
            }
        }
    }
    let mut layers = Vec::new();
    for (b, tones) in bands.into_iter().enumerate() {
        let w = lerp(s0, s1, (b as f32 + 0.5) / 3.0) * 1.7;
        for (k, d) in tones.into_iter().enumerate() {
            layers.push(svgr!(<path d={d} stroke={TONES[k]} stroke-width={w} stroke-linecap="round" fill="none" />));
        }
        layers.push(svgr!(<path d={caps[b].clone()} stroke="#b9b6aa" stroke-width={w * 0.62} stroke-linecap="round" opacity="0.5" />));
    }
    let shade = if night > 0.01 {
        svgr!(<path d={body.clone()} fill="#070910" opacity={night} />)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <path d={body.clone()} fill="#1d1915" />
        {layers}
        <path d={body} fill="url(#hatch-3)" opacity="0.25" />
        {shade}
        {glints(&points, t, sparkle, (s0 + s1) * 1.1, "#fffbe8")}
        <path d={outline} fill="none" stroke={INK} stroke-width="1.6" opacity="0.8" />
    </g>)
}


/// Four-pointed glints that come and go at `points`; `amount` 0..1 sets how many shine.
fn glints(points: &[(f32, f32)], t: f32, amount: f32, size: f32, color: &str) -> Svgr<'static> {
    let mut d = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        let k = i as f32;
        let tw = ((t * (0.9 + (i % 7) as f32 * 0.31) + k * 2.13).sin() * 0.5 + 0.5).powf(10.0);
        let v = tw * amount;
        if v < 0.12 {
            continue;
        }
        let r = size * (0.5 + v);
        let q = r * 0.22;
        let _ = write!(
            d,
            "M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z ",
            n(x - r), n(*y), n(x - q), n(y - q), n(*x), n(y - r), n(x + q), n(y - q), n(x + r), n(*y), n(x + q), n(y + q), n(*x), n(y + r), n(x - q), n(y + q)
        );
    }
    svgr!(<path d={d} fill={color.to_owned()} />)
}

/// Dead batteries, phones, boards, cable and broken glass heaped below the line `top(x)`,
/// `depth` deep, drawn at `scale`; `dark` 0..1 sinks it into the shade.
#[allow(clippy::too_many_arguments)]
fn junk(seed: u64, count: usize, x0: f32, x1: f32, top: &dyn Fn(f32) -> f32, depth: f32, scale: f32, t: f32, sparkle: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut cells = String::new();
    let mut wraps = [String::new(), String::new(), String::new(), String::new()];
    let mut caps = String::new();
    let mut sheen = String::new();
    let mut phones = String::new();
    let mut screens = String::new();
    let mut cracks = String::new();
    let mut boards = String::new();
    let mut traces = String::new();
    let mut chips = String::new();
    let mut cables = [String::new(), String::new(), String::new()];
    let mut shards = String::new();
    let mut pouches = String::new();
    let mut points = Vec::new();
    for _ in 0..count {
        let x = rng.range(x0, x1);
        let y = top(x) + 4.0 * scale + rng.f().powf(0.9) * depth;
        let a = rng.range(-85.0_f32, 85.0).to_radians();
        let (s, c) = a.sin_cos();
        let kind = rng.f();
        let at = |dx: f32, dy: f32| (x + dx * c - dy * s, y + dx * s + dy * c);
        let quad = |d: &mut String, l: f32, w: f32, ox: f32| {
            let p = [at(ox - l / 2.0, -w / 2.0), at(ox + l / 2.0, -w / 2.0), at(ox + l / 2.0, w / 2.0), at(ox - l / 2.0, w / 2.0)];
            let _ = write!(d, "M{} {} L{} {} L{} {} L{} {} Z ", n(p[0].0), n(p[0].1), n(p[1].0), n(p[1].1), n(p[2].0), n(p[2].1), n(p[3].0), n(p[3].1));
        };
        if kind < 0.5 {
            // a cylindrical cell with its wrapper, cap and a line of sheen
            let len = rng.range(16.0, 26.0) * scale;
            let w = len * rng.range(0.34, 0.42);
            quad(&mut cells, len, w, 0.0);
            let k = (rng.next_u64() % 4) as usize;
            if rng.f() > 0.25 {
                quad(&mut wraps[k], len * 0.7, w, -len * 0.08);
            }
            quad(&mut caps, len * 0.1, w * 0.5, len * 0.53);
            let a0 = at(-len * 0.4, -w * 0.22);
            let a1 = at(len * 0.4, -w * 0.22);
            let _ = write!(sheen, "M{} {} L{} {} ", n(a0.0), n(a0.1), n(a1.0), n(a1.1));
            points.push(at(len * 0.53, 0.0));
        } else if kind < 0.62 {
            // a phone, face up or down, its glass cracked
            let len = rng.range(20.0, 28.0) * scale;
            let w = len * 0.5;
            quad(&mut phones, len, w, 0.0);
            if rng.f() > 0.3 {
                quad(&mut screens, len * 0.84, w * 0.78, 0.0);
                let c0 = at(-len * 0.2, -w * 0.3);
                let c1 = at(len * 0.05, w * 0.05);
                let c2 = at(len * 0.3, -w * 0.1);
                let _ = write!(cracks, "M{} {} L{} {} L{} {} ", n(c0.0), n(c0.1), n(c1.0), n(c1.1), n(c2.0), n(c2.1));
                points.push(c1);
            }
        } else if kind < 0.72 {
            // a green circuit board with copper traces and black chips
            let len = rng.range(22.0, 40.0) * scale;
            let w = len * rng.range(0.45, 0.7);
            quad(&mut boards, len, w, 0.0);
            for k in 0..3 {
                let yy = -w * 0.3 + k as f32 * w * 0.28;
                let t0 = at(-len * 0.42, yy);
                let t1 = at(len * 0.1, yy);
                let t2 = at(len * 0.18, yy + w * 0.12);
                let _ = write!(traces, "M{} {} L{} {} L{} {} ", n(t0.0), n(t0.1), n(t1.0), n(t1.1), n(t2.0), n(t2.1));
            }
            let ch = at(len * 0.25, -w * 0.15);
            let _ = write!(chips, "M{} {} h{} v{} h-{} Z ", n(ch.0), n(ch.1), n(5.0 * scale), n(5.0 * scale), n(5.0 * scale));
        } else if kind < 0.8 {
            // a loop of cable
            let len = rng.range(30.0, 60.0) * scale;
            let p0 = at(-len / 2.0, 0.0);
            let p1 = at(0.0, -len * 0.4);
            let p2 = at(len / 2.0, len * 0.1);
            let k = (rng.next_u64() % 3) as usize;
            let _ = write!(cables[k], "M{} {} Q{} {} {} {} ", n(p0.0), n(p0.1), n(p1.0), n(p1.1), n(p2.0), n(p2.1));
        } else if kind < 0.88 {
            // a silver pouch cell, swollen
            let len = rng.range(18.0, 30.0) * scale;
            quad(&mut pouches, len, len * 0.62, 0.0);
            points.push(at(-len * 0.2, -len * 0.1));
        } else {
            // a shard of glass
            let r = rng.range(5.0, 12.0) * scale;
            let p0 = at(-r, r * 0.4);
            let p1 = at(r * 0.2, -r);
            let p2 = at(r, r * 0.6);
            let _ = write!(shards, "M{} {} L{} {} L{} {} Z ", n(p0.0), n(p0.1), n(p1.0), n(p1.1), n(p2.0), n(p2.1));
            points.push(p1);
        }
    }
    let sw = (0.7 * scale).max(0.6);
    svgr!(<g>
        <path d={boards} fill="#2f5137" stroke="#0d0b08" stroke-width={sw} />
        <path d={traces} stroke="#c49a4a" stroke-width={0.6 * scale} fill="none" opacity="0.8" />
        <path d={chips} fill="#141414" />
        <path d={phones} fill="#1b1b1d" stroke="#0d0b08" stroke-width={sw} />
        <path d={screens} fill="#26323c" />
        <path d={cracks} stroke="#b9cbd6" stroke-width={0.5 * scale} fill="none" opacity="0.7" />
        <path d={pouches} fill="#8d9196" stroke="#0d0b08" stroke-width={sw} />
        <path d={cells} fill="#2f2b25" stroke="#0d0b08" stroke-width={sw} />
        <path d={wraps[0].clone()} fill="#7a3b28" />
        <path d={wraps[1].clone()} fill="#35516b" />
        <path d={wraps[2].clone()} fill="#6b6440" />
        <path d={wraps[3].clone()} fill="#2a5a5a" />
        <path d={caps} fill="#aaa290" />
        <path d={sheen} stroke="#d8d2c4" stroke-width={0.6 * scale} opacity="0.35" fill="none" />
        <path d={cables[0].clone()} stroke="#8a2a22" stroke-width={1.6 * scale} fill="none" />
        <path d={cables[1].clone()} stroke="#141414" stroke-width={1.6 * scale} fill="none" />
        <path d={cables[2].clone()} stroke="#b08a2a" stroke-width={1.4 * scale} fill="none" />
        <path d={shards} fill="#b9d2dc" opacity="0.55" stroke="#e8f4f8" stroke-width={0.4 * scale} />
        {glints(&points, t, sparkle, 3.0 * scale, "#fffbe8")}
    </g>)
}

/// A wicker basket, its bottom centre at (x, y).
fn basket(x: f32, y: f32, s: f32, cells: f32) -> Svgr<'static> {
    let mut weave = String::new();
    for k in 0..7 {
        let xx = -20.0 + k as f32 * 6.6;
        let _ = write!(weave, "M{} 0 L{} -26 ", n(xx), n(xx * 1.12));
    }
    let full = clamp01(cells);
    svgr!(<g transform={format!("translate({} {}) scale({s})", n(x), n(y))}>
        <path d={format!("M-26 -24 Q0 {} 26 -24 Z", n(-24.0 - 14.0 * full))} fill="#2f2b25" stroke="#0d0b08" stroke-width="0.8" />
        <path d="M-12 -30 h7 M-2 -33 h7 M8 -29 h7" stroke="#7a3b28" stroke-width="3" opacity={full} />
        <path d="M-22 0 L-26 -26 L26 -26 L22 0 Z" fill="#8a6a3e" stroke={INK} stroke-width="1.2" />
        <path d={weave} stroke="#5a4426" stroke-width="1" />
        <path d="M-25 -8 H25 M-25.5 -17 H25.5" stroke="#5a4426" stroke-width="2" />
        <path d="M-26 -26 H26" stroke="#6a5030" stroke-width="3" />
        <path d="M-18 -26 C-16 -44 16 -44 18 -26" stroke="#6a5030" stroke-width="2.6" fill="none" />
    </g>)
}

/// A post with a painted board on it, nailed into the Heap.
fn sign(x: f32, y: f32, s: f32, lines: [&str; 3], lean: f32) -> Svgr<'static> {
    let [l0, l1, l2] = lines;
    svgr!(<g transform={format!("translate({} {}) rotate({}) scale({s})", n(x), n(y), n(lean))}>
        <path d="M-4 0 V-150 M4 0 V-150" stroke="#3a2e22" stroke-width="6" />
        <rect x="-96" y="-206" width="192" height="80" fill="#d9ccae" stroke={INK} stroke-width="2" />
        <rect x="-96" y="-206" width="192" height="80" fill="url(#hatch-1)" opacity="0.25" />
        <path d="M-96 -190 L-60 -206 M70 -126 L96 -150" stroke="#8a7a5e" stroke-width="1.2" />
        <text x="0" y="-183" text-anchor="middle" font-family={SERIF_SC} font-size="15" letter-spacing="1" fill="#2a2018">{l0.to_owned()}</text>
        <text x="0" y="-160" text-anchor="middle" font-family={SERIF} font-size="18" fill={RED_INK}>{l1.to_owned()}</text>
        <text x="0" y="-139" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="13" fill="#3a3026">{l2.to_owned()}</text>
        <circle cx="-86" cy="-198" r="2" fill="#5a4a38" />
        <circle cx="86" cy="-198" r="2" fill="#5a4a38" />
    </g>)
}

/// A battery cell lying in the hand or on the ground, `len` long, turned `angle` degrees.
fn cell(x: f32, y: f32, len: f32, angle: f32, wrap: &str, glow: f32) -> Svgr<'static> {
    let w = len * 0.4;
    let halo = if glow > 0.01 {
        svgr!(<circle cx="0" cy="0" r={len * 2.6} fill="url(#glow-green)" opacity={0.75 * glow} />)
    } else {
        Svgr::default()
    };
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        {halo}
        <rect x={-len / 2.0} y={-w / 2.0} width={len} height={w} rx={w * 0.2} fill="#2f2b25" stroke={INK} stroke-width={len * 0.03} />
        <rect x={-len * 0.42} y={-w / 2.0} width={len * 0.7} height={w} fill={wrap.to_owned()} />
        <rect x={len * 0.48} y={-w * 0.2} width={len * 0.06} height={w * 0.4} fill="#aaa290" stroke={INK} stroke-width={len * 0.02} />
        <path d={format!("M{} {} H{}", n(-len * 0.4), n(-w * 0.22), n(len * 0.4))} stroke="#e8e2d4" stroke-width={len * 0.03} opacity="0.4" />
        <rect x={-len / 2.0} y={-w / 2.0} width={len} height={w} rx={w * 0.2} fill={mix("#2f2b25", "#d7ffc9", glow)} opacity={0.6 * glow} />
    </g>)
}


// ---------------------------------------------------------------------------- shots

/// "The world, in those years, was hungry for metal": the city at dusk, its carriages and
/// clocks and countless lit panes, and the three metals it wanted most.
fn hungry(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Dusk;
    let (c0, c1, c2) = (cue(a, 1, 0), cue(a, 1, 1), cue(a, 1, 2));
    let pan = ease_in_out(progress(t, 0.0, c2 + 0.6));
    let cam = camera(1.0 + 0.07 * pan, 700.0 + 260.0 * pan, 420.0);
    let lit = 0.3 + 0.62 * ease_in_out(progress(t, c1 - 0.6, 4.4));
    // the near towers: x, width, top, window size, seed
    let towers: [(f32, f32, f32, f32, u64); 7] = [
        (-30.0, 140.0, 330.0, 9.0, 1),
        (150.0, 100.0, 420.0, 8.0, 2),
        (262.0, 170.0, 150.0, 9.0, 3),
        (480.0, 110.0, 400.0, 8.0, 4),
        (850.0, 120.0, 430.0, 8.0, 6),
        (1060.0, 200.0, 120.0, 10.0, 7),
        (1480.0, 170.0, 300.0, 9.0, 9),
    ];
    let base = 630.0;
    let mut bodies = String::new();
    let mut lit_panes = String::new();
    let mut warm_panes = String::new();
    let mut dark_panes = String::new();
    let mut ledges = String::new();
    let mut mullions = String::new();
    for (x, w, top, size, seed) in towers.iter() {
        let mut rng = Rng::new(*seed * 31);
        let _ = write!(bodies, "M{} {} h{} V{} H{} Z ", n(*x), n(*top), n(*w), n(base), n(*x));
        let gap = size * 0.55;
        let cols = ((w - 16.0) / (size + gap)) as i32;
        let rows = ((base - top - 20.0) / (size * 1.5 + gap)) as i32;
        let x0 = x + (w - cols as f32 * (size + gap) + gap) / 2.0;
        for c in 0..=cols {
            let xx = x0 + c as f32 * (size + gap) - gap * 0.5;
            let _ = write!(mullions, "M{} {} V{} ", n(xx), n(top + 8.0), n(base));
        }
        for r in 0..rows {
            let yy = top + 14.0 + r as f32 * (size * 1.5 + gap);
            if r % 6 == 5 {
                let _ = write!(ledges, "M{} {} h{} ", n(*x), n(yy - gap * 0.5), n(*w));
            }
            for c in 0..cols {
                let xx = x0 + c as f32 * (size + gap);
                let on = rng.f();
                let target = if on < lit * 0.75 {
                    &mut lit_panes
                } else if on < lit {
                    &mut warm_panes
                } else {
                    &mut dark_panes
                };
                let _ = write!(target, "M{} {} h{} v{} h-{} Z ", n(xx), n(yy), n(*size), n(size * 1.5), n(*size));
            }
        }
    }
    let clock_hand = t * 6.0;
    let screen = 0.8 + 0.2 * noise(t * 3.0, 4);
    let ad = ((t / 2.6) as i32).rem_euclid(3);
    let ad_text = match ad {
        0 => "CHARGE · CONNECT",
        1 => "LITHIUM  +4.2%",
        _ => "NEW GLASS · NEW YOU",
    };
    // carriages on the embankment
    let mut cars = String::new();
    let mut glass = String::new();
    let mut heads = String::new();
    let mut tails = String::new();
    for i in 0..12 {
        let dirn = if i % 2 == 0 { 1.0 } else { -1.0 };
        let lane = if dirn > 0.0 { 654.0 } else { 670.0 };
        let speed = 70.0 + (i % 5) as f32 * 9.0;
        let long = if i == 5 { 2.2 } else { 1.0 };
        let len = 46.0 * long;
        let x = (i as f32 * 167.0 + dirn * t * speed).rem_euclid(1960.0) - 170.0;
        let _ = write!(cars, "M{} {} h{} v-9 q0 -6 -6 -7 l-8 -6 h-{} q-6 0 -8 6 l-2 7 Z ", n(x), n(lane), n(len), n(len - 22.0), );
        let _ = write!(glass, "M{} {} h{} l4 5 h-{} Z ", n(x + 8.0), n(lane - 20.0), n(len - 24.0), n(len - 18.0));
        if dirn > 0.0 {
            let _ = write!(heads, "M{} {} h10 ", n(x + len), n(lane - 5.0));
            let _ = write!(tails, "M{} {} h-4 ", n(x), n(lane - 5.0));
        } else {
            let _ = write!(heads, "M{} {} h-10 ", n(x), n(lane - 5.0));
            let _ = write!(tails, "M{} {} h4 ", n(x + len), n(lane - 5.0));
        }
    }
    // the train on the viaduct
    let train_x = (t * 120.0).rem_euclid(2600.0) - 900.0;
    let mut train = String::new();
    let mut train_win = String::new();
    for k in 0..6 {
        let x = train_x + k as f32 * 92.0;
        let _ = write!(train, "M{} 452 h86 v-26 q0 -6 -6 -6 h-74 q-6 0 -6 6 Z ", n(x));
        for w in 0..6 {
            let _ = write!(train_win, "M{} 429 h9 v8 h-9 Z ", n(x + 8.0 + w as f32 * 13.0));
        }
    }
    let mut arches = String::new();
    for k in 0..14 {
        let x = -40.0 + k as f32 * 130.0;
        let _ = write!(arches, "M{} 600 V478 Q{} 456 {} 478 V600 Z ", n(x + 14.0), n(x + 65.0), n(x + 116.0));
    }
    let tiles = [(27_u32, "Co", "Cobalt", 0.6), (3, "Li", "Lithium", 1.3), (29, "Cu", "Copper", 2.1)];
    let mut tile_svg = Vec::new();
    for (i, (num, sym, name, delay)) in tiles.iter().enumerate() {
        let show = ease_out(progress(t, c0 + delay, 0.6)) * (1.0 - ramp(t, c1 + 1.4, 0.8));
        if show > 0.01 {
            let x = 470.0 + i as f32 * 250.0;
            let y = 70.0 + (1.0 - show) * 24.0 + 4.0 * (t * 1.3 + i as f32).sin();
            tile_svg.push(svgr!(<g opacity={show}>
                <rect x={x + 8.0} y={y + 10.0} width="150" height="150" fill="#000000" opacity="0.25" />
                {book::element_tile(x, y, 150.0, *num, sym, name, INK, 0.0)}
            </g>));
        }
    }
    let hand = |len: f32, ang: f32| format!("M0 0 L{} {}", n(len * ang.to_radians().sin()), n(-len * ang.to_radians().cos()));
    svgr!(<g>
        {land::sky(sky, t)}
        <g transform={cam}>
            {land::sun(1300.0, 450.0, 38.0, sky, t)}
            {land::clouds(sky, t, 5, 30.0, 250.0, 5, 1.0)}
            {land::city(Era::Drowned, sky, t, 13, 560.0, 1.0, false)}
            // the viaduct and its train
            <path d={arches} fill="#2e2a33" />
            <rect x="-60" y="452" width="1760" height="26" fill="#3a3540" stroke={INK} stroke-width="1.4" />
            <path d={train} fill="#5a5f6a" stroke={INK} stroke-width="1.2" />
            <path d={train_win} fill={LAMP} opacity="0.9" />
            // the near towers and their panes
            <path d={bodies.clone()} fill="#2a2630" stroke={INK} stroke-width="1.6" />
            <path d={bodies} fill="url(#hatch-2)" opacity="0.35" />
            <path d={dark_panes} fill="#1a1820" />
            <path d={warm_panes} fill={LAMP_DEEP} opacity="0.85" />
            <path d={lit_panes} fill="#ffd98f" />
            <path d={mullions} stroke="#1f1c24" stroke-width="1.4" />
            <path d={ledges} stroke="#45404c" stroke-width="3" />
            // crowns: a water tank, a stepped top, a mast, a roof garden, a crane
            <path d="M6 330 V296 h40 v34 M14 296 v-6 h24 v6 M90 330 V262 M80 280 h20" fill="#2a2630" stroke={INK} stroke-width="1.6" />
            <path d="M162 420 v-14 h76 v14 M176 406 v-12 h48 v12" fill="#2a2630" stroke={INK} stroke-width="1.6" />
            <path d="M535 400 V292 M522 330 h26 M526 360 h18" stroke={INK} stroke-width="2.4" />
            <circle cx="535" cy="290" r="5" fill="#ff4a2a" opacity={0.5 + 0.5 * (t * 3.0).sin().abs()} />
            <path d="M850 430 q12 -16 24 0 q12 -20 26 0 q12 -14 22 0 q14 -18 28 0 q10 -12 20 0 Z" fill="#3a4a32" stroke={INK} stroke-width="1.2" />
            <path d="M1564 300 V190 M1500 196 H1650 M1630 196 V250 M1564 196 L1520 240" stroke="#1f1c24" stroke-width="4" fill="none" />
            <path d="M1626 250 h8 v8 h-8 Z" fill="#1f1c24" />
            // the clock tower's face
            <g transform="translate(347 210)">
                <circle r="58" fill="url(#glow-lamp)" opacity="0.5" />
                <circle r="40" fill="#f4e7c4" stroke={INK} stroke-width="3" />
                <circle r="34" fill="none" stroke="#8a7a5a" stroke-width="1" />
                <path d="M0 -34 v6 M34 0 h-6 M0 34 v-6 M-34 0 h6" stroke={INK} stroke-width="2" />
                <path d={hand(22.0, clock_hand)} stroke={INK} stroke-width="3" stroke-linecap="round" />
                <path d={hand(30.0, clock_hand * 12.0)} stroke={INK} stroke-width="2" stroke-linecap="round" />
                <circle r="3" fill={INK} />
            </g>
            <path d="M262 150 L347 76 L432 150 Z" fill="#2a2630" stroke={INK} stroke-width="1.6" />
            <path d="M347 76 V44" stroke={INK} stroke-width="2" />
            // the great screen
            <g transform="translate(1084 180)">
                <circle cx="76" cy="60" r="200" fill="url(#glow-blue)" opacity={0.3 * screen} />
                <rect x="-6" y="-6" width="164" height="132" fill="#141218" stroke={INK} stroke-width="2" />
                <rect x="0" y="0" width="152" height="120" fill="#0d2a30" />
                <rect x="0" y="0" width="152" height="120" fill="#4ae0d0" opacity={0.18 * screen} />
                <rect x="58" y="22" width="36" height="58" rx="4" fill="none" stroke="#bff6ef" stroke-width="3" opacity={screen} />
                <rect x="70" y="15" width="12" height="7" fill="#bff6ef" opacity={screen} />
                <rect x="63" y="52" width="26" height="23" fill="#5dff3a" opacity={0.85 * screen} />
                <text x="76" y="104" text-anchor="middle" font-family={MONO} font-size="10.5" fill="#d9fffa" opacity={screen}>{ad_text}</text>
            </g>
            <g transform="translate(866 470)">
                <rect x="0" y="0" width="92" height="30" fill="#2a0e1a" stroke={INK} stroke-width="1.4" />
                <text x="46" y="21" text-anchor="middle" font-family={MONO} font-size="15" letter-spacing="2" fill="#ff8ab8" opacity={0.7 + 0.3 * screen}>"CELLS"</text>
            </g>
            // the embankment and its carriages
            <rect x="-60" y={base} width="1760" height="50" fill="#2a2629" stroke={INK} stroke-width="1.6" />
            <path d={format!("M-60 {} H1700", n(base + 26.0))} stroke="#6a6060" stroke-width="1.2" stroke-dasharray="18 14" />
            <path d={cars} fill="#4a4650" stroke={INK} stroke-width="1" />
            <path d={glass} fill="#c9a98a" opacity="0.7" />
            <path d={heads} stroke="#fff6d8" stroke-width="3.4" />
            <path d={tails} stroke="#ff5a3a" stroke-width="3.4" />
            <path d="M-60 680 H1700" stroke="#1a1618" stroke-width="4" />
            {land::river(sky, t, 682.0, 792.0, 6)}
            {land::glint(1300.0, 682.0, 792.0, sky, t, 70.0)}
            {land::lights_on_water(&[60.0, 347.0, 560.0, 760.0, 1160.0, 1560.0], 682.0, sky, t)}
        </g>
        {tile_svg}
    </g>)
}

/// The Heap at Erith from across the marsh, in smog: it glitters on "alp".
fn heap_wide(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Smog;
    let alp = cue(a, 1, 3);
    let start = cue(a, 1, 2) - 1.4;
    let push = 1.0 + 0.12 * ease_in_out(progress(t, start, a.beat(2) - start));
    let cam = camera(push, 840.0, 330.0);
    let sparkle = 0.15 + 0.85 * ramp(t, alp - 0.3, 2.4);
    // glints inside the Heap's flanks: a triangle well within its outline
    let mut rng = Rng::new(271);
    let mut pts = Vec::new();
    for _ in 0..260 {
        let (mut u, mut v) = (rng.f(), rng.f());
        if u + v > 1.0 {
            u = 1.0 - u;
            v = 1.0 - v;
        }
        pts.push((840.0 - 400.0 * u + 400.0 * v, 250.0 + 440.0 * (u + v)));
    }
    svgr!(<g>
        {land::sky(sky, t)}
        <g transform={cam}>
            {land::sun(330.0, 170.0, 30.0, sky, t)}
            {land::clouds(sky, t, 4, 40.0, 220.0, 5, 1.2)}
            {land::city(Era::Drowned, sky, t, 12, 560.0, 0.7, false)}
            {land::marsh(sky, t, 10, 562.0, 792.0)}
            {land::heap(840.0, 700.0, 1150.0, 540.0, t, sky, 3, 0.0)}
            {glints(&pts, t, sparkle, 6.0, "#fffbe8")}
            {land::reeds(-20.0, 1640.0, 806.0, 120.0, t, 31, sky, 0.3, 0.0)}
            {land::flock(200.0, 80.0, 1200.0, 160.0, 9, 26.0, t, 2, Bird::Gull, sky)}
        </g>
    </g>)
}

/// The slope of the Heap: Tally crouched picking cells into his basket, the other
/// cell-larks about him, the overseer above with his stick.
fn slope(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Smog;
    let b3 = a.beat(3);
    let push = 1.0 + 0.06 * ease_in_out(progress(t, a.beat(2) - 1.0, 10.0));
    let cam = camera(push, 700.0, 460.0);
    let top = |x: f32| 668.0 - x * 0.2 + 12.0 * (x / 140.0).sin();
    // Tally: crouched, moving cells from the pile to his basket
    let at = Place::new(600.0, top(600.0) + 4.0, 2.5);
    let cycle = (t * 0.55).rem_euclid(1.0);
    let reach = smooth(clamp01((cycle - 0.1) / 0.3)) * (1.0 - smooth(clamp01((cycle - 0.6) / 0.3)));
    let mut pose = rig::crouch();
    pose.head = 22.0;
    pose.look = -0.6;
    let pile = (700.0 + 12.0 * (t * 0.9).sin(), top(700.0) + 6.0);
    let tray = (560.0, top(560.0) - 52.0);
    let hand = (lerp(tray.0, pile.0, reach), lerp(tray.1, pile.1, reach));
    pose.near_arm = TALLY_BOY.reach(at, &pose, true, hand);
    pose.near_arm.hand = Hand::Grip;
    pose.far_arm = TALLY_BOY.reach(at, &pose, false, (672.0, top(672.0) + 2.0));
    pose.far_arm.hand = Hand::Open;
    let pose = rig::alive(pose, t, 21);
    let hand_now = TALLY_BOY.hand_at(at, &pose, true);
    // the others
    let mut kid_a = people::child(3);
    kid_a.face.hat = Hat::None;
    kid_a.outfit.coat_color = "#4f5a5f";
    kid_a.outfit.neck = "#6b6a3a";
    let at_a = Place::new(250.0, top(250.0) + 4.0, 2.2);
    let mut pose_a = rig::kneel();
    pose_a.lean = 30.0;
    pose_a.head = 20.0;
    let dig = (330.0 + 10.0 * (t * 1.7).sin(), top(330.0) + 4.0 - 8.0 * (t * 1.7).sin().max(0.0));
    pose_a.near_arm = kid_a.reach(at_a, &pose_a, true, dig);
    pose_a.near_arm.hand = Hand::Grip;
    pose_a.far_arm = kid_a.reach(at_a, &pose_a, false, (312.0, top(312.0) + 2.0));
    pose_a.far_arm.hand = Hand::Open;
    let pose_a = rig::alive(pose_a, t, 22);
    let kid_b = people::child(8);
    let walk_x = 930.0 + 14.0 * (t - a.beat(2));
    let at_b = Place::new(walk_x, top(walk_x) + 4.0, 2.1);
    let mut pose_b = rig::walk(t * 3.2, 0.7);
    pose_b.lean = 16.0;
    pose_b.near_arm = Arm { shoulder: -30.0, elbow: 150.0, wrist: 0.0, hand: Hand::Grip };
    let pose_b = rig::alive(pose_b, t, 23);
    let sack_at = kid_b.hand_at(at_b, &pose_b, true);
    let kid_c = people::child(12);
    let at_c = Place::new(1130.0, 330.0, 1.2);
    let mut pose_c = rig::crouch();
    pose_c.near_arm.shoulder = 50.0 + 10.0 * (t * 1.3).sin();
    let pose_c = rig::alive(pose_c, t, 24);
    // the overseer on the slope above, pointing his stick at "Cell-larks"
    let ov_at = Place::new(1330.0, top(1330.0) - 6.0, 1.9).flip(true);
    let point = ease_in_out(progress(t, b3 - 0.2, 0.7)) * (1.0 - ease_in_out(progress(t, b3 + 4.0, 0.8)));
    let mut ov = rig::stand();
    ov.lean = -2.0;
    ov.head = 6.0 - 6.0 * point;
    ov.mouth = point * (0.3 + 0.3 * (t * 9.0).sin().abs());
    ov.brow = -0.6;
    ov.near_arm = Arm { shoulder: lerp(30.0, 78.0, point), elbow: lerp(40.0, 8.0, point), wrist: 0.0, hand: Hand::Grip };
    ov.far_arm = Arm { shoulder: -14.0, elbow: 70.0, wrist: 0.0, hand: Hand::Fist };
    let ov = rig::alive(ov, t, 25);
    let ov_hand = OVERSEER.hand_at(ov_at, &ov, true);
    let ang = (ov.near_arm.shoulder + ov.near_arm.elbow + ov.near_arm.wrist + 30.0).to_radians();
    let stick_dir = (-ang.sin(), ang.cos());
    let stick_end = (ov_hand.0 + stick_dir.0 * 130.0, ov_hand.1 + stick_dir.1 * 130.0);
    let stick_back = (ov_hand.0 - stick_dir.0 * 22.0, ov_hand.1 - stick_dir.1 * 22.0);
    let back = |x: f32| 300.0 - (x - 700.0) * 0.45 + 16.0 * (x / 90.0).sin() + 0.00012 * (x - 700.0).powi(2);
    svgr!(<g>
        {land::sky(sky, t)}
        <g transform={cam}>
            {land::sun(260.0, 120.0, 26.0, sky, t)}
            {land::clouds(sky, t, 14, 20.0, 170.0, 4, 1.0)}
            // far below: the marsh, the river and the city in the smoke
            {land::city(Era::Drowned, sky, t, 21, 300.0, 0.4, false)}
            {land::marsh(sky, t, 14, 316.0, 792.0)}
            {land::plume(420.0, 330.0, t, 7, 0.8, "#6a6354", 0.4, 0.6)}
            // the Heap goes on up behind them
            {heap_close(91, &back, -40.0, 1700.0, 800.0, 0.8, 1.8, t, 0.12, 0.5)}
            {land::flock(700.0, 40.0, 900.0, 140.0, 7, 22.0, t, 5, Bird::Gull, sky)}
            {shaded(&kid_c, at_c, &pose_c, t, 0.3)}
            {sign(150.0, top(150.0) + 10.0, 1.15, ["Erith Reclamation Co.", "Cell-larks Wanted", "paid in kind"], -4.0)}
            // the slope they work
            {heap_close(97, &top, -40.0, 1700.0, 820.0, 1.8, 4.2, t, 0.0, 0.5)}
            {junk(98, 70, -40.0, 1700.0, &top, 120.0, 1.0, t, 0.4)}
            {shaded(&kid_a, at_a, &pose_a, t, 0.06)}
            {basket(300.0, top(300.0) + 8.0, 1.6, 0.4)}
            {basket(522.0, top(522.0) + 8.0, 2.0, 0.3 + 0.1 * (t - a.beat(2)) / 3.0)}
            {shaded(&TALLY_BOY, at, &pose, t, 0.0)}
            {cell(hand_now.0 + 4.0, hand_now.1 + 6.0, 20.0, -30.0, "#35516b", 0.0)}
            <g transform={format!("translate({} {}) scale(1.6)", n(sack_at.0 - 10.0), n(sack_at.1 + 40.0))}>
                <path d="M-14 -40 C-30 -34 -34 -6 -20 4 C-8 12 12 10 16 -2 C20 -16 10 -36 -2 -42 Z" fill="#6d5f49" stroke={INK} stroke-width="1.2" />
                <path d="M-14 -40 C-30 -34 -34 -6 -20 4 C-8 12 12 10 16 -2 C20 -16 10 -36 -2 -42 Z" fill="url(#hatch-1)" opacity="0.5" />
            </g>
            {shaded(&kid_b, at_b, &pose_b, t, 0.05)}
            <path d={format!("M{} {} L{} {}", n(stick_back.0), n(stick_back.1), n(stick_end.0), n(stick_end.1))} stroke="#2a1d12" stroke-width="4.5" stroke-linecap="round" />
            {shaded(&OVERSEER, ov_at, &ov, t, 0.0)}
            {heap_close(99, &|x: f32| 770.0 + 14.0 * (x / 120.0).sin(), -40.0, 1700.0, 830.0, 4.5, 6.0, t, 0.0, 0.4)}
        </g>
    </g>)
}

/// Close: Tally's small hands strip a dead pack; he coughs.
fn hands(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Smog;
    let b4 = a.beat(4);
    let cough = window(t, b4 + 2.25, b4 + 3.0, 0.12);
    let jolt = cough * (0.6 + 0.4 * (t * 22.0).sin().abs());
    let pry = ease_in_out(progress(t, b4 - 0.2, 2.2));
    let at = Place::new(640.0, 600.0, 5.4);
    let mut pose = rig::crouch();
    pose.anchor = Anchor::Hip;
    pose.lean = 14.0 + 10.0 * jolt;
    pose.head = 24.0 + 14.0 * jolt;
    pose.look = -0.7;
    pose.brow = -0.2 - 0.6 * cough;
    pose.blink = cough;
    pose.mouth = 0.65 * jolt;
    pose.near_leg = Leg { hip: 70.0, knee: 140.0, ankle: 0.0 };
    pose.far_leg = Leg { hip: 60.0, knee: 130.0, ankle: 0.0 };
    // the pack sits on his knees; one hand holds it, the other works the blade under its lid
    let pack = (860.0, 560.0 + 20.0 * jolt);
    let blade = (pack.0 + 60.0 - 30.0 * pry, pack.1 - 36.0 - 12.0 * pry);
    pose.far_arm = TALLY_BOY.reach(at, &pose, false, (pack.0 - 96.0, pack.1 - 26.0));
    pose.far_arm.hand = Hand::Grip;
    pose.near_arm = TALLY_BOY.reach(at, &pose, true, (blade.0 + 40.0, blade.1 + 30.0 + 6.0 * (t * 8.0).sin() * (1.0 - cough)));
    pose.near_arm.hand = Hand::Grip;
    let pose = rig::alive(pose, t, 31);
    let mouth = mouth_at(&TALLY_BOY, at, &pose);
    let lid = -24.0 * pry;
    let mut cells_d = String::new();
    let mut caps_d = String::new();
    for k in 0..6 {
        let x = -100.0 + k as f32 * 34.0;
        let _ = write!(cells_d, "M{} -34 h30 v58 h-30 Z ", n(x));
        let _ = write!(caps_d, "M{} -34 h12 v-5 h-12 Z ", n(x + 9.0));
    }
    let puffs: Vec<Svgr> = (0..5)
        .map(|k| {
            let age = clamp01((t - (b4 + 2.3 + k as f32 * 0.13)) / 0.9);
            let show = if age > 0.0 && age < 1.0 { (1.0 - age) * 0.45 } else { 0.0 };
            svgr!(<circle cx={mouth.0 + 10.0 + age * 110.0 + k as f32 * 8.0} cy={mouth.1 + 6.0 + age * 20.0 - age * age * 50.0} r={6.0 + age * 34.0} fill="#c9c0aa" opacity={show} />)
        })
        .collect();
    let back = |x: f32| 430.0 - x * 0.1 + 24.0 * (x / 110.0).sin();
    let far_kid = people::child(19);
    let far_at = Place::new(1360.0, back(1360.0) + 30.0, 1.3);
    let mut far_pose = rig::crouch();
    far_pose.near_arm.shoulder = 48.0 + 10.0 * (t * 1.4).sin();
    let far_pose = rig::alive(far_pose, t, 33);
    svgr!(<g>
        {land::sky(sky, t)}
        {land::sun(150.0, 90.0, 28.0, sky, t)}
        {land::clouds(sky, t, 17, 10.0, 160.0, 3, 1.2)}
        // the Heap behind, softened by the smoke
        {heap_close(131, &back, -20.0, 1640.0, 820.0, 1.6, 3.4, t, 0.0, 0.25)}
        {land::plume(1180.0, back(1180.0) + 10.0, t, 9, 1.2, "#6a6354", 0.45, 0.7)}
        {shaded(&far_kid, far_at, &far_pose, t, 0.3)}
        <rect x="-10" y="-10" width="1640" height="830" fill="#9a8f79" opacity="0.3" />
        // Tally and his pack
        {TALLY_BOY.draw(at, &pose, t)}
        <g transform={format!("translate({} {}) rotate({})", n(pack.0), n(pack.1), n(-6.0 + 4.0 * jolt))}>
            <rect x="-118" y="-40" width="236" height="74" rx="6" fill="#2b3e52" stroke={INK} stroke-width="2.4" />
            <path d={cells_d} fill="#2f2b25" stroke={INK} stroke-width="1.6" opacity={pry} />
            <path d={caps_d} fill="#aaa290" stroke={INK} stroke-width="1" opacity={pry} />
            <path d="M-100 -10 H100" stroke="#b08a2a" stroke-width="3" opacity={pry} />
            <g transform={format!("rotate({} -118 -40)", n(lid))}>
                <rect x="-118" y="-52" width="236" height="16" rx="4" fill="#35516b" stroke={INK} stroke-width="2" />
                <rect x="-40" y="-50" width="80" height="11" fill="#d9ccae" />
                <text x="0" y="-41.5" text-anchor="middle" font-family={MONO} font-size="8" fill="#2a2018">"48V · DO NOT OPEN"</text>
            </g>
            <rect x="-118" y="-40" width="236" height="74" rx="6" fill="url(#hatch-2)" opacity="0.3" />
            <rect x="-110" y="6" width="70" height="20" fill="#d9ccae" opacity="0.8" />
            <text x="-75" y="20" text-anchor="middle" font-family={MONO} font-size="9" fill="#2a2018">"RECYCLE"</text>
        </g>
        <path d={format!("M{} {} L{} {}", n(blade.0), n(blade.1), n(blade.0 + 46.0), n(blade.1 + 40.0))} stroke="#9aa0a6" stroke-width="5" stroke-linecap="round" />
        <path d={format!("M{} {} L{} {}", n(blade.0 + 40.0), n(blade.1 + 34.0), n(blade.0 + 80.0), n(blade.1 + 70.0))} stroke="#6a3a22" stroke-width="12" stroke-linecap="round" />
        {hand_over(&TALLY_BOY, at, &pose, false, 1.15)}
        {hand_over(&TALLY_BOY, at, &pose, true, 1.15)}
        {puffs}
        {heap_close(137, &|x: f32| 734.0 + 12.0 * (x / 70.0).sin(), -20.0, 1640.0, 812.0, 3.6, 5.0, t, 0.3, 0.35)}
    </g>)
}

/// Soup at the foot of the Heap: the cook ladles into Tally's bowl; the others wait.
fn soup(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Dusk;
    let b4 = a.beat(4);
    let start = b4 + 3.9;
    let fire = 0.85 + 0.15 * noise(t * 8.0, 2);
    let ground_y = 744.0;
    // the ladle: stir in the pot, lift over the bowl, tip, return
    let lift = ease_in_out(progress(t, start + 0.4, 0.6));
    let tip = ease_in_out(progress(t, start + 1.0, 0.5)) * (1.0 - ease_in_out(progress(t, start + 2.0, 0.4)));
    let pot = (1010.0, 572.0);
    let bowl = (884.0, 556.0);
    let stir = (1.0 - lift) * 14.0;
    let ladle = (
        lerp(pot.0 + stir * (t * 3.0).cos(), bowl.0 + 14.0, lift),
        lerp(pot.1 + 6.0 + stir * 0.3 * (t * 3.0).sin(), bowl.1 - 34.0, lift),
    );
    let handle = (ladle.0 + 96.0, ladle.1 - 104.0 + 20.0 * tip);
    let cook_at = Place::new(1210.0, ground_y, 2.75).flip(true);
    let mut cook = rig::stand();
    cook.lean = 12.0;
    cook.head = 14.0;
    cook.look = -0.4;
    cook.smile = 0.2;
    cook.near_arm = COOK.reach(cook_at, &cook, true, handle);
    cook.near_arm.hand = Hand::Grip;
    cook.far_arm = Arm { shoulder: 20.0, elbow: 70.0, wrist: 0.0, hand: Hand::Relaxed };
    let cook = rig::alive(cook, t, 41);
    // Tally holds up his bowl
    let tally_at = Place::new(720.0, ground_y, 2.7);
    let mut tp = rig::stand();
    tp.lean = 6.0;
    tp.head = 10.0 - 6.0 * lift;
    tp.look = -0.2 + 0.4 * lift;
    tp.smile = 0.3 * tip;
    tp.near_arm = TALLY_BOY.reach(tally_at, &tp, true, (bowl.0 - 6.0, bowl.1 + 10.0));
    tp.near_arm.hand = Hand::Grip;
    tp.far_arm = TALLY_BOY.reach(tally_at, &tp, false, (bowl.0 - 30.0, bowl.1 + 8.0));
    tp.far_arm.hand = Hand::Grip;
    let tp = rig::alive(tp, t, 42);
    // the queue behind him, bowls held to their chests
    let queue = [(540.0, 9_u64, 2.6, 0.0), (400.0, 26, 2.5, 1.0), (270.0, 44, 2.45, 0.0), (130.0, 5, 2.4, 1.0)];
    let mut kids = Vec::new();
    for (i, (x, seed, s, look_back)) in queue.iter().enumerate() {
        let mut who = people::child(*seed);
        who.outfit.coat_color = ["#5a5a4a", "#7a5a44", "#4f5a5f", "#6c4b45"][i];
        let at = Place::new(*x, ground_y + i as f32 * 2.0, *s);
        let mut p = rig::stand();
        p.lean = 3.0;
        // the ones further back crane to see how much is left in the pot
        p.head = 6.0 + 4.0 * (t * 0.5 + i as f32).sin() - 8.0 * look_back;
        p.look = 0.3 * look_back;
        p.near_arm = Arm { shoulder: 4.0, elbow: 74.0, wrist: 0.0, hand: Hand::Grip };
        p.far_arm = Arm { shoulder: 8.0, elbow: 70.0, wrist: 0.0, hand: Hand::Grip };
        let p = rig::alive(p, t, 50 + i as u32);
        let h = who.hand_at(at, &p, true);
        kids.push(svgr!(<g>
            <path d={format!("M{} {} q14 16 28 0 Z", n(h.0 - 16.0), n(h.1 - 6.0))} fill="#8a8a86" stroke={INK} stroke-width="1.4" />
            <ellipse cx={h.0 - 2.0} cy={h.1 - 6.0} rx="14" ry="3" fill="#5a5a56" stroke={INK} stroke-width="1" />
        </g>));
        kids.push(shaded(&who, at, &p, t, 0.22 + 0.06 * i as f32));
    }
    kids.reverse();
    let stream = if tip > 0.3 {
        svgr!(<path d={format!("M{} {} Q{} {} {} {}", n(ladle.0 - 16.0), n(ladle.1 + 4.0), n(ladle.0 - 22.0), n(ladle.1 + 20.0), n(bowl.0 + 4.0), n(bowl.1 - 4.0))} stroke="#b9873a" stroke-width={3.0 + 3.0 * tip} fill="none" stroke-linecap="round" opacity="0.9" />)
    } else {
        Svgr::default()
    };
    let steam: Vec<Svgr> = (0..5)
        .map(|k| {
            let age = (t * 0.35 + k as f32 / 5.0).rem_euclid(1.0);
            let x = pot.0 - 40.0 + k as f32 * 20.0 + (t * 0.8 + k as f32).sin() * 12.0 * age;
            let y = pot.1 - 30.0 - age * 220.0;
            svgr!(<circle cx={x} cy={y} r={10.0 + age * 36.0} fill="#efe6d6" opacity={0.28 * (1.0 - age) * smooth(age * 4.0)} />)
        })
        .collect();
    let corrugations: String = (0..34).map(|k| format!("M{} {} L{} {} ", 806 + k * 25, 330 - k * 2, 806 + k * 25, 352 - k * 2)).collect();
    svgr!(<g>
        {land::sky(sky, t)}
        {land::clouds(sky, t, 23, 10.0, 120.0, 3, 1.0)}
        // the Heap blots out most of the sky
        {land::heap(760.0, 640.0, 2200.0, 620.0, t, sky, 7, 0.0)}
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a1e24" opacity="0.25" />
        <path d="M-10 646 C300 640 600 652 900 644 C1200 636 1400 650 1640 642 V812 H-10 Z" fill="#2c2622" />
        <path d="M-10 646 C300 640 600 652 900 644 C1200 636 1400 650 1640 642 V812 H-10 Z" fill="url(#hatch-3)" opacity="0.35" />
        {junk(149, 110, -10.0, 1630.0, &|x: f32| 650.0 + 4.0 * (x / 60.0).sin(), 90.0, 0.9, t, 0.2)}
        // the lean-to: corrugated iron, a lantern, the price chalked on a board
        <rect x="800" y="352" width="840" height="392" fill="#151110" />
        <path d="M820 744 V330 M1600 744 V274" stroke="#2a221a" stroke-width="10" />
        <path d="M800 330 L1640 270 L1640 300 L800 352 Z" fill="#5a544a" stroke={INK} stroke-width="2" />
        <path d={corrugations} stroke="#3a352d" stroke-width="1.6" />
        <path d="M1290 744 v-70 h120 v70 M1300 700 h100 M1306 674 v70 M1394 674 v70" fill="#3a2e24" stroke={INK} stroke-width="1.6" />
        <path d="M1440 744 C1430 704 1450 680 1480 684 C1510 680 1530 704 1520 744 Z" fill="#6d5f49" stroke={INK} stroke-width="1.4" />
        <g transform="translate(1340 420)">
            <rect x="0" y="0" width="190" height="120" fill="#1e2420" stroke="#5a4a32" stroke-width="7" />
            <text x="95" y="38" text-anchor="middle" font-family={SERIF_SC} font-size="22" fill="#e8e2d0">"Soup"</text>
            <text x="95" y="66" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="17" fill="#d9d2c0">"one bowl"</text>
            <text x="95" y="92" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="17" fill="#d9d2c0">"for a basket"</text>
        </g>
        <path d="M1150 300 V340" stroke={INK} stroke-width="2" />
        <circle cx="1150" cy="362" r="90" fill="url(#glow-lamp)" opacity={0.6 * fire} />
        <path d="M1140 340 h20 l-3 34 h-14 Z" fill="#2e2b26" stroke={INK} stroke-width="1.4" />
        <rect x="1144" y="346" width="12" height="20" fill={LAMP} opacity={fire} />
        // the fire under the pot
        <circle cx={pot.0} cy="690" r={260.0 * fire} fill="url(#glow-lamp)" opacity="0.55" />
        <path d="M930 744 L944 620 H1076 L1090 744 Z" fill="#2a2420" stroke={INK} stroke-width="2" />
        <path d="M944 650 H1076 M940 700 H1080" stroke="#14110e" stroke-width="3" />
        <path d="M960 624 q10 -30 20 -6 q8 -34 22 -4 q10 -28 20 0 q8 -24 18 2 Z" fill={LAMP} opacity={fire} />
        <path d="M968 624 q8 -18 14 -2 q8 -20 16 -2 q8 -16 14 2 Z" fill="#fff0c0" opacity={fire} />
        // the pot
        <path d={format!("M{} {} C{} {} {} {} {} {} Z", n(pot.0 - 100.0), n(pot.1), n(pot.0 - 104.0), n(pot.1 + 70.0), n(pot.0 + 104.0), n(pot.1 + 70.0), n(pot.0 + 100.0), n(pot.1))} fill="#1c1a18" stroke={INK} stroke-width="2.4" />
        <ellipse cx={pot.0} cy={pot.1} rx="100" ry="16" fill="#3a3430" stroke={INK} stroke-width="2.4" />
        <ellipse cx={pot.0} cy={pot.1 + 2.0} rx="88" ry="11" fill="#8a6a3a" />
        <ellipse cx={pot.0 - 20.0} cy={pot.1 + 1.0} rx="30" ry="4" fill="#c9a060" opacity="0.6" />
        <path d={format!("M{} {} q-14 -6 -12 10 M{} {} q14 -6 12 10", n(pot.0 - 100.0), n(pot.1 + 6.0), n(pot.0 + 100.0), n(pot.1 + 6.0))} stroke="#1c1a18" stroke-width="4" fill="none" />
        {steam}
        // the people
        {kids}
        {shaded(&COOK, cook_at, &cook, t, 0.12)}
        <path d={format!("M{} {} L{} {}", n(handle.0), n(handle.1), n(ladle.0 + 4.0), n(ladle.1 - 6.0))} stroke="#5a5a5e" stroke-width="4" stroke-linecap="round" />
        <g transform={format!("translate({} {}) rotate({})", n(ladle.0), n(ladle.1), n(-50.0 * tip))}>
            <path d="M-18 -6 Q0 18 18 -6 Z" fill="#7a7a7e" stroke={INK} stroke-width="1.6" />
        </g>
        {stream}
        {shaded(&TALLY_BOY, tally_at, &tp, t, 0.12)}
        <g transform={format!("translate({} {})", n(bowl.0), n(bowl.1))}>
            <path d="M-30 -8 Q-28 16 0 18 Q28 16 30 -8 Z" fill="#9a9a96" stroke={INK} stroke-width="1.8" />
            <ellipse cx="0" cy="-8" rx="30" ry="6" fill="#6a6a66" stroke={INK} stroke-width="1.4" />
            <ellipse cx="0" cy="-7" rx="24" ry="4" fill="#b9873a" opacity={ramp(t, start + 1.2, 0.8)} />
        </g>
        // trodden mud, puddles and dropped cells
        <rect x="-10" y={ground_y} width="1640" height="70" fill="#2a2420" />
        {land::puddle(380.0, ground_y + 26.0, 180.0, sky, t)}
        <ellipse cx="1000" cy={ground_y + 22.0} rx="160" ry="10" fill="#4a3a2a" opacity="0.8" />
        <ellipse cx="1000" cy={ground_y + 22.0} rx="70" ry="4" fill={LAMP} opacity={0.4 * fire} />
        {junk(151, 40, -10.0, 1630.0, &|x: f32| ground_y + 6.0 + 4.0 * (x / 40.0).sin(), 50.0, 1.4, t, 0.3)}
    </g>)
}

/// Night comes on: Selenium stands on the summit against the rising moon, and Tally climbs
/// toward her.
fn summit(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Night;
    let b5 = a.beat(5);
    let moon_y = lerp(400.0, 250.0, ease_out(progress(t, b5 - 1.4, 7.0)));
    let ridge = |x: f32| 330.0 + 0.0008 * (x - 860.0).powi(2) + 8.0 * (x / 37.0).sin() + 5.0 * (x / 13.0).sin();
    let sel_at = Place::new(870.0, ridge(870.0) + 3.0, 1.15);
    let mut sp = rig::stand();
    sp.head = -12.0;
    sp.look = 0.5;
    sp.mouth = 0.2 + 0.3 * (0.5 + 0.5 * (t * 5.0).sin());
    sp.near_arm = Arm { shoulder: 10.0, elbow: 100.0, wrist: 0.0, hand: Hand::Grip };
    sp.far_arm = Arm { shoulder: 18.0, elbow: 90.0, wrist: 0.0, hand: Hand::Grip };
    let sp = rig::alive(sp, t, 61);
    // Tally climbs, then stops to look up
    let climb = ease_out(progress(t, b5 - 1.2, 3.6));
    let walking = 1.0 - ramp(t, b5 + 2.0, 0.5);
    let near = |x: f32| 640.0 - (x - 200.0) * 0.36 + 10.0 * (x / 70.0).sin();
    let tx = lerp(300.0, 560.0, climb);
    let tally_at = Place::new(tx, near(tx) + 4.0, 2.0);
    // the stride dies away as he stops, so the legs settle rather than snap
    let mut tp = rig::walk(t * 4.0, 0.8 * walking);
    tp.lean = 14.0 * walking;
    tp.head = lerp(6.0, -24.0, 1.0 - walking);
    tp.look = lerp(-0.2, 0.7, 1.0 - walking);
    let tp = rig::alive(tp, t, 62);
    svgr!(<g>
        {land::sky(sky, t)}
        {land::clouds(sky, t, 31, 30.0, 200.0, 4, 1.0)}
        {land::moon(900.0, moon_y, 70.0, 1.2)}
        {land::city(Era::Drowned, sky, t, 44, 450.0, 0.42, false)}
        {land::river(sky, t, 474.0, 560.0, 4)}
        {land::glint(900.0, 474.0, 560.0, sky, t, 50.0)}
        {heap_close(171, &ridge, -20.0, 1640.0, 820.0, 0.9, 2.0, t, 0.45, 0.6)}
        {shaded(&SELENIUM_GIRL, sel_at, &sp, t, 0.62)}
        {heap_close(173, &near, -20.0, 1640.0, 820.0, 2.0, 4.0, t, 0.4, 0.7)}
        {shaded(&TALLY_BOY, tally_at, &tp, t, 0.45)}
    </g>)
}

/// Selenium kneels on the summit and sings to a dead cell, head up, as though it might
/// wake; Tally sits below and listens; the cells about them stir.
fn song(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Night;
    let c1 = cue(a, 5, 1);
    let c2 = cue(a, 5, 2);
    let phrase = 0.5 + 0.5 * noise(t * 0.7, 5);
    let sing = (0.18 + 0.42 * (0.5 + 0.5 * (t * 6.2).sin()) * phrase) * window(t, c1 - 0.6, c2 + 3.5, 0.4);
    let wake = ramp(t, c1, 3.0);
    let kind = ease_in_out(progress(t, c2, 1.6));
    let ridge = |x: f32| 560.0 + 0.00026 * (x - 520.0).powi(2) + 6.0 * (x / 41.0).sin() + 3.0 * (x / 13.0).sin();
    let sel_at = Place::new(520.0, ridge(520.0) + 6.0, 3.1);
    let mut sp = rig::kneel();
    sp.lean = 4.0;
    sp.head = -20.0 + 3.0 * (t * 0.8).sin();
    sp.look = 0.6;
    sp.blink = 0.35;
    sp.mouth = sing;
    sp.brow = 0.35;
    sp.smile = 0.2 + 0.3 * kind;
    sp.near_arm = Arm { shoulder: 12.0, elbow: 104.0, wrist: 8.0, hand: Hand::Grip };
    sp.far_arm = Arm { shoulder: 22.0, elbow: 92.0, wrist: 0.0, hand: Hand::Open };
    let sp = rig::alive(sp, t, 71);
    let held = SELENIUM_GIRL.hand_at(sel_at, &sp, true);
    // Tally sits below on the right, his arms about his knees, looking up at her
    let tally_at = Place::new(1090.0, ridge(1090.0) + 4.0, 3.0).flip(true);
    let mut tp = rig::sit();
    tp.lean = 20.0;
    tp.head = -14.0;
    tp.look = 0.5;
    tp.smile = 0.15 + 0.35 * kind;
    tp.near_leg = Leg { hip: 100.0, knee: 150.0, ankle: 0.0 };
    tp.far_leg = Leg { hip: 94.0, knee: 146.0, ankle: 0.0 };
    let knee = (29.5, -5.2);
    tp.near_arm = TALLY_BOY.reach(tally_at, &tp, true, tally_at.to_plate((knee.0 - 4.0, knee.1 + 8.0)));
    tp.near_arm.hand = Hand::Grip;
    tp.far_arm = TALLY_BOY.reach(tally_at, &tp, false, tally_at.to_plate((knee.0 - 8.0, knee.1 + 10.0)));
    tp.far_arm.hand = Hand::Grip;
    let tp = rig::alive(tp, t, 72);
    // notes rising from her song toward the moon
    let mouth = mouth_at(&SELENIUM_GIRL, sel_at, &sp);
    let mut notes = Vec::new();
    for k in 0..6 {
        let age = (t * 0.32 + k as f32 / 6.0).rem_euclid(1.0);
        let on = window(t, c1 - 0.4, c2 + 3.0, 0.5);
        if on < 0.01 {
            continue;
        }
        let x = mouth.0 + 30.0 + age * 260.0 + 30.0 * (age * 6.0 + k as f32).sin();
        let y = mouth.1 - 20.0 - age * 280.0;
        let o = on * smooth(age * 6.0) * (1.0 - age) * 0.85;
        let flag = if k % 2 == 0 { "M6 -22 q8 4 6 12" } else { "M6 -22 L20 -26 L20 -18 L6 -14 Z" };
        notes.push(svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(-12.0 + 10.0 * (age * 5.0).sin()))} opacity={o}>
            <ellipse cx="0" cy="0" rx="7" ry="5" transform="rotate(-20)" fill="#f4ecd2" />
            <path d="M6 -2 V-22" stroke="#f4ecd2" stroke-width="2" />
            <path d={flag} stroke="#f4ecd2" stroke-width="2" fill="#f4ecd2" />
        </g>));
    }
    // cells about them that stir as she sings
    let mut rng = Rng::new(301);
    let mut stirring = Vec::new();
    for k in 0..8 {
        let x = rng.range(120.0, 1500.0);
        let y = ridge(x) + rng.range(30.0, 160.0);
        let pulse = wake * (0.5 + 0.5 * (t * 2.0 + k as f32 * 1.3).sin()).powf(3.0) * 0.5;
        let wrap = *rng.pick(&["#35516b", "#7a3b28", "#6b6440", "#2a5a5a"]);
        stirring.push(cell(x, y, rng.range(26.0, 40.0), rng.range(-60.0, 60.0), wrap, pulse + kind * 0.2));
    }
    let cell_glow = 0.15 * wake + 0.85 * kind;
    svgr!(<g>
        {land::sky(sky, t)}
        {land::moon(470.0, 250.0, 116.0, 1.3)}
        {land::clouds(sky, t, 37, 60.0, 220.0, 3, 1.0)}
        // far below: the estuary and the lights of the city
        {land::city(Era::Drowned, sky, t, 51, 540.0, 0.36, false)}
        {land::river(sky, t, 560.0, 640.0, 9)}
        {land::glint(470.0, 560.0, 640.0, sky, t, 60.0)}
        // the summit
        {heap_close(181, &ridge, -20.0, 1640.0, 820.0, 2.2, 5.0, t, 0.42, 0.6)}
        {stirring}
        <circle cx={held.0 + 12.0} cy={held.1} r="160" fill="url(#glow-white)" opacity={0.12 + 0.2 * kind} />
        {shaded(&SELENIUM_GIRL, sel_at, &sp, t, 0.38 - 0.12 * kind)}
        {cell(held.0 + 14.0, held.1 - 4.0, 34.0, -18.0, "#35516b", cell_glow)}
        {shaded(&TALLY_BOY, tally_at, &tp, t, 0.4 - 0.12 * kind)}
        {notes}
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#vignette)" />
    </g>)
}
