//! Section the Eighth: FAILED.
//! Tally writes the word in the Ledger, his face over the page; he looses his letters to
//! the newspapers from the shop door; the papers come down and the bubble bursts; a stone
//! through the workshop window, worse words through the letterbox, and Selenium walking
//! away along Lime Street as the leaves come down; the price levelling off under a ruled
//! line; snow over Lime Street and a candle upstairs; and Mr. Thrum, propped on his pillows,
//! giving the Ledger into Tally's hands before the candle goes out.
use super::ch06::{blend, talk, track, view};
use super::ch07::{facade_skew, flat, hand_over, thrum_abed, SHOP_GREEN};
use crate::cast::people::{self, Place, SELENIUM_YOUNG, TALLY_YOUTH};
use crate::cast::rig::{self, Arm, Hand};
use crate::cast::wear;
use crate::sets::shop::{self, Exterior, Interior, FRONT, WORKSHOP};
use crate::sets::street::{self, DoorStyle, Glow};
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::f32::consts::PI;
use std::fmt::Write as _;

/// The Ledger's leather, as the workshop's bench shows it.
const LEDGER_RED: &str = "#6a2a22";
const BROWN_INK: &str = "#3b2a1c";

pub fn art(a: &Art) -> Svgr<'static> {
    let c01 = cue(a, 0, 1);
    let c21 = cue(a, 2, 1);
    // (start, dissolve, shot): the window, letterbox and street shots follow each other fast
    let shots: [(f32, f32, fn(f32, &Art) -> Svgr<'static>); 9] = [
        (0.0, 1.1, ledger),
        (c01 - 0.1, 1.1, envelopes),
        (a.beat(1) - 0.2, 1.1, newspapers),
        (a.beat(2) - 0.1, 1.1, stone),
        (c21 - 0.2, 0.4, letterbox),
        (c21 + 2.3, 0.6, goodbye),
        (a.beat(3) - 0.2, 1.1, chart),
        (a.beat(4) - 0.3, 1.1, snow),
        (cue(a, 4, 1) - 0.3, 1.1, deathbed),
    ];
    let mut out = Vec::new();
    for (i, (start, fade, draw)) in shots.iter().enumerate() {
        let end = shots.get(i + 1).map_or(f32::INFINITY, |(next, _, _)| *next);
        if let Some(opacity) = super::shot(a.t, *start, end, *fade) {
            let body = draw(a.t, a);
            out.push(svgr!(<g opacity={opacity}>{body}</g>));
        }
    }
    Svgr::from(out)
}

/// Start (scene seconds) of caption cue `c` of narration line `line`.
pub(crate) fn cue(a: &Art, line: usize, c: usize) -> f32 {
    a.timing
        .lines
        .get(line)
        .and_then(|l| l.cues.get(c))
        .map_or(a.timing.length, |cue| cue.start)
}

/// The part of the polyline `points` drawn by `f` (0..1, by segment).
pub(crate) fn partial(points: &[(f32, f32)], f: f32) -> Vec<(f32, f32)> {
    if points.is_empty() || f <= 0.0 {
        return Vec::new();
    }
    let segments = points.len() - 1;
    let pos = clamp01(f) * segments as f32;
    let whole = pos.floor() as usize;
    let mut out: Vec<(f32, f32)> = points[..=whole.min(segments)].to_vec();
    if whole < segments {
        let (a, b) = (points[whole], points[whole + 1]);
        let r = pos - whole as f32;
        out.push((lerp(a.0, b.0, r), lerp(a.1, b.1, r)));
    }
    out
}

/// A candle on its dish, the flame's base at (x, y); `k` shrinks the flame to nothing.
pub(crate) fn candle(x: f32, y: f32, t: f32, k: f32, seed: u32) -> Svgr<'static> {
    let sway = noise(t * 3.0, seed) * 3.0;
    let tall = (34.0 + noise(t * 9.0, seed + 1) * 4.0) * k;
    let flame = format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
        n(x - 7.0 * k), n(y),
        n(x - 9.0 * k), n(y - tall * 0.5), n(x + sway - 2.0), n(y - tall * 0.8), n(x + sway), n(y - tall),
        n(x + sway + 2.0), n(y - tall * 0.8), n(x + 9.0 * k), n(y - tall * 0.5), n(x + 7.0 * k), n(y)
    );
    let inner = format!("M{} {} Q{} {} {} {} Q{} {} {} {} Z", n(x - 3.0 * k), n(y), n(x), n(y - tall * 0.6), n(x + 3.0 * k), n(y), n(x), n(y + 3.0 * k), n(x - 3.0 * k), n(y));
    svgr!(<g>
        <path d={format!("M{} {} q-3 30 2 60 q2 20 -1 30 L{} {} Z", n(x - 12.0), n(y + 8.0), n(x - 12.0), n(y + 100.0))} fill="#d9cfb6" opacity="0.6" />
        <rect x={x - 12.0} y={y + 8.0} width="24" height="92" fill="#eee5cf" stroke={INK} stroke-width="1.5" />
        <path d={format!("M{} {} q4 8 0 16 q-3 6 1 12", n(x + 9.0), n(y + 12.0))} stroke="#e2d7bd" stroke-width="4" fill="none" />
        <path d={format!("M{} {} v-8", n(x), n(y + 8.0))} stroke={INK} stroke-width="1.6" />
        <ellipse cx={x} cy={y + 102.0} rx="40" ry="9" fill="#8a6a34" stroke={INK} stroke-width="1.6" />
        <path d={format!("M{} {} q22 -4 26 -18 q4 -10 -6 -10", n(x + 38.0), n(y + 100.0))} stroke="#8a6a34" stroke-width="4" fill="none" />
        <path d={flame} fill="#ffcf6e" opacity={k} />
        <path d={inner} fill="#fff6dc" opacity={k} />
    </g>)
}

/// Smoke curling up from a snuffed wick at (x, y), `age` seconds after.
fn wick_smoke(x: f32, y: f32, age: f32) -> Svgr<'static> {
    if age <= 0.0 {
        return Svgr::default();
    }
    let mut pts = Vec::new();
    for i in 0..14 {
        let h = i as f32 * 12.0 * (0.4 + age.min(2.5));
        pts.push((x + (h * 0.05 + age * 2.0).sin() * (4.0 + h * 0.12), y - h));
    }
    let fade = 1.0 - ramp(age, 1.5, 1.5);
    svgr!(<path d={curve(&pts)} stroke="#cfd6de" stroke-width="3" fill="none" opacity={0.6 * fade} stroke-linecap="round" />)
}

// ----------------------------------------------------------------- shot A: FAILED

/// Where FAILED is written: (left, right, baseline).
const WORD: (f32, f32, f32) = (470.0, 660.0, 566.0);

/// A point of the underlining flourish, `u` along it.
fn flourish_at(u: f32) -> (f32, f32) {
    (lerp(WORD.0 - 12.0, WORD.1 + 34.0, u), WORD.2 + 16.0 + 5.0 * (u * PI * 1.5).sin() - 8.0 * u * u)
}

/// The open Ledger, close: its pages, the old entries, and the word being written.
fn ledger_book(write: f32, nib_x: f32, flourish: f32, blot: f32) -> Svgr<'static> {
    let failed = if write > 0.0 {
        svgr!(<g>
            <defs><clipPath id="ch08-failed"><rect x={WORD.0 - 10.0} y={WORD.2 - 90.0} width={(nib_x - WORD.0 + 12.0).max(1.0)} height="120" /></clipPath></defs>
            <g clip-path="url(#ch08-failed)">
                <text x={WORD.0} y={WORD.2 + 2.0} font-family={SERIF} font-style="italic" font-size="58" letter-spacing="2" fill={RED_INK}>"FAILED"</text>
            </g>
        </g>)
    } else {
        Svgr::default()
    };
    let blot_svg = if blot > 0.0 {
        svgr!(<g>
            <circle cx={WORD.1 + 36.0} cy={WORD.2 + 6.0} r={6.0 * blot} fill={RED_INK} opacity={0.9 * blot} />
            <circle cx={WORD.1 + 42.0} cy={WORD.2 + 11.0} r={2.6 * blot} fill={RED_INK} opacity={0.8 * blot} />
        </g>)
    } else {
        Svgr::default()
    };
    let mut rules = String::new();
    for k in 0..14 {
        let y = 300.0 + k as f32 * 36.0;
        let _ = write!(rules, "M392 {} L990 {} M1030 {} L1650 {} ", n(y), n(y + 6.0), n(y + 6.0), n(y));
    }
    let entry = |y: f32, text: &'static str, size: f32, color: &'static str| {
        svgr!(<text x="452" y={y} font-family={SERIF} font-style="italic" font-size={size} fill={color}>{text}</text>)
    };
    let right = |y: f32, text: &'static str| {
        svgr!(<text x="1122" y={y} font-family={SERIF} font-style="italic" font-size="19" fill="#5a4630" opacity="0.8">{text}</text>)
    };
    let (wx0, _, wy) = WORD;
    let flourish_pts: Vec<(f32, f32)> = (0..=16).map(|i| flourish_at(i as f32 / 16.0)).collect();
    let fl = partial(&flourish_pts, flourish);
    let fl_d = if fl.len() > 1 { curve(&fl) } else { String::new() };
    svgr!(<g>
        // the boards and the stack of pages
        <path d="M330 232 L1660 232 L1660 820 L290 820 Z" fill={LEDGER_RED} stroke={INK} stroke-width="3" />
        <path d="M330 232 L1660 232 L1660 820 L290 820 Z" fill="url(#hatch-2)" opacity="0.25" />
        <path d="M372 250 Q690 232 1004 262 L1010 820 L352 820 Z" fill="#d9caa6" stroke={INK} stroke-width="1.5" />
        <path d="M1010 262 Q1330 232 1660 250 L1660 820 L1010 820 Z" fill="#d9caa6" stroke={INK} stroke-width="1.5" />
        <path d="M382 262 Q690 246 1000 274 L1000 820 L364 820 Z" fill="#f1e6cb" stroke={INK} stroke-width="1.5" />
        <path d="M1020 274 Q1330 246 1660 262 L1660 820 L1020 820 Z" fill="#efe3c6" stroke={INK} stroke-width="1.5" />
        <path d="M1000 274 Q1010 300 1020 274 L1020 820 L1000 820 Z" fill="#c9b78f" />
        <rect x="366" y="262" width="654" height="560" fill="url(#stipple)" opacity="0.08" />
        <path d={rules} stroke="#9fb3c8" stroke-width="1" opacity="0.6" />
        <path d="M440 270 V820 M1110 270 V820" stroke="#c98a7a" stroke-width="1.2" opacity="0.6" />
        <text x="720" y="300" text-anchor="middle" font-family={SERIF_SC} font-size="20" fill={BROWN_INK}>"The 20th of May, 2048"</text>
        {entry(342.0, "No. 9,412 — Thames silt, Erith: lead, as stated.", 19.0, BROWN_INK)}
        {entry(378.0, "No. 9,413 — A cell-lark’s battery: weighed true.", 19.0, BROWN_INK)}
        {entry(414.0, "No. 9,414 — Glisterium, Sample I, for Mr. Q. Glister.", 20.0, BROWN_INK)}
        {entry(450.0, "   magnet: lifts at one corner only, as iron does.", 19.0, "#2f3f5f")}
        {entry(486.0, "   resistance at 77 K: falls, and falls, never to nothing.", 19.0, "#2f3f5f")}
        <text x={wx0 - 18.0} y={wy} text-anchor="end" font-family={SERIF} font-style="italic" font-size="22" fill={BROWN_INK}>"Verdict:"</text>
        {right(306.0, "No. 9,401 — Brass, sold as gold. Failed.")}
        {right(342.0, "No. 9,402 — A wire said to be lossless. Failed.")}
        {right(378.0, "No. 9,403 — Copper, honest. Passed.")}
        {right(414.0, "No. 9,404 — A ‘perpetual’ cell. Failed.")}
        {right(450.0, "No. 9,405 — Thallium salt, Fenn: as stated.")}
        {right(486.0, "No. 9,406 — Tin. Passed.")}
        {failed}
        <path d={fl_d} stroke={RED_INK} stroke-width="3.5" fill="none" stroke-linecap="round" />
        {blot_svg}
    </g>)
}

/// A dip pen with its nib at (x, y), leaning back toward the writer by `angle`.
fn dip_pen(x: f32, y: f32, angle: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="1" />
        <path d="M0 0 L0 -16" stroke={INK} stroke-width="0.7" />
        <path d="M0 0 L1.4 -6 L-1.4 -6 Z" fill={RED_INK} />
        <path d="M-4 -26 L4 -26 L3 -42 L-3 -42 Z" fill="#b89a5a" stroke={INK} stroke-width="1" />
        <path d="M-3.4 -42 L3.4 -42 L3 -180 L-3 -180 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
    </g>)
}

/// Shot A: over Tally's shoulder, the Ledger; he writes FAILED in red, underlines it, and his
/// pen rests: it hardly shakes at all.
fn ledger(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    let write = progress(t, b0 + 1.0, 2.8);
    let flourish = ease_in_out(progress(t, b0 + 3.9, 0.6));
    let blot = ramp(t, b0 + 4.7, 0.25);
    let (wx0, wx1, wy) = WORD;
    let tremor = (noise(t * 13.0, 5) * 1.2, noise(t * 11.0, 6) * 1.2);
    let nib = if t < b0 + 1.0 {
        let k = ease_in_out(progress(t, b0 + 0.2, 0.8));
        (lerp(wx0 - 40.0, wx0 + 4.0, k), lerp(wy - 110.0, wy - 44.0, k))
    } else if write < 1.0 {
        let strokes = (write * 6.0 * PI).sin().abs();
        (lerp(wx0 + 4.0, wx1 - 8.0, write), wy - 6.0 - 36.0 * strokes)
    } else if t < b0 + 3.9 {
        let k = ease_in_out(progress(t, b0 + 3.8, 0.1));
        let f0 = flourish_at(0.0);
        (lerp(wx1 - 8.0, f0.0, k), lerp(wy - 16.0, f0.1, k))
    } else if flourish < 1.0 {
        flourish_at(flourish)
    } else {
        let lift = ease_out(progress(t, b0 + 4.9, 0.8));
        let f1 = flourish_at(1.0);
        (f1.0 + 14.0 * lift, f1.1 - 50.0 * lift)
    };
    let nib = (nib.0 + tremor.0, nib.1 + tremor.1);
    let pa = (-32.0f32).to_radians();
    let grip_off = (70.0 * pa.sin(), -70.0 * pa.cos());
    let grip = (nib.0 + grip_off.0, nib.1 + grip_off.1);
    // Tally at the left, close, bent over the book, the pen hand on the page
    let scale = 5.4;
    let mut pose = rig::stand();
    pose.lean = 24.0;
    pose.head = 30.0;
    pose.look = -0.8;
    pose.brow = -0.15 + 0.15 * ramp(t, b0 + 4.4, 1.0);
    pose.far_arm = Arm { shoulder: 30.0, elbow: 60.0, wrist: 0.0, hand: Hand::Open };
    let pose = rig::alive(pose, t, 3);
    let sh = {
        let j = rig::solve(&TALLY_YOUTH.build, &pose);
        (j.shoulder.0, j.shoulder.1 + j.lift)
    };
    let shoulder_at = (289.0 + 0.2 * (nib.0 - wx0).max(0.0), 300.0);
    let place = Place::new(shoulder_at.0 - sh.0 * scale, shoulder_at.1 - sh.1 * scale, scale);
    let mut pose = pose;
    let back = TALLY_YOUTH.build.hand * 0.55 * scale;
    let (dx, dy) = (grip.0 - shoulder_at.0, grip.1 - shoulder_at.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    pose.near_arm = TALLY_YOUTH.reach(place, &pose, true, (grip.0 - ux * back, grip.1 - uy * back));
    pose.near_arm.hand = Hand::Grip;
    pose.near_arm.wrist = ux.atan2(uy).to_degrees() - (pose.near_arm.shoulder + pose.near_arm.elbow);
    let hand = TALLY_YOUTH.hand_at(place, &pose, true);
    let pen_at = (hand.0 - grip_off.0, hand.1 - grip_off.1);
    let fl = 0.92 + 0.08 * noise(t * 5.0, 21);
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.0, 810.0, 396.0), (b0 + 0.5, 4.0, 1.12, 640.0, 430.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#24170f" />
        <g transform={view(z, cx, cy)}>
            <rect x="-10" y="-10" width="1640" height="812" fill="#3a2516" />
            <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.2" />
            // the oil lamp beyond the book
            <path d="M1380 230 L1460 230 L1450 200 L1390 200 Z" fill="#b08d57" stroke={INK} stroke-width="2" />
            <path d="M1396 200 C1380 160 1390 120 1404 90 L1436 90 C1450 120 1460 160 1444 200 Z" fill="#9c2a22" stroke={INK} stroke-width="2" />
            <path d="M1406 90 L1404 10 L1436 10 L1434 90 Z" fill="#f3efe2" fill-opacity="0.35" stroke={INK} stroke-width="1.5" />
            <path d="M1420 70 q-8 -16 0 -34 q8 18 0 34 Z" fill="#ffcf6e" />
            <circle cx="1420" cy="60" r={700.0 * fl} fill="url(#glow-lamp)" opacity="0.55" />
            // the inkwell
            <path d="M1150 232 L1170 196 L1230 196 L1250 232 Z" fill="#2a2420" stroke={INK} stroke-width="2" />
            <ellipse cx="1200" cy="196" rx="16" ry="5" fill="#120a08" stroke={INK} stroke-width="1.5" />
            {ledger_book(write, pen_at.0, flourish, blot)}
            {TALLY_YOUTH.draw(place, &pose, t)}
            {dip_pen(pen_at.0, pen_at.1, -32.0)}
            {hand_over(&TALLY_YOUTH, place, &pose, true)}
            <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.7" />
        </g>
    </g>)
}

// ------------------------------------------------------------- shot B: the letters go

fn envelope_bird(x: f32, y: f32, s: f32, angle: f32, flap: f32, opacity: f32) -> Svgr<'static> {
    let wing = 18.0 * flap;
    svgr!(<g transform={format!("translate({} {}) rotate({}) scale({:.3})", n(x), n(y), n(angle), s)} opacity={opacity}>
        <path d={format!("M-18 -4 L-44 {} L-18 8 Z", n(-6.0 - wing))} fill="#ddd3bb" stroke={INK} stroke-width="1.2" />
        <path d={format!("M18 -4 L44 {} L18 8 Z", n(-6.0 - wing))} fill="#ddd3bb" stroke={INK} stroke-width="1.2" />
        <rect x="-21" y="-13" width="42" height="27" fill="#f3ecda" stroke={INK} stroke-width="1.4" />
        <path d="M-21 -13 L0 3 L21 -13" fill="none" stroke={INK} stroke-width="1.2" />
        <circle cx="0" cy="3" r="3.4" fill={RED_INK} />
    </g>)
}

/// Shot B: at night, from the open shop door, Tally looses his letters to every newspaper in
/// London; they go up over the river like birds.
fn envelopes(t: f32, a: &Art) -> Svgr<'static> {
    let c = cue(a, 0, 1);
    let m = Exterior::Night2048;
    let door = FRONT.door;
    let place = Place::new(FRONT.threshold.0 - 6.0, FRONT.ground + 2.0, 0.92).flip(true);
    let throw = |k: f32| (0.5 - 0.5 * (k * 2.0 * PI).cos()).powf(0.6);
    let fling = throw(((t - (c - 0.9)) / 0.8).clamp(0.0, 1.0)) * window(t, c - 0.9, c + 2.8, 0.2);
    let mut pose = rig::stand();
    pose.head = -14.0 * window(t, c - 0.5, c + 4.0, 0.6);
    pose.look = 0.6;
    pose.smile = 0.15;
    pose.near_arm = Arm { shoulder: lerp(60.0, 160.0, fling), elbow: lerp(90.0, 10.0, fling), wrist: 0.0, hand: if fling > 0.4 { Hand::Open } else { Hand::Grip } };
    pose.far_arm = Arm { shoulder: lerp(50.0, 140.0, fling * 0.8), elbow: lerp(95.0, 20.0, fling), wrist: 0.0, hand: Hand::Open };
    let pose = rig::alive(pose, t, 3);
    let held = 1.0 - ramp(t, c - 0.5, 0.6);
    let bundle_at = TALLY_YOUTH.hand_at(place, &pose, true);
    let mut birds = Vec::new();
    for i in 0..16u64 {
        let mut rng = Rng::new(800 + i);
        let launch = c - 0.7 + i as f32 * 0.2 + rng.f() * 0.1;
        let span = 3.2 + rng.f();
        let p = progress(t, launch, span);
        if p <= 0.0 {
            continue;
        }
        let x0 = door.cx() - 30.0 + rng.range(-10.0, 10.0);
        let tx = rng.range(-40.0, 420.0);
        let ty = rng.range(60.0, 300.0);
        let e = ease_out(p);
        let arc = 4.0 * e * (1.0 - e);
        let x = lerp(x0, tx, e) + (t * 2.3 + i as f32).sin() * 14.0 * (1.0 - e);
        let y = lerp(FRONT.ground - 150.0, ty, e) - 120.0 * arc;
        let s = lerp(1.0, 0.38, e.powf(0.7));
        let flap = (t * (11.0 + rng.f() * 4.0) + i as f32 * 1.7).sin();
        let tilt = -14.0 * (1.0 - e) + noise(t + i as f32, 4) * 9.0;
        let o = 1.0 - 0.6 * ramp(p, 0.75, 0.25);
        birds.push(envelope_bird(x, y, s, tilt, flap, o));
    }
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.9, 1000.0, 560.0), (c - 0.4, 3.0, 1.35, 720.0, 420.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::exterior(m, t)}
            <g transform={facade_skew()}>
                {street::door(door, &DoorStyle { color: SHOP_GREEN, panels: 4, fanlight: false, knocker: true, letterbox: true }, &street::NIGHT, 1.0, Glow::Warm(0.9), t)}
            </g>
            <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(door.x + 4.0), n(FRONT.ground), n(door.right() - 4.0), n(FRONT.ground), n(door.right() + 70.0), n(FRONT.kerb + 50.0), n(door.x - 60.0), n(FRONT.kerb + 50.0))} fill="#ffd28a" opacity="0.2" />
            {TALLY_YOUTH.draw(place, &pose, t)}
            <g opacity={held}>
                <path d={format!("M{} {} h26 v-18 h-26 Z M{} {} h26 v-18 h-26 Z", n(bundle_at.0 - 14.0), n(bundle_at.1 - 2.0), n(bundle_at.0 - 10.0), n(bundle_at.1 - 8.0))} fill="#f3ecda" stroke={INK} stroke-width="1" />
            </g>
            {birds}
            {shop::exterior_front(m, t)}
        </g>
    </g>)
}

// -------------------------------------------------------------- shot C: the newspapers

const PRICE_RISE: [(f32, f32); 10] = [
    (0.0, 0.08), (0.08, 0.09), (0.16, 0.11), (0.25, 0.15), (0.33, 0.2), (0.4, 0.29), (0.46, 0.42), (0.51, 0.6), (0.55, 0.8), (0.58, 0.95),
];
const PRICE_CRASH: [(f32, f32); 7] = [(0.58, 0.95), (0.6, 0.88), (0.62, 0.66), (0.64, 0.42), (0.66, 0.24), (0.68, 0.14), (0.7, 0.115)];
const PRICE_FLAT: [(f32, f32); 7] = [(0.7, 0.115), (0.73, 0.1), (0.76, 0.108), (0.8, 0.1), (0.86, 0.102), (0.93, 0.1), (1.0, 0.1)];

/// The price line in the box (x, y, w, h): rise and crash and flat drawn to their fractions.
fn price_line(bx: (f32, f32, f32, f32), rise: f32, crash: f32, flat_: f32) -> String {
    let map = |p: &(f32, f32)| (bx.0 + p.0 * bx.2, bx.1 + bx.3 - p.1 * bx.3);
    let mut pts: Vec<(f32, f32)> = partial(&PRICE_RISE.iter().map(map).collect::<Vec<_>>(), rise);
    if rise >= 1.0 {
        pts.extend(partial(&PRICE_CRASH.iter().map(map).collect::<Vec<_>>(), crash).into_iter().skip(1));
        if crash >= 1.0 {
            pts.extend(partial(&PRICE_FLAT.iter().map(map).collect::<Vec<_>>(), flat_).into_iter().skip(1));
        }
    }
    if pts.len() < 2 {
        return String::new();
    }
    polyline(&pts)
}

/// A front page, centred on (0, 0), 640 x 430.
fn newspaper(masthead: &'static str, headline: &'static str, sub: &'static str, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut lines = String::new();
    for col in 0..3 {
        let x = -296.0 + col as f32 * 200.0;
        for row in 0..20 {
            let y = 18.0 + row as f32 * 9.6;
            if col == 1 && (3..10).contains(&row) {
                continue;
            }
            let w = if row % 7 == 6 { rng.range(40.0, 120.0) } else { rng.range(150.0, 186.0) };
            let _ = write!(lines, "M{} {} h{} v3.4 h-{} Z ", n(x), n(y), n(w), n(w));
        }
    }
    svgr!(<g>
        <rect x="-314" y="-209" width="640" height="430" fill="#000000" opacity="0.35" />
        <rect x="-320" y="-215" width="640" height="430" fill="#ece3cd" stroke={INK} stroke-width="2" />
        <rect x="-320" y="-215" width="640" height="430" fill="url(#stipple)" opacity="0.12" />
        <text x="0" y="-150" text-anchor="middle" font-family={BLACKLETTER} font-size="56" fill={INK}>{masthead}</text>
        <path d="M-300 -132 H300 M-300 -126 H300" stroke={INK} stroke-width="1.6" />
        <text x="0" y="-110" text-anchor="middle" font-family={SERIF_SC} font-size="14" letter-spacing="2" fill={INK_SOFT}>"No. 21,407 · Thursday, 21st May, 2048 · Price One Penny"</text>
        <path d="M-300 -100 H300" stroke={INK} stroke-width="1" />
        <text x="0" y="-48" text-anchor="middle" font-family={DISPLAY_SC} font-size="58" letter-spacing="2" fill={INK}>{headline}</text>
        <text x="0" y="-12" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="21" fill={INK_SOFT}>{sub}</text>
        <path d={lines} fill="#7d7564" />
        <rect x="-92" y="46" width="184" height="66" fill="none" stroke={INK} stroke-width="1.5" />
        <path d="M-80 60 L-30 64 L-6 72 L14 100 L40 104 L80 106" stroke={RED_INK} stroke-width="2.5" fill="none" />
        <path d="M80 106 l-10 -4 l2 9 z" fill={RED_INK} />
    </g>)
}

/// A soap bubble with the gilded pellet in it, bursting at `burst` into droplets.
fn bubble(x: f32, y: f32, r: f32, t: f32, burst: f32) -> Svgr<'static> {
    if burst <= 0.0 {
        let wob = (t * 3.0).sin() * 3.0;
        return svgr!(<g>
            <ellipse cx={x} cy={y} rx={r + wob} ry={r - wob} fill="#e8f4ff" fill-opacity="0.12" stroke="#b9d9ff" stroke-width="3" />
            <path d={format!("M{} {} A{} {} 0 0 1 {} {}", n(x - r * 0.7), n(y - r * 0.2), n(r), n(r), n(x - r * 0.1), n(y - r * 0.75))} stroke="#ffffff" stroke-width="6" fill="none" opacity="0.6" stroke-linecap="round" />
            <path d={format!("M{} {} A{} {} 0 0 0 {} {}", n(x + r * 0.9), n(y + r * 0.1), n(r), n(r), n(x + r * 0.2), n(y + r * 0.9))} stroke="#e6b6ff" stroke-width="4" fill="none" opacity="0.5" />
            <ellipse cx={x + 8.0} cy={y + 10.0} rx="28" ry="10" fill={GOLD} stroke={INK} stroke-width="1.5" />
            <ellipse cx={x + 8.0} cy={y + 6.0} rx="28" ry="9" fill="#f0c75a" stroke={INK} stroke-width="1.5" />
            <text x={x} y={y - r * 0.35} text-anchor="middle" font-family={SERIF_SC} font-size="18" fill="#7a5a1a" opacity="0.8">"Glisterium"</text>
        </g>);
    }
    let mut drops = String::new();
    for k in 0..18 {
        let a = k as f32 / 18.0 * 2.0 * PI;
        let d = r * (1.0 + 1.6 * burst);
        let (px, py) = (x + a.cos() * d, y + a.sin() * d + 120.0 * burst * burst);
        let s = 4.0 * (1.0 - burst);
        let _ = write!(drops, "M{} {} m-{s:.1} 0 a{s:.1} {s:.1} 0 1 0 {:.1} 0 a{s:.1} {s:.1} 0 1 0 -{:.1} 0 ", n(px), n(py), s * 2.0, s * 2.0);
    }
    svgr!(<g>
        <path d={drops} fill="#cfe6ff" opacity={1.0 - burst} />
        <ellipse cx={x + 8.0} cy={y + 8.0 + 400.0 * burst * burst} rx="28" ry="9" fill="#8f908c" stroke={INK} stroke-width="1.5" opacity={1.0 - ramp(burst, 0.6, 0.4)} />
    </g>)
}

/// Shot C: the news comes down. A newsboy cries it under the exchange's price board, the
/// papers land one on another, and the bubble with the gilded pellet in it bursts.
fn newspapers(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let crash = ease_in(progress(t, b1 - 0.4, 2.4));
    let price = 1240.0 * (1.0 - 0.9 * crash);
    let board_box = (300.0, 150.0, 1100.0, 330.0);
    let line = price_line(board_box, 1.0, crash, 0.0);
    let papers: [(f32, f32, f32, f32, &'static str, &'static str, &'static str, u64); 3] = [
        (b1 - 0.5, 640.0, 470.0, -8.0, "The London Lattice", "Glisterium Fails Assay", "The young assayer's ledger: the resistance never reached nothing", 1),
        (b1 + 0.35, 1130.0, 530.0, 7.0, "The Evening Crucible", "Bubble Bursts", "Half the city holds paper now worth less than the paper", 2),
        (b1 + 1.1, 900.0, 640.0, -3.0, "The Daily Assay", "Shares in Freefall", "Mr. Glister is not at home to callers", 3),
    ];
    let mut drawn = Vec::new();
    for (start, x, y, angle, masthead, headline, sub, seed) in papers {
        let p = ease_out(progress(t, start, 0.85));
        if p <= 0.0 {
            continue;
        }
        let settle = (1.0 - ramp(t, start + 0.85, 0.4)) * ((t - start) * 18.0).sin() * 0.02 * f32::from(p >= 1.0);
        let spin = angle + (1.0 - p) * 600.0;
        let s = (0.05 + 0.95 * p) * (1.0 + settle) * 0.72;
        drawn.push(svgr!(<g transform={format!("translate({} {}) rotate({}) scale({:.3})", n(x), n(y), n(spin), s)}>
            {newspaper(masthead, headline, sub, seed)}
        </g>));
    }
    // the newsboy, crying the news
    let boy = people::child(5);
    let bp = Place::new(220.0, 800.0, 3.4);
    let mut bpose = rig::stand();
    bpose.head = -16.0;
    bpose.mouth = 0.5 + 0.4 * (t * 7.0).sin().abs();
    bpose.brow = 0.6;
    bpose.near_arm = Arm { shoulder: 150.0 + 6.0 * (t * 5.0).sin(), elbow: 14.0, wrist: 0.0, hand: Hand::Grip };
    bpose.far_arm = Arm { shoulder: 20.0, elbow: 60.0, wrist: 0.0, hand: Hand::Grip };
    let bpose = rig::alive(bpose, t, 9);
    let held = boy.hand_at(bp, &bpose, true);
    let satchel_hand = boy.hand_at(bp, &bpose, false);
    let burst = progress(t, b1 + 1.95, 0.6);
    let bubble_at = (1260.0 + (t * 0.8).sin() * 20.0, 300.0 - (t - b1 + 1.0) * 14.0);
    let arrows: String = (0..3).map(|i| format!("M{} 118 l16 0 l-8 18 Z ", 1330 + i * 26)).collect();
    let arrows_on = ramp(crash, 0.05, 0.1);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2620" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#bricks)" opacity="0.25" />
        // the exchange's price board
        <rect x="240" y="40" width="1220" height="500" fill="#16201b" stroke="#5a4128" stroke-width="16" />
        <rect x="240" y="40" width="1220" height="500" fill="url(#hatch-h)" opacity="0.15" />
        <path d="M300 480 H1400 M300 150 V480" stroke="#c9cfc4" stroke-width="2" opacity="0.6" />
        <path d={line} stroke="#f1efe6" stroke-width="4" fill="none" stroke-linejoin="round" opacity="0.9" />
        <text x="300" y="110" font-family={MONO} font-size="30" fill="#f1efe6" opacity="0.85">{format!("GLISTERIUM  Q.G.&CO.  £{:.0}", price)}</text>
        <path d={arrows} fill="#e0533e" opacity={0.9 * arrows_on} />
        {bubble(bubble_at.0, bubble_at.1, 74.0, t, burst)}
        {drawn}
        {boy.draw(bp, &bpose, t)}
        <g transform={format!("translate({} {}) rotate(-8) scale(0.34)", n(held.0 + 14.0), n(held.1 - 86.0))}>
            {newspaper("The London Lattice", "Glisterium Fails Assay", "", 1)}
        </g>
        <path d={format!("M{} {} l-30 60 l70 10 l20 -60 Z", n(satchel_hand.0 - 10.0), n(satchel_hand.1 - 6.0))} fill="#7a5a3a" stroke={INK} stroke-width="2" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.6" />
    </g>)
}

// ------------------------------------------------------- shot D: a stone through the glass

/// Shot D: the workshop by day. A stone comes through the window behind Tally; the glass
/// stars and falls in shards on the bench, and he flinches from it.
fn stone(t: f32, a: &Art) -> Svgr<'static> {
    let b2 = a.beat(2);
    let hit = b2 + 2.3;
    let m = Interior::Daylight;
    let w = WORKSHOP.window;
    let pane = (w.x + w.w * 0.78, w.y + w.h * 0.3);
    let broken = t >= hit;
    let shake = if broken { (1.0 - ramp(t, hit, 0.45)) * 8.0 * ((t - hit) * 60.0).sin() } else { 0.0 };
    // Tally at the bench under the window, writing; he flinches and turns
    let flinch = ease_out(progress(t, hit + 0.05, 0.3)) * (1.0 - 0.6 * ramp(t, hit + 1.2, 0.8));
    let place = Place::new(770.0, WORKSHOP.floor, 2.22);
    let mut pose = rig::write(t);
    pose.lean = lerp(20.0, 30.0, flinch);
    pose.head = lerp(20.0, 30.0, flinch) - 30.0 * ramp(t, hit + 0.8, 0.6) * (1.0 - flinch * 0.5);
    pose.look = lerp(-0.8, 0.0, ramp(t, hit + 0.8, 0.6));
    pose.brow = lerp(0.0, 0.8, flinch);
    pose.blink = 0.8 * flinch * (1.0 - ramp(t, hit + 0.6, 0.3));
    pose.mouth = 0.4 * flinch;
    pose.near_arm = blend(&pose, &{
        let mut p = pose;
        p.near_arm = Arm { shoulder: 150.0, elbow: 60.0, wrist: 10.0, hand: Hand::Open };
        p
    }, flinch).near_arm;
    let pose = rig::alive(pose, t, 3);
    // the stone, in flight and then on the bench
    let flight = progress(t, hit, 0.35);
    let rock_at = if !broken {
        None
    } else if flight < 1.0 {
        Some((lerp(pane.0, 820.0, flight), lerp(pane.1, WORKSHOP.bench.y - 14.0, flight) - 60.0 * (flight * PI).sin(), 1.0 + 0.8 * flight))
    } else {
        let bounce = (1.0 - ramp(t, hit + 0.35, 0.4)) * ((t - hit) * 20.0).sin().abs() * 8.0;
        Some((820.0 + 20.0 * ramp(t, hit + 0.35, 0.4), WORKSHOP.bench.y - 14.0 - bounce, 1.8))
    };
    let rock = rock_at.map_or_else(Svgr::default, |(x, y, s)| {
        svgr!(<g transform={format!("translate({} {}) scale({:.2})", n(x), n(y), s)}>
            <path d="M-12 -2 L-6 -10 L6 -11 L13 -3 L10 7 L-4 9 L-12 5 Z" fill="#6d6a64" stroke={INK} stroke-width="1.5" />
            <path d="M-6 -6 L2 -7" stroke="#a9a59c" stroke-width="1.5" />
        </g>)
    });
    // the broken pane: a hole and its cracks, and shards falling in
    let glass = if broken {
        let mut cracks = String::new();
        for k in 0..9 {
            let ang = k as f32 * 40.0 + 13.0;
            let r = 30.0 + (k % 3) as f32 * 18.0;
            let (ca, sa) = (ang.to_radians().cos(), ang.to_radians().sin());
            let _ = write!(cracks, "M{} {} L{} {} L{} {} ", n(pane.0 + ca * 8.0), n(pane.1 + sa * 8.0), n(pane.0 + ca * r * 0.6 + sa * 4.0), n(pane.1 + sa * r * 0.6 - ca * 4.0), n(pane.0 + ca * r), n(pane.1 + sa * r));
        }
        let mut shards = String::new();
        let mut rng = Rng::new(881);
        for _ in 0..12 {
            let dx = rng.range(-60.0, 120.0);
            let speed = rng.range(0.6, 1.2);
            let age = ((t - hit) * speed).min(1.0);
            let x = pane.0 + dx * age;
            let y = pane.1 + (WORKSHOP.bench.y - 6.0 - pane.1) * age * age;
            let s = rng.range(3.0, 7.0);
            let _ = write!(shards, "M{} {} l{} {} l{} {} Z ", n(x), n(y), n(s), n(s * 0.4), n(-s * 0.6), n(s));
        }
        svgr!(<g>
            <path d={format!("M{} {} l14 -6 l10 10 l-4 14 l-16 4 l-10 -12 Z", n(pane.0 - 8.0), n(pane.1 - 6.0))} fill="#1a2430" stroke="#e8f0f6" stroke-width="1.2" />
            <path d={cracks} stroke="#f2f8fc" stroke-width="1.6" fill="none" opacity="0.9" />
            <path d={shards} fill="#dcefff" stroke="#8fb0c8" stroke-width="0.8" opacity="0.9" />
        </g>)
    } else {
        Svgr::default()
    };
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.55, 560.0, 330.0), (b2, 3.0, 1.7, 560.0, 340.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2016" />
        <g transform={format!("translate({} {})", n(shake), n(shake * 0.4))}>
            <g transform={view(z, cx, cy)}>
                {shop::interior_back(m, t)}
                {glass}
                {TALLY_YOUTH.draw(place, &pose, t)}
                {shop::interior_front(m, t)}
                {rock}
                {shop::interior_light(m, t)}
            </g>
        </g>
    </g>)
}

// ------------------------------------------------------- shot E: through the letterbox

/// A letter through the letterbox; some carry worse words.
fn letter(x: f32, y: f32, angle: f32, i: u64) -> Svgr<'static> {
    let words = match i {
        1 => "SHAME",
        3 => "you RUINED us",
        5 => "LIAR",
        _ => "",
    };
    let scrawl = if i % 3 == 2 {
        svgr!(<path d="M-22 -4 q6 -6 12 0 t12 0 t12 0 M-18 6 q5 -5 10 0 t10 0" stroke={RED_INK} stroke-width="1.6" fill="none" />)
    } else {
        Svgr::default()
    };
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <rect x="-46" y="-28" width="92" height="56" fill="#ece4d0" stroke={INK} stroke-width="1.6" />
        <path d="M-46 -28 L0 4 L46 -28" fill="none" stroke={INK} stroke-width="1" opacity="0.6" />
        {scrawl}
        <text x="0" y="18" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="17" fill={RED_INK}>{words}</text>
    </g>)
}

/// Shot E: inside the shop door, letters come through the letterbox one after another and fall
/// on the mat, and some of them say worse things.
fn letterbox(t: f32, a: &Art) -> Svgr<'static> {
    let c2 = cue(a, 2, 1);
    let slot = (810.0, 300.0);
    let mut panels = String::new();
    for (x, y, w, h) in [(560.0, 60.0, 220.0, 190.0), (840.0, 60.0, 220.0, 190.0), (560.0, 360.0, 220.0, 330.0), (840.0, 360.0, 220.0, 330.0)] {
        let _ = write!(panels, "M{} {} h{} v{} h-{} Z ", n(x), n(y), n(w), n(h), n(w));
    }
    let mut letters = Vec::new();
    let mut flap = 0.0f32;
    for i in 0..7u64 {
        let t0 = c2 - 0.3 + i as f32 * 0.36;
        let u = t - t0;
        if u <= 0.0 {
            continue;
        }
        flap = flap.max(1.0 - ramp(u, 0.25, 0.2));
        let mut rng = Rng::new(870 + i);
        let land = (rng.range(640.0, 980.0), rng.range(690.0, 740.0));
        let spin = rng.range(-30.0, 30.0);
        let (x, y, ang) = if u < 0.25 {
            (slot.0, slot.1 + 10.0 + u * 120.0, 0.0)
        } else {
            let f = ((u - 0.25) / 0.5).min(1.0);
            (lerp(slot.0, land.0, f), lerp(slot.1 + 40.0, land.1, f * f), spin * f + 20.0 * (f * PI).sin())
        };
        letters.push(letter(x, y, ang, i));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#4a3a2a" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-v)" opacity="0.15" />
        // the door, its frame and furniture
        <rect x="500" y="-20" width="620" height="760" fill="#1a2a22" stroke={INK} stroke-width="3" />
        <rect x="520" y="-20" width="580" height="740" fill={SHOP_GREEN} stroke={INK} stroke-width="2" />
        <path d={panels.clone()} fill="#2c4538" stroke={INK} stroke-width="2" />
        <path d={panels} fill="none" stroke="#5a7a66" stroke-width="2" opacity="0.4" transform="translate(-3 -3)" />
        <rect x="520" y="-20" width="580" height="740" fill="url(#hatch-1)" opacity="0.15" />
        <rect x={slot.0 - 70.0} y={slot.1 - 14.0} width="140" height="32" rx="4" fill="#b98e33" stroke={INK} stroke-width="2" />
        <rect x={slot.0 - 56.0} y={slot.1 - 4.0} width="112" height="12" fill="#120c08" />
        <path d={format!("M{} {} h112 v{} h-112 Z", n(slot.0 - 56.0), n(slot.1 - 4.0), n(12.0 * (1.0 - flap) + 2.0))} fill="#c9a24a" stroke={INK} stroke-width="1" />
        <circle cx="1040" cy="380" r="12" fill="#d1a645" stroke={INK} stroke-width="1.5" />
        <rect x="1030" y="400" width="20" height="40" fill="#b98e33" stroke={INK} stroke-width="1.5" />
        // the floor and the mat
        <rect x="-10" y="720" width="1640" height="90" fill="#5a3e26" stroke={INK} stroke-width="2" />
        <path d="M-10 750 H1630 M-10 780 H1630" stroke="#3a2818" stroke-width="2" />
        <path d="M560 700 L1060 700 L1100 770 L520 770 Z" fill="#8a6a3a" stroke={INK} stroke-width="2" />
        <path d="M560 700 L1060 700 L1100 770 L520 770 Z" fill="url(#hatch-v)" opacity="0.4" />
        <circle cx="1300" cy="120" r="520" fill="url(#glow-white)" opacity="0.18" />
        {letters}
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.7" />
    </g>)
}

// ------------------------------------------------------------ shot F: Selenium goes away

/// Shot F: Lime Street in the evening. Selenium walks away along the pavement and does not
/// look back; Tally stands in the door; the leaves come down; a pane of the bow window is
/// starred where the stone went through.
fn goodbye(t: f32, a: &Art) -> Svgr<'static> {
    let c2 = cue(a, 2, 1);
    let m = Exterior::Glister2048;
    let walk = progress(t, c2 + 2.0, 4.6);
    let scale = 0.9;
    let x = lerp(FRONT.door.x - 40.0, 330.0, walk);
    let sp = Place::new(x, FRONT.ground + 6.0, scale).flip(true);
    let mut spose = rig::walk((FRONT.door.x - 40.0 - x) / (70.0 * scale) * PI, 0.75);
    spose.head = 4.0;
    spose.look = -0.2;
    spose.brow = -0.3;
    let spose = rig::alive(spose, t, 31);
    let tp = Place::new(FRONT.threshold.0 + 4.0, FRONT.ground + 2.0, 0.92).flip(true);
    let mut tpose = rig::stand();
    tpose.head = 10.0 + 6.0 * ramp(t, c2 + 4.6, 1.4);
    tpose.look = -0.2;
    tpose.brow = 0.5;
    tpose.near_arm = Arm { shoulder: 20.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    tpose.far_arm = Arm { shoulder: 70.0, elbow: 70.0, wrist: 0.0, hand: Hand::Open };
    let tpose = rig::alive(tpose, t, 3);
    // leaves blowing down the street
    let leaves_on = ramp(t, c2 + 2.4, 1.0);
    let mut leaves = String::new();
    let mut leaves2 = String::new();
    let mut rng = Rng::new(880);
    for i in 0..44 {
        let x0 = rng.range(-200.0, 1700.0);
        let speed = rng.range(30.0, 70.0);
        let fall = rng.range(28.0, 60.0);
        let ph = rng.f() * 10.0;
        let age = t + ph * 3.0;
        let x = (x0 - age * speed).rem_euclid(1900.0) - 140.0;
        let y = (rng.range(-80.0, 760.0) + age * fall).rem_euclid(880.0) - 80.0;
        let rot = age * rng.range(60.0, 200.0);
        let (s, c) = (rot.to_radians().sin(), rot.to_radians().cos());
        let w = 13.0 * c.abs().max(0.25);
        let d = format!("M{} {} q{} {} {} {} q{} {} {} {} Z ", n(x - w * c), n(y - w * s), n(w * c + 7.0 * s), n(w * s - 7.0 * c), n(2.0 * w * c), n(2.0 * w * s), n(-w * c - 7.0 * s), n(-w * s + 7.0 * c), n(-2.0 * w * c), n(-2.0 * w * s));
        if i % 2 == 0 {
            leaves.push_str(&d);
        } else {
            leaves2.push_str(&d);
        }
    }
    let star = {
        let (px, py) = (FRONT.bow_window.x + 60.0, FRONT.bow_window.y + 52.0);
        let mut d = format!("M{} {} l8 -4 l6 8 l-6 8 l-9 -3 Z ", n(px - 4.0), n(py - 2.0));
        for k in 0..8 {
            let ang = (k as f32 * 45.0 + 10.0).to_radians();
            let r = 18.0 + (k % 3) as f32 * 8.0;
            let _ = write!(d, "M{} {} L{} {} ", n(px + ang.cos() * 6.0), n(py + ang.sin() * 6.0), n(px + ang.cos() * r), n(py + ang.sin() * r));
        }
        d
    };
    let door = FRONT.door;
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.75, 900.0, 530.0), (c2 + 2.0, 4.6, 1.7, 640.0, 530.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3a2418" />
        <g transform={view(z, cx, cy)}>
            {shop::exterior(m, t)}
            <g transform={facade_skew()}>
                {street::door(door, &DoorStyle { color: SHOP_GREEN, panels: 4, fanlight: false, knocker: true, letterbox: true }, &street::SUNSET, 1.0, Glow::Warm(0.4), t)}
            </g>
            <path d={star} stroke="#f2f8fc" stroke-width="1.6" fill="#1a2430" fill-opacity="0.5" />
            {TALLY_YOUTH.draw(tp, &tpose, t)}
            <ellipse cx={x} cy={FRONT.ground + 7.0} rx="22" ry="3.5" fill="#000000" opacity="0.35" />
            {SELENIUM_YOUNG.draw(sp, &spose, t)}
            {shop::exterior_front(m, t)}
            <g opacity={leaves_on}>
                <path d={leaves} fill="#b5652c" stroke={INK} stroke-width="0.8" />
                <path d={leaves2} fill="#c9a03a" stroke={INK} stroke-width="0.8" />
            </g>
        </g>
    </g>)
}

// ---------------------------------------------------------------- shot G: no further

/// Shot G: the price in the Daily Assay's columns stops falling and runs level; Tally's hand
/// rules a firm line beneath it: and went no further.
fn chart(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let flat_ = ease_out(progress(t, b3 + 0.2, 2.6));
    let rule = ease_in_out(progress(t, b3 + 2.3, 1.3));
    let bx = (330.0, 170.0, 1000.0, 470.0);
    let line = price_line(bx, 1.0, 1.0, flat_);
    let level_y = bx.1 + bx.3 - 0.1 * bx.3;
    let (rx0, rx1) = (bx.0 + 0.68 * bx.2, bx.0 + bx.2 + 40.0);
    let pencil_x = lerp(rx0, rx1, rule);
    let rule_y = level_y + 22.0;
    let mut columns = String::new();
    let mut rng = Rng::new(890);
    for col in 0..2 {
        let x = 60.0 + col as f32 * 140.0;
        for row in 0..60 {
            let y = 60.0 + row as f32 * 11.5;
            let w = rng.range(90.0, 126.0);
            let _ = write!(columns, "M{} {} h{} v3.6 h-{} Z ", n(x), n(y), n(w), n(w));
        }
    }
    for row in 0..60 {
        let y = 60.0 + row as f32 * 11.5;
        let w = rng.range(160.0, 220.0);
        let _ = write!(columns, "M1380 {} h{} v3.6 h-{} Z ", n(y), n(w), n(w));
    }
    // Tally's arm, close, from the lower right: pencil along a ruler
    let arm = Arm { shoulder: 78.0, elbow: 8.0, wrist: -24.0, hand: Hand::Grip };
    let k = 4.6;
    let b = &TALLY_YOUTH.build;
    let d = |deg: f32| (deg.to_radians().sin(), deg.to_radians().cos());
    let (e, f, g) = (d(arm.shoulder), d(arm.shoulder + arm.elbow), d(arm.shoulder + arm.elbow + arm.wrist));
    let reach_fig = (e.0 * b.upper_arm + f.0 * (b.forearm + 0.5) + g.0 * b.hand * 0.55, e.1 * b.upper_arm + f.1 * (b.forearm + 0.5) + g.1 * b.hand * 0.55);
    let grip = (pencil_x + 22.0, rule_y - 40.0);
    let shoulder = (grip.0 + reach_fig.0 * k, grip.1 - reach_fig.1 * k);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3a2a1c" />
        <rect x="20" y="20" width="1580" height="760" fill="#e9e1cc" stroke={INK} stroke-width="2" />
        <rect x="20" y="20" width="1580" height="760" fill="url(#stipple)" opacity="0.12" />
        <text x="810" y="66" text-anchor="middle" font-family={BLACKLETTER} font-size="40" fill={INK}>"The Daily Assay"</text>
        <text x="810" y="100" text-anchor="middle" font-family={SERIF_SC} font-size="20" letter-spacing="3" fill={INK_SOFT}>"The Exchange · Glisterium, the week’s close"</text>
        <path d={columns} fill="#857c69" />
        <rect x={bx.0 - 20.0} y={bx.1 - 30.0} width={bx.2 + 80.0} height={bx.3 + 80.0} fill="#efe8d6" stroke={INK} stroke-width="1.5" />
        <path d={format!("M{} {} V{} H{}", n(bx.0), n(bx.1), n(bx.1 + bx.3), n(bx.0 + bx.2))} stroke={INK} stroke-width="2.5" fill="none" />
        <path d={line} stroke={RED_INK} stroke-width="5" fill="none" stroke-linejoin="round" />
        <text x={bx.0 + 10.0} y={bx.1 + 10.0} font-family={SERIF} font-style="italic" font-size="20" fill={INK_SOFT}>"£1,240"</text>
        <text x={bx.0 + bx.2 - 10.0} y={level_y - 16.0} text-anchor="end" font-family={SERIF} font-style="italic" font-size="20" fill={INK_SOFT}>"£124"</text>
        // the ruler and the pencilled line
        <g opacity={ramp(t, b3 + 1.6, 0.6)}>
            <rect x={rx0 - 40.0} y={rule_y + 4.0} width={rx1 - rx0 + 120.0} height="30" fill="#d8c08a" stroke={INK} stroke-width="1.5" />
            <path d={(0..30).map(|i| format!("M{} {} v{} ", n(rx0 - 30.0 + i as f32 * 14.0), n(rule_y + 4.0), if i % 5 == 0 { 12 } else { 7 })).collect::<String>()} stroke={INK} stroke-width="1" />
            <path d={format!("M{} {} H{}", n(rx0), n(rule_y), n(pencil_x))} stroke="#2a2a2a" stroke-width="4" stroke-linecap="round" />
            <text x={rx0} y={rule_y + 64.0} font-family={SCRIPT} font-size="40" fill="#2a2a2a" opacity={ramp(t, b3 + 3.3, 0.6)}>"and went no further"</text>
        </g>
        <g opacity={ramp(t, b3 + 1.6, 0.6)} transform={format!("translate({} {}) scale(-{} {})", n(shoulder.0), n(shoulder.1), k, k)}>
            {wear::arm(&TALLY_YOUTH.build, &TALLY_YOUTH.outfit, &arm, TALLY_YOUTH.face.skin, false)}
        </g>
        <g opacity={ramp(t, b3 + 1.6, 0.6)}>
            <path d={format!("M{} {} l40 -70", n(pencil_x), n(rule_y))} stroke="#c9a03a" stroke-width="8" stroke-linecap="round" />
            <path d={format!("M{} {} l4 -8", n(pencil_x), n(rule_y))} stroke="#2a2a2a" stroke-width="5" stroke-linecap="round" />
        </g>
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.5" />
    </g>)
}

// ------------------------------------------------------------- shot H: snow on Lime Street

/// Shot H: winter. Snow coming down over Lime Street and one candle upstairs, where Mr. Thrum
/// lies; we go up to his window.
fn snow(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let m = Exterior::Winter2048;
    let up = FRONT.upstairs[1];
    let th = thrum_abed();
    let mut tp = rig::sit();
    tp.lean = -40.0;
    tp.head = -6.0;
    tp.blink = 0.7;
    let tp = rig::alive(tp, t, 5);
    let th_place = Place::new(up.x + 40.0, up.bottom() - 2.0, 0.66);
    let rot = format!("rotate(1.1 {} {})", n(up.cx()), n(up.cy()));
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.0, 810.0, 396.0), (b4 - 0.6, 6.5, 2.3, up.cx(), up.cy() + 20.0)]);
    let mut flakes = String::new();
    let mut rng = Rng::new(990);
    for _ in 0..90 {
        let x0 = rng.range(-20.0, 1640.0);
        let speed = rng.range(40.0, 90.0);
        let r = rng.range(2.0, 5.0);
        let y = (rng.f() * 820.0 + t * speed).rem_euclid(840.0) - 20.0;
        let x = x0 + (t * 0.9 + x0).sin() * 14.0;
        let _ = write!(flakes, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
    }
    svgr!(<g>
        <defs>
            {flat("ch08-warm", "#3a1e0c")}
            <clipPath id="ch08-up"><rect x={up.x + 6.0} y={up.y + 6.0} width={up.w - 12.0} height={up.h - 10.0} transform={rot.clone()} /></clipPath>
        </defs>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::exterior(m, t)}
            <g clip-path="url(#ch08-up)">
                <g transform={rot} filter="url(#ch08-warm)" opacity="0.72">{th.draw(th_place, &tp, t)}</g>
            </g>
            {shop::exterior_front(m, t)}
        </g>
        <path d={flakes} fill="#f4f8fc" opacity="0.85" />
    </g>)
}

// ------------------------------------------------------------- shot I: the candle goes out

/// The bed: headboard, pillows, frame; the quilt is drawn separately over the sleeper.
fn bed_back() -> Svgr<'static> {
    svgr!(<g>
        <rect x="120" y="250" width="22" height="510" fill="#3a2414" stroke={INK} stroke-width="2" />
        <rect x="196" y="300" width="18" height="460" fill="#3a2414" stroke={INK} stroke-width="2" />
        <circle cx="131" cy="244" r="14" fill="#4a2e18" stroke={INK} stroke-width="2" />
        <path d="M142 330 Q168 300 196 330 L196 560 L142 560 Z" fill="#4a2e18" stroke={INK} stroke-width="2" />
        <path d="M150 350 Q168 330 188 350 L188 540 L150 540 Z" fill="none" stroke="#2a180c" stroke-width="2" />
        <rect x="140" y="560" width="1010" height="36" fill="#e9e1cf" stroke={INK} stroke-width="2" />
        <path d="M190 548 C150 520 170 470 230 470 L372 470 C420 470 430 530 392 552 Z" fill="#f1ebdc" stroke={INK} stroke-width="2" />
        <path d="M200 492 C170 450 200 410 250 412 L350 414 C396 416 404 470 368 492 Z" fill="#f6f1e6" stroke={INK} stroke-width="2" />
        <path d="M232 440 q40 10 90 0 M216 520 q60 12 140 0" stroke="#c9bfa9" stroke-width="2" fill="none" />
    </g>)
}

/// The quilt over the sleeper's legs, and the bed's foot and frame in front.
fn bed_front() -> Svgr<'static> {
    let mut quilting = String::new();
    for k in 0..9 {
        let x = 470.0 + k as f32 * 70.0;
        let _ = write!(quilting, "M{} 544 Q{} 590 {} 640 ", n(x), n(x + 10.0), n(x + 4.0));
    }
    svgr!(<g>
        <path d="M400 560 C430 520 520 528 580 540 C700 552 900 540 1110 546 L1130 660 L400 660 Z" fill="#7a3a34" stroke={INK} stroke-width="2.5" />
        <path d={quilting} stroke="#4a1e1a" stroke-width="2" fill="none" opacity="0.6" />
        <path d="M400 560 C430 520 520 528 580 540 C700 552 900 540 1110 546 L1130 660 L400 660 Z" fill="url(#hatch-1)" opacity="0.2" />
        <rect x="130" y="640" width="1030" height="70" fill="#4a2e18" stroke={INK} stroke-width="2.5" />
        <path d="M150 660 H1140 M150 690 H1140" stroke="#2a180c" stroke-width="2" />
        <rect x="1120" y="420" width="24" height="340" fill="#3a2414" stroke={INK} stroke-width="2" />
        <circle cx="1132" cy="414" r="14" fill="#4a2e18" stroke={INK} stroke-width="2" />
        <rect x="140" y="700" width="20" height="62" fill="#3a2414" stroke={INK} stroke-width="2" />
        <rect x="1120" y="700" width="20" height="62" fill="#3a2414" stroke={INK} stroke-width="2" />
    </g>)
}

/// The Ledger closed, seen from the side, centred at (x, y), tilted by `angle`.
fn closed_ledger(x: f32, y: f32, angle: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <rect x="-62" y="-16" width="124" height="32" rx="3" fill={LEDGER_RED} stroke={INK} stroke-width="2" />
        <rect x="-56" y="-11" width="112" height="22" fill="#efe3c8" stroke={INK} stroke-width="1" />
        <path d="M-56 -5 H56 M-56 0 H56 M-56 5 H56" stroke="#c9b78f" stroke-width="1" />
        <rect x="-62" y="-16" width="14" height="32" fill="#5a2018" stroke={INK} stroke-width="1.5" />
        <path d="M-58 -10 h6 M-58 10 h6" stroke={GOLD} stroke-width="2" />
    </g>)
}

/// Shot I: by candlelight Mr. Thrum, in his nightcap and propped on his pillows, presses the
/// Ledger into Tally's hands and speaks; then the candle goes out.
fn deathbed(t: f32, a: &Art) -> Svgr<'static> {
    let c1 = cue(a, 4, 1);
    let end = a.beat_end(4);
    let lift = ease_in_out(progress(t, c1 - 1.4, 1.5));
    let give = ease_in_out(progress(t, c1 + 0.4, 1.4));
    let drop = ease_in_out(progress(t, c1 + 2.0, 1.2));
    let out = ease_in(progress(t, end + 0.3, 0.5));
    let dark = ramp(t, end + 0.3, 0.9);
    let gone = ramp(t, end + 0.1, 1.2);
    // the Ledger: on his breast, lifted, and given across the bed
    let rest = (452.0, 520.0);
    let raised = (500.0, 478.0);
    let given = (610.0, 470.0);
    let at_tally = (640.0, 486.0);
    let mut lp = (lerp(rest.0, raised.0, lift), lerp(rest.1, raised.1, lift));
    lp = (lerp(lp.0, given.0, give), lerp(lp.1, given.1, give));
    lp = (lerp(lp.0, at_tally.0, ramp(t, c1 + 2.2, 1.0)), lerp(lp.1, at_tally.1, ramp(t, c1 + 2.2, 1.0)));
    let langle = lerp(-30.0, -8.0, lift) + 8.0 * give;
    // Mr. Thrum, propped up
    let th = thrum_abed();
    let tplace = Place::new(440.0, 560.0, 2.2);
    let mut tp = rig::sit();
    tp.lean = -46.0 + 8.0 * lift * (1.0 - drop) - 6.0 * gone;
    tp.head = 18.0 + 8.0 * gone;
    tp.look = -0.1;
    tp.blink = (0.35 + 0.65 * gone).min(1.0);
    tp.smile = 0.35 * ramp(t, c1 + 1.0, 1.0) * (1.0 - gone);
    tp.mouth = talk(t, c1 + 1.9, end - 0.1, 41) * 0.45;
    let give_hand = |near: bool, dy: f32| {
        let k = (1.0 - drop).max(0.0);
        let target = (lp.0 - 30.0 + if near { 0.0 } else { -10.0 }, lp.1 + dy);
        let rest_h = (480.0, 548.0);
        (lerp(rest_h.0, target.0, k), lerp(rest_h.1, target.1, k))
    };
    tp.near_arm = th.reach(tplace, &tp, true, give_hand(true, 6.0));
    tp.near_arm.hand = if drop < 0.5 { Hand::Grip } else { Hand::Relaxed };
    tp.far_arm = th.reach(tplace, &tp, false, give_hand(false, -6.0));
    tp.far_arm.hand = Hand::Grip;
    let tp = rig::alive(tp, t, 5);
    // Tally, on a chair at the far side of the bed, leaning to him
    let yplace = Place::new(766.0, 560.0, 2.2).flip(true);
    let mut yp = rig::sit();
    yp.lean = 26.0 - 8.0 * ramp(t, c1 + 2.4, 1.0) + 10.0 * gone;
    yp.head = 10.0 + 18.0 * gone;
    yp.look = -0.2;
    yp.brow = 0.6;
    yp.mouth = 0.0;
    let take = ramp(t, c1 + 0.6, 1.0);
    let held_a = (lp.0 + 26.0, lp.1 + 8.0);
    let held_b = (lp.0 + 36.0, lp.1 - 8.0);
    let idle_a = (700.0, 532.0);
    let idle_b = (690.0, 524.0);
    yp.near_arm = TALLY_YOUTH.reach(yplace, &yp, true, (lerp(idle_a.0, held_a.0, take), lerp(idle_a.1, held_a.1, take)));
    yp.near_arm.hand = Hand::Grip;
    yp.far_arm = TALLY_YOUTH.reach(yplace, &yp, false, (lerp(idle_b.0, held_b.0, take), lerp(idle_b.1, held_b.1, take)));
    yp.far_arm.hand = Hand::Grip;
    let yp = rig::alive(yp, t, 3);
    let flame_k = 1.0 - out;
    let candle_at = (118.0, 470.0);
    let flick = 0.9 + 0.1 * noise(t * 8.0, 2);
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.25, 520.0, 450.0), (c1, 5.0, 1.45, 520.0, 450.0)]);
    let mut snowflakes = String::new();
    let mut rng = Rng::new(991);
    for _ in 0..26 {
        let x = rng.range(900.0, 1100.0);
        let y = (rng.f() * 260.0 + t * rng.range(20.0, 40.0)).rem_euclid(260.0) + 150.0;
        let _ = write!(snowflakes, "M{} {} m-2 0 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 ", n(x + (t + x).sin() * 6.0), n(y));
    }
    svgr!(<g>
        <defs>
            <clipPath id="ch08-win"><rect x="900" y="150" width="200" height="260" /></clipPath>
        </defs>
        <rect x="-10" y="-10" width="1640" height="812" fill="#120c08" />
        <g transform={view(z, cx, cy)}>
            // the room: papered walls, the window on the snow, a picture
            <rect x="-10" y="-10" width="1640" height="812" fill="#3e3a2a" />
            <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-v)" opacity="0.25" />
            <rect x="-10" y="600" width="1640" height="212" fill="#3a2616" />
            <path d="M-10 640 H1630 M-10 690 H1630 M-10 740 H1630" stroke="#24170c" stroke-width="2" />
            <rect x="880" y="130" width="240" height="300" fill="#2a1c12" stroke={INK} stroke-width="3" />
            <g clip-path="url(#ch08-win)">
                <rect x="900" y="150" width="200" height="260" fill="#1d2a3c" />
                <path d="M900 350 L960 330 L1000 344 L1060 322 L1100 336 L1100 410 L900 410 Z" fill="#c9d4de" opacity="0.6" />
                <path d={snowflakes} fill="#f4f8fc" />
            </g>
            <path d="M1000 150 V410 M900 280 H1100" stroke="#2a1c12" stroke-width="8" />
            <rect x="870" y="424" width="260" height="14" fill="#4a3220" stroke={INK} stroke-width="2" />
            <path d="M900 150 C940 200 930 330 900 410 Z M1100 150 C1060 200 1070 330 1100 410 Z" fill="#7a3a2e" opacity="0.8" />
            <rect x="420" y="160" width="160" height="120" fill="#5a4128" stroke={INK} stroke-width="3" />
            <rect x="436" y="176" width="128" height="88" fill="#d8c8a0" />
            <path d="M500 190 V250 M470 206 H530 M470 206 l-10 22 h20 Z M530 206 l-10 22 h20 Z" stroke={INK} stroke-width="2" fill="#c9a14a" />
            <circle cx="1000" cy="280" r="260" fill="url(#glow-blue)" opacity={0.12 + 0.2 * dark} />
            {bed_back()}
            {TALLY_YOUTH.draw(yplace, &yp, t)}
            {th.draw(tplace, &tp, t)}
            {closed_ledger(lp.0, lp.1, langle)}
            {hand_over(&th, tplace, &tp, true)}
            {hand_over(&TALLY_YOUTH, yplace, &yp, true)}
            {bed_front()}
            // the bedside table and the candle
            <rect x="40" y="572" width="170" height="20" fill="#5a3a22" stroke={INK} stroke-width="2" />
            <rect x="56" y="592" width="14" height="170" fill="#4a2e18" stroke={INK} stroke-width="2" />
            <rect x="180" y="592" width="14" height="170" fill="#4a2e18" stroke={INK} stroke-width="2" />
            {candle(candle_at.0, candle_at.1, t, flame_k, 6)}
            {wick_smoke(candle_at.0, candle_at.1 - 4.0, t - (end + 0.6))}
            <circle cx={candle_at.0} cy={candle_at.1 - 20.0} r={620.0 * flick} fill="url(#glow-lamp)" opacity={0.5 * flame_k} />
            <rect x="-10" y="-10" width="1640" height="812" fill="#060a14" opacity={0.62 * dark} />
            <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.8" />
        </g>
    </g>)
}
