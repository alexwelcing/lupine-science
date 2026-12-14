//! Section the fourth: The Ledger.
//! A crystal grown in the dark like frost, with Tally's lamplit face beyond the jar; the
//! bright rings of an X-ray plate that become a sailor's stars; Mr. Thrum at the bench with
//! the great Ledger, his bent finger and his words; Tally writing failures down year after
//! year, until a shoot comes up green in the window.
use super::ch03::{cue, forearm, overhand, talk, tally_bare, view, BENCH};
use super::cut;
use crate::cast::people::{Place, THRUM};
use crate::cast::rig::{self, Arm, Hand};
use crate::scenery::*;
use crate::sets::shop::{self, Interior, WORKSHOP};
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::f32::consts::PI;
use std::fmt::Write as _;
use std::sync::LazyLock;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 5] = [
        (0.0, frost),
        (a.beat(1) - 0.2, rings),
        (a.beat(2) - 0.2, ledger_bench),
        (22.3, page),
        (a.beat(4) + 0.4, years),
    ];
    cut(a.t, &shots, 1.1, a)
}

// Mr. Thrum's words, in scene seconds (from the pauses in the narration).
const EVERY_FAILURE: (f32, f32) = (19.63, 22.06);
const A_FAILURE: [(f32, f32); 4] = [(25.4, 26.07), (26.28, 27.49), (27.62, 28.16), (28.81, 30.58)];
// "tapping the great book with one bent finger"
const TAPPING: (f32, f32) = (23.52, 24.86);


/// One branch of a dendrite: grows from (x0, y0) to (x1, y1) starting at `birth`.
#[derive(Debug, Clone, Copy)]
struct Seg {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    birth: f32,
    dur: f32,
    depth: u8,
}

#[allow(clippy::too_many_arguments)]
fn grow(out: &mut Vec<Seg>, x: f32, y: f32, angle: f32, len: f32, depth: u8, birth: f32, speed: f32, max_depth: u8, rng: &mut Rng) {
    let dur = len / speed;
    let (s, c) = angle.sin_cos();
    out.push(Seg { x0: x, y0: y, x1: x + c * len, y1: y + s * len, birth, dur, depth });
    if depth >= max_depth {
        return;
    }
    let count = match depth {
        0 => 5,
        1 => 3,
        _ => 2,
    };
    for k in 1..=count {
        let f = k as f32 / (count as f32 + 1.0) + rng.range(-0.04, 0.04);
        let bx = x + c * len * f;
        let by = y + s * len * f;
        let side = len * (1.0 - f) * rng.range(0.42, 0.6);
        if side < 6.0 {
            continue;
        }
        for dir in [-1.0, 1.0] {
            grow(out, bx, by, angle + dir * PI / 3.0, side, depth + 1, birth + dur * f, speed, max_depth, rng);
        }
    }
}

/// The crystal on its thread, and frost ferns creeping in from the glass.
static FROST: LazyLock<Vec<Seg>> = LazyLock::new(|| {
    let mut rng = Rng::new(1861);
    let mut out = Vec::new();
    for arm in 0..6 {
        let angle = PI / 6.0 + arm as f32 * PI / 3.0;
        let len = 128.0 * rng.range(0.9, 1.05);
        grow(&mut out, 760.0, 372.0, angle, len, 0, 5.2 + rng.range(0.0, 0.25), 30.0, 3, &mut rng);
    }
    for (x, y, angle, len, birth) in [
        (626.0, 560.0, -0.55, 70.0, 6.4),
        (894.0, 520.0, PI + 0.5, 64.0, 7.2),
        (630.0, 300.0, 0.35, 52.0, 8.0),
        (892.0, 280.0, PI - 0.3, 48.0, 8.6),
    ] {
        grow(&mut out, x, y, angle, len, 1, birth, 24.0, 3, &mut rng);
    }
    out
});

/// Shot A: a crystal grows on its thread in a jar in the dark, like frost on a window, and
/// Tally watches it by the light of a candle, his face beyond the glass.
fn frost(t: f32, _a: &Art) -> Svgr<'static> {
    let mut by_depth = [String::new(), String::new(), String::new(), String::new()];
    let mut grown = 0.0;
    for seg in FROST.iter() {
        if t <= seg.birth {
            continue;
        }
        let p = clamp01((t - seg.birth) / seg.dur);
        grown += p;
        let x1 = lerp(seg.x0, seg.x1, p);
        let y1 = lerp(seg.y0, seg.y1, p);
        let _ = write!(by_depth[seg.depth as usize], "M{} {} L{} {} ", n(seg.x0), n(seg.y0), n(x1), n(y1));
    }
    let fullness = clamp01(grown / FROST.len() as f32);
    let flame = 0.85 + 0.15 * noise(t * 6.0, 3);
    let push = 1.0 + 0.1 * ease_in_out(progress(t, 3.5, 8.0));
    let cam = camera(push, 820.0, 400.0);
    // Tally beyond the jar, forearms on the bench, chin low, watching
    let tally = tally_bare();
    let at = Place::new(1040.0, 1000.0, 5.1).flip(true);
    let mut p = rig::stand();
    p.lean = 24.0;
    p.head = -6.0 - 4.0 * fullness;
    p.look = 0.35;
    p.brow = 0.2 + 0.5 * fullness;
    p.mouth = 0.25 * ramp(t, 6.6, 1.2);
    p.near_arm = Arm { shoulder: 20.0, elbow: 70.0, wrist: 0.0, hand: Hand::Relaxed };
    p.far_arm = Arm { shoulder: 14.0, elbow: 76.0, wrist: 0.0, hand: Hand::Relaxed };
    let p = rig::alive(p, t, 3);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0b0a09" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-4)" opacity="0.3" />
        <g transform={cam}>
            <circle cx="330" cy="500" r={420.0 * flame} fill="url(#glow-lamp)" opacity="0.55" />
            {tally.draw(at, &p, t)}
            <circle cx="1010" cy="300" r="260" fill="url(#glow-blue)" opacity={0.12 + 0.22 * fullness} />
            <path d="M-20 610 H1640 V820 H-20 Z" fill="#2a1d14" />
            <path d="M-20 610 H1640 V820 H-20 Z" fill="url(#hatch-2)" opacity="0.5" />
            <path d="M-20 610 H1640" stroke="#6b4a2e" stroke-width="3" />
            <path d="M-20 612 H1640" stroke="#d9a05a" stroke-width="1.2" opacity="0.4" />
            <g transform="translate(330 606)">
                <rect x="-16" y="-12" width="32" height="12" fill="#5a4330" stroke={INK} stroke-width="1.5" />
                <path d="M-22 -4 H22" stroke={GOLD_DEEP} stroke-width="3" />
                <rect x="-7" y="-64" width="14" height="52" fill="#e8dcc0" stroke={INK} stroke-width="1.2" />
                <path d="M-7 -40 q3 6 0 14" stroke="#cdbf9f" stroke-width="2" fill="none" />
                <path d={format!("M0 -66 q-6 -11 0 -{} q6 11 0 {}", n(22.0 * flame), n(22.0 * flame))} fill={LAMP} />
                <path d={format!("M0 -68 q-3 -6 0 -{} q3 6 0 {}", n(12.0 * flame), n(12.0 * flame))} fill="#fff6d8" />
            </g>
            <circle cx="760" cy="380" r={60.0 + 330.0 * fullness} fill="url(#glow-blue)" opacity={0.15 + 0.5 * fullness} />
            <path d="M612 196 H908 V584 Q908 604 888 604 H632 Q612 604 612 584 Z" fill="#9fc9de" fill-opacity="0.08" />
            <path d="M614 236 Q760 248 906 236" stroke="#c9d6dc" stroke-width="1.4" fill="none" opacity="0.45" />
            <path d="M760 186 V372" stroke="#d8ccb0" stroke-width="1.2" opacity="0.8" />
            <path d="M700 190 h120 v-8 h-120 Z" fill="#6b4a2e" stroke={INK} stroke-width="1" />
            <path d={by_depth[3].clone()} stroke="#e8fbff" stroke-width="0.9" opacity="0.8" />
            <path d={by_depth[2].clone()} stroke="#e8fbff" stroke-width="1.3" />
            <path d={by_depth[1].clone()} stroke={CRYSTAL} stroke-width="5" opacity="0.22" stroke-linecap="round" />
            <path d={by_depth[1].clone()} stroke="#f4fdff" stroke-width="2" stroke-linecap="round" />
            <path d={by_depth[0].clone()} stroke={CRYSTAL} stroke-width="8" opacity="0.25" stroke-linecap="round" />
            <path d={by_depth[0].clone()} stroke="#ffffff" stroke-width="3.2" stroke-linecap="round" />
            <circle cx="760" cy="372" r="6" fill="#ffffff" />
            <path d="M612 196 H908 V584 Q908 604 888 604 H632 Q612 604 612 584 Z" fill="none" stroke="#c9d6dc" stroke-width="3" opacity="0.6" />
            <path d="M640 220 V570 M655 230 V420" stroke="#ffffff" stroke-width="5" opacity="0.12" stroke-linecap="round" />
            <path d="M880 230 V560" stroke="#ffffff" stroke-width="3" opacity="0.1" stroke-linecap="round" />
            <path d="M632 152 H888 V196 H632 Z" fill="#6b4a2e" stroke={INK} stroke-width="2" />
            <path d="M632 152 H888 V196 H632 Z" fill="url(#hatch-2)" opacity="0.45" />
            <path d="M646 166 H874 M646 180 H874" stroke={INK} stroke-width="0.8" opacity="0.5" />
            <path d="M612 596 Q760 612 908 596 L908 606 Q760 622 612 606 Z" fill="#2a1d14" opacity="0.6" />
            <circle cx="420" cy="420" r="640" fill="url(#glow-lamp)" opacity={0.16 * flame} />
        </g>
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.8" />
    </g>)
}

const RINGS: [(f32, f32, f32); 6] = [(70.0, 3.0, 0.9), (112.0, 2.2, 0.6), (150.0, 4.0, 1.0), (188.0, 1.8, 0.5), (224.0, 2.6, 0.75), (262.0, 1.6, 0.45)];

/// Bright reflections on rings 0, 2 and 4, six-fold.
fn spots() -> Vec<(f32, f32, usize)> {
    let mut out = Vec::new();
    for (ring, offset) in [(0usize, 0.0_f32), (2, 0.5), (4, 0.15)] {
        let r = RINGS[ring].0;
        for k in 0..6 {
            let a = offset + k as f32 * PI / 3.0;
            out.push((810.0 + a.cos() * r, 396.0 + a.sin() * r, ring));
        }
    }
    out
}


/// Shot B: Mr. Thrum holds an X-ray plate up to the light, its bright rings like a sky of
/// stars; Tally reads them, and they become a sailor's stars over the sea.
fn rings(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let sailor = cue(a, 1, 1);
    let sea = ramp(t, sailor - 0.6, 1.2);
    let mut ring_svg = Vec::new();
    for (i, (r, w, k)) in RINGS.iter().enumerate() {
        let appear = ramp(t, b1 - 0.6 + i as f32 * 0.62, 0.7);
        if appear <= 0.0 {
            continue;
        }
        let rr = r * (0.92 + 0.08 * appear);
        let o = appear * k * (1.0 - 0.6 * sea);
        ring_svg.push(svgr!(<g opacity={o}>
            <circle cx="810" cy="396" r={rr} fill="none" stroke={CRYSTAL} stroke-width={w * 4.0} opacity="0.18" />
            <circle cx="810" cy="396" r={rr} fill="none" stroke="#e6f7ff" stroke-width={*w} />
        </g>));
    }
    let mut sparkle = String::new();
    let pts = spots();
    for (j, (x, y, ring)) in pts.iter().enumerate() {
        let appear = ramp(t, b1 - 0.2 + *ring as f32 * 0.62, 0.6);
        if appear <= 0.0 {
            continue;
        }
        let tw = 0.75 + 0.25 * noise(t * 2.0 + j as f32, 31);
        let s = (4.0 + 3.0 * sea) * tw * appear;
        let _ = write!(sparkle, "M{} {} l{s:.1} {s:.1} l-{s:.1} {s:.1} l-{s:.1} -{s:.1} Z M{} {} h{:.1} M{} {} v{:.1} ", n(*x), n(y - s), n(x - s * 2.0), n(*y), s * 4.0, n(*x), n(y - s * 2.0), s * 4.0);
    }
    // a constellation: the reflections joined like a sailor's chart
    let chart = [(0usize, 6usize), (6, 12), (12, 13), (13, 7), (7, 1), (1, 0), (2, 8), (8, 14), (3, 9), (9, 15), (4, 10), (10, 16), (5, 11), (11, 17)];
    let mut lines = String::new();
    let drawn = ease_in_out(progress(t, sailor - 0.2, 1.6));
    for (i, (p, q)) in chart.iter().enumerate() {
        let f = clamp01(drawn * chart.len() as f32 - i as f32);
        if f <= 0.0 {
            continue;
        }
        let (x0, y0, _) = pts[*p];
        let (x1, y1, _) = pts[*q];
        let _ = write!(lines, "M{} {} L{} {} ", n(x0), n(y0), n(lerp(x0, x1, f)), n(lerp(y0, y1, f)));
    }
    let bob = (t * 1.1).sin() * 3.0;
    let ship = format!("translate({} {}) rotate({})", n(1180.0 + (t - sailor) * 6.0), n(706.0 + bob), n((t * 0.9).sin() * 2.0));
    // Mr. Thrum's hand at the plate's corner, holding it up to the lamp
    let hold = (t * 0.8).sin() * 2.0;
    let (hand, _) = forearm(&THRUM, (1600.0, 860.0 + hold), (1176.0, 716.0 + hold), 4.4, Hand::Grip, -24.0, false);
    // Tally looking up at it from below
    let tally = tally_bare();
    let at = Place::new(300.0, 1230.0, 5.2);
    let mut p = rig::stand();
    p.head = -26.0 - 6.0 * sea;
    p.look = 0.8;
    p.brow = 0.4 + 0.3 * sea;
    p.mouth = 0.2 * sea;
    p.smile = 0.25 * ramp(t, sailor + 0.8, 1.0);
    let p = rig::alive(p, t, 3);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#08090b" />
        <g opacity={sea}>
            {sky("sky-night", 0.3)}
            {stars(404, 90, t, (0.0, 0.0, 1620.0, 640.0), "#cfd8e6")}
            <rect x="-10" y="700" width="1640" height="120" fill="#0d1218" />
            <path d="M-10 700 H1640" stroke="#4a5868" stroke-width="1.5" />
            <path d="M-10 716 h80 M200 728 h120 M480 718 h90 M760 730 h140 M1040 720 h100 M1330 734 h120" stroke="#3b4a5a" stroke-width="1.2" />
            <g transform={ship}>
                <path d="M-46 0 L46 0 L36 14 L-38 14 Z" fill={INK} />
                <path d="M-4 0 V-76 M-4 -70 L30 -10 L-4 -10 Z M-6 -60 L-40 -12 L-6 -12 Z" fill={INK} stroke={INK} stroke-width="2" />
                <circle cx="22" cy="-6" r="2" fill={LAMP} />
            </g>
            <g transform="translate(1460 140)" stroke="#c9b892" fill="none" opacity="0.7">
                <circle r="44" stroke-width="1.2" />
                <path d="M0 -60 L7 -7 L60 0 L7 7 L0 60 L-7 7 L-60 0 L-7 -7 Z" stroke-width="1.4" />
                <text x="0" y="-66" text-anchor="middle" font-family={SERIF_SC} font-size="16" fill="#c9b892" stroke="none">"N"</text>
            </g>
        </g>
        <g opacity={1.0 - 0.75 * sea}>
            <circle cx="810" cy="396" r="560" fill="url(#glow-lamp)" opacity="0.25" />
            <rect x="500" y="86" width="620" height="620" fill="#0b0d11" stroke="#3a3f46" stroke-width="4" />
            <rect x="500" y="86" width="620" height="620" fill="url(#hatch-h)" opacity="0.08" />
            <text x="512" y="694" font-family={MONO} font-size="13" fill="#7c8a96">"PLATE 2042/62 · Cu K-ALPHA · 40 kV"</text>
        </g>
        <circle cx="810" cy="396" r={120.0 + 200.0 * ramp(t, b1, 3.0)} fill="url(#glow-blue)" opacity={0.25 * (1.0 - sea)} />
        {ring_svg}
        <g opacity={1.0 - sea}>
            <path d="M810 396 L1120 706" stroke="#20242a" stroke-width="7" />
            <circle cx="810" cy="396" r="20" fill="#14171b" stroke="#3a3f46" stroke-width="2" />
        </g>
        <path d={lines} stroke="#e8dcc0" stroke-width="1.3" stroke-dasharray="5 6" fill="none" opacity={0.8 * sea} />
        <path d={sparkle} fill="#ffffff" stroke="#ffffff" stroke-width="1" />
        <g opacity={1.0 - sea}>{hand}</g>
        {tally.draw(at, &p, t)}
        <circle cx="420" cy="620" r="260" fill="url(#glow-blue)" opacity={0.18 * (1.0 - sea) + 0.08} />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.7" />
    </g>)
}

/// A page of the Ledger lying on the bench turning over: `p` 0 lying right .. 1 left.
fn small_page(sx: f32, top: f32, bottom: f32, width: f32, p: f32) -> Svgr<'static> {
    let theta = p * PI;
    let ex = sx + width * theta.cos();
    let lift = theta.sin() * width * 0.45;
    let d = format!(
        "M{} {} Q{} {} {} {} L{} {} Q{} {} {} {} Z",
        n(sx), n(top), n((sx + ex) / 2.0), n(top - lift * 1.3), n(ex), n(top - lift), n(ex), n(bottom - lift * 0.6), n((sx + ex) / 2.0), n(bottom - lift * 0.9), n(sx), n(bottom)
    );
    svgr!(<g>
        <path d={d.clone()} fill="#f2e7cd" stroke={INK} stroke-width="0.8" />
        <path d={d} fill="url(#hatch-1)" opacity={0.1 + 0.4 * theta.sin()} />
    </g>)
}

/// Shot C: at the bench by the lamp, Mr. Thrum turns the Ledger's pages, then taps it with
/// one bent finger: "Every failure goes in, boy." Tally, across the bench, looks up at him.
fn ledger_bench(t: f32, a: &Art) -> Svgr<'static> {
    let m = Interior::Lamplight;
    let w = WORKSHOP;
    let b2 = a.beat(2);
    let push = ease_in_out(progress(t, b2 - 1.3, 8.0));
    let cam = view(lerp(2.15, 2.4, push), (lerp(860.0, 880.0, push), 470.0), (810.0, 400.0));
    let ledger = (w.ledger.0, w.bench.y);
    let thrum_at = Place::new(752.0, w.floor, BENCH);
    // two pages turned over, then the finger raised and tapping
    let turn = |k: usize| progress(t, b2 + 0.4 + k as f32 * 1.1, 0.8);
    let turning = (0..2).map(turn).find(|p| *p > 0.0 && *p < 1.0);
    // the hand sweeps right to left with each page and drifts back between them
    let sweep = (0..2).map(|k| ease_in_out(turn(k)) - smooth(progress(t, b2 + 1.2 + k as f32 * 1.1, 0.3))).sum::<f32>();
    let lift = (0..2).map(|k| (turn(k) * PI).sin()).sum::<f32>();
    let raise = ease_in_out(progress(t, EVERY_FAILURE.0 - 1.2, 0.8));
    let tapping = window(t, EVERY_FAILURE.0 - 0.3, EVERY_FAILURE.1 + 0.4, 0.3);
    let tap = 6.0 + tapping * 4.0 * ((t - EVERY_FAILURE.0) * 2.6 * PI).cos();
    let mut th = rig::stand();
    th.lean = 20.0 - 6.0 * raise;
    th.head = 24.0 - 22.0 * raise;
    th.look = -0.6 + 0.6 * raise;
    th.brow = -0.25 * raise;
    th.mouth = talk(t, &[EVERY_FAILURE]);
    th.smile = 0.1 + 0.25 * ramp(t, EVERY_FAILURE.1 - 0.3, 0.6);
    th.far_arm = Arm { shoulder: 38.0, elbow: 60.0, wrist: 0.0, hand: Hand::Open };
    let mut th = rig::alive(th, t, 5);
    let page_hand = (lerp(ledger.0 + 86.0, ledger.0 - 70.0, clamp01(sweep)), ledger.1 - 30.0 - 26.0 * lift);
    let finger = (ledger.0 + 52.0, ledger.1 - 30.0 - tap);
    let target = (lerp(page_hand.0, finger.0, raise), lerp(page_hand.1, finger.1 - 6.0, raise));
    let reach = THRUM.reach(thrum_at, &th, true, (target.0 - 8.0, target.1 - 14.0));
    th.near_arm = Arm { wrist: lerp(10.0, -34.0, raise), hand: if raise > 0.5 { Hand::Point } else { Hand::Open }, ..reach };
    // Tally across the bench
    let tally = tally_bare();
    let tally_at = Place::new(1104.0, 792.0, 2.42).flip(true);
    let look_up = ramp(t, EVERY_FAILURE.0 - 0.2, 0.6);
    let mut tp = rig::stand();
    tp.head = lerp(16.0, -16.0, look_up);
    tp.look = lerp(-0.5, 0.4, look_up);
    tp.brow = 0.1 + 0.3 * look_up;
    tp.near_arm = Arm { shoulder: 6.0, elbow: 16.0, wrist: 4.0, hand: Hand::Relaxed };
    tp.far_arm = Arm { shoulder: 2.0, elbow: 14.0, wrist: 4.0, hand: Hand::Relaxed };
    let tp = rig::alive(tp, t, 3);
    let flip = match turning {
        Some(p) => svgr!(<g opacity={smooth((p.min(1.0 - p) * 8.0).min(1.0))}>{small_page(ledger.0, ledger.1 - 36.0, ledger.1 - 4.0, 92.0, ease_in_out(p))}</g>),
        None => Svgr::default(),
    };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#1d150f" />
        <g transform={cam}>
            {shop::interior_back(m, t)}
            {THRUM.draw(thrum_at, &th, t)}
            {shop::interior_front(m, t)}
            {flip}
            {overhand(&THRUM, thrum_at, &th, true)}
            <ellipse cx={finger.0} cy={ledger.1 - 20.0} rx={6.0 - tap * 0.4} ry="1.6" fill="#000000" opacity={0.25 * raise} />
            {tally.draw(tally_at, &tp, t)}
            {shop::interior_light(m, t)}
        </g>
    </g>)
}
/// One Ledger entry: number, a formula with subscripts and a remark, written in two hands.
/// `parts` alternates script text and formula text; digits inside a formula are subscripts.
fn entry(x: f32, y: f32, parts: &[(&'static str, bool)], ink: &str) -> Svgr<'static> {
    let mut spans = Vec::new();
    let mut lowered = false;
    for (text, formula) in parts {
        if !formula {
            let dy = if lowered { -6.0 } else { 0.0 };
            lowered = false;
            spans.push(svgr!(<tspan font-family={SCRIPT} font-size="30" dy={dy}>{text.to_string()}</tspan>));
            continue;
        }
        // split the formula into runs of letters and runs of digits
        let mut run = String::new();
        let mut run_digit = false;
        let flush = |run: &mut String, digit: bool, lowered: &mut bool, spans: &mut Vec<Svgr<'static>>| {
            if run.is_empty() {
                return;
            }
            let dy = match (digit, *lowered) {
                (true, false) => 6.0,
                (false, true) => -6.0,
                _ => 0.0,
            };
            *lowered = digit;
            let size = if digit { 17.0 } else { 26.0 };
            spans.push(svgr!(<tspan font-family={SERIF} font-style="italic" font-size={size} dy={dy}>{run.clone()}</tspan>));
            run.clear();
        };
        for ch in text.chars() {
            let digit = ch.is_ascii_digit();
            if digit != run_digit && !run.is_empty() {
                flush(&mut run, run_digit, &mut lowered, &mut spans);
            }
            run_digit = digit;
            run.push(ch);
        }
        flush(&mut run, run_digit, &mut lowered, &mut spans);
    }
    svgr!(<text x={x} y={y} fill={ink.to_owned()}>{spans}</text>)
}

type Parts = &'static [(&'static str, bool)];

const ENTRIES: [Parts; 8] = [
    &[("No. 107 · ", false), ("Li3InCl6", true), (", form IV", false), (" · predicted conductor", false)],
    &[("No. 108 · ", false), ("Na2Ti3O7", true), (", form III", false), (" · predicted stable", false)],
    &[("No. 109 · ", false), ("NaFe2(PO4)3", true), (", form II", false), (" · predicted stable", false)],
    &[("No. 110 · ", false), ("K2MnCl6", true), (" · predicted stable", false)],
    &[("No. 111 · ", false), ("Li3YBr6", true), (", form V", false), (" · predicted conductor", false)],
    &[("No. 112 · ", false), ("LiMn2O5", true), (", form VI", false), (" · predicted stable", false)],
    &[("No. 113 · ", false), ("Ca3Ti2O7", true), (" (hexagonal) · predicted stable", false)],
    &[("No. 114 · ", false), ("MgB2C2", true), (", form VII", false), (" · predicted superconductor", false)],
];

/// A red FAILED stamp that lands at `when`.
fn stamp(x: f32, y: f32, t: f32, when: f32, angle: f32) -> Svgr<'static> {
    let p = ramp(t, when, 0.4);
    if p <= 0.0 {
        return Svgr::default();
    }
    let s = 1.0 + 0.5 * (1.0 - p);
    svgr!(<g transform={format!("translate({} {}) rotate({}) scale({})", n(x), n(y), n(angle), s)} opacity={p * 0.92}>
        <rect x="-62" y="-22" width="124" height="34" rx="3" fill="none" stroke={RED_INK} stroke-width="3" />
        <text x="0" y="5" text-anchor="middle" font-family={SERIF_SC} font-size="25" letter-spacing="4" fill={RED_INK}>"Failed"</text>
    </g>)
}


/// A dip pen with its nib at (x, y), its shaft running down to the right.
fn pen(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate(146)", n(x), n(y))} opacity={opacity}>
        <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
        <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L0 -18" stroke={INK} stroke-width="0.6" />
    </g>)
}

/// Shot D: the open Ledger, close. Mr. Thrum's bent finger taps an entry; then Tally's hand
/// writes the next failures in, and each is stamped. At "treasure" the failures glint.
fn page(t: f32, a: &Art) -> Svgr<'static> {
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 8);
    // left page: older entries, failed long ago
    let mut left = Vec::new();
    for (i, parts) in ENTRIES[..3].iter().enumerate() {
        let y = 300.0 + i as f32 * 96.0;
        left.push(entry(200.0, y, parts, "#3d4a5e"));
        left.push(stamp(640.0, y + 34.0, t, 0.0, -4.0 + i as f32 * 2.5));
    }
    // right page: two already in, three written now, each failing as soon as it is weighed
    let writes = [0.0, 0.0, 25.2, 27.2, 29.2];
    let mut right = Vec::new();
    let mut nib = None;
    for (i, parts) in ENTRIES[3..].iter().enumerate() {
        let y = 196.0 + i as f32 * 104.0;
        let write = writes[i];
        let r = if write == 0.0 { 1.0 } else { ease_in_out(progress(t, write, 1.2)) };
        if r <= 0.0 {
            continue;
        }
        if r < 1.0 {
            nib = Some((880.0 + 560.0 * r, y));
        }
        let id = format!("ch04-line-{i}");
        let body = entry(870.0, y, parts, "#1c2a44");
        right.push(svgr!(<g>
            <clipPath id={id.clone()}><rect x="860" y={y - 40.0} width={(600.0 * r).max(0.1)} height="60" /></clipPath>
            <g clip-path={format!("url(#{id})")}>{body}</g>
        </g>));
        right.push(stamp(1340.0, y + 40.0, t, if write == 0.0 { 0.0 } else { write + 1.35 }, -6.0 + i as f32 * 3.1));
    }
    // between entries the pen glides back to the start of the next line
    let done = writes[4] + 1.2;
    let nib = nib.unwrap_or_else(|| {
        if t >= done {
            let u = smooth(progress(t, done, 1.0));
            return (1440.0 + 120.0 * u, 612.0 + 140.0 * u);
        }
        let next = writes.iter().position(|w| *w > t).unwrap_or(4);
        let y = 196.0 + next as f32 * 104.0;
        let prev_end = (1440.0, y - 104.0);
        let gap_start = if next >= 1 && writes[next - 1] > 0.0 { writes[next - 1] + 1.2 } else { 24.4 };
        let u = smooth(progress(t, gap_start, (writes[next.min(4)] - gap_start).max(0.3)));
        (lerp(prev_end.0, 880.0, u), lerp(prev_end.1, y, u))
    });
    let write_in = ramp(t, 24.6, 0.6) * (1.0 - ramp(t, done + 0.2, 0.8));
    let wrist = (nib.0 + 56.0, nib.1 + 70.0);
    let (hand, _) = forearm(&tally_bare(), (wrist.0 + 720.0, wrist.1 + 400.0), wrist, 3.8, Hand::Grip, 8.0, false);
    // Mr. Thrum's bent finger taps the entry, then withdraws
    let tapping = 8.0 + 8.0 * window(t, TAPPING.0 - 0.4, TAPPING.1 + 0.6, 0.3) * ((t - TAPPING.0) * 2.4 * PI).cos();
    let gone = ease_in_out(progress(t, 25.6, 1.4));
    let off = 700.0 * gone;
    let (finger, tip) = forearm(&THRUM, (1980.0 + off, 100.0 - tapping), (1128.0 + off, 330.0 - tapping), 5.6, Hand::Point, 50.0, false);
    // "a kind of treasure": the failures glint gold
    let glint = window(t, A_FAILURE[3].0 + 0.3, A_FAILURE[3].1 + 0.4, 0.5);
    let gx = lerp(150.0, 1500.0, progress(t, A_FAILURE[3].0 + 0.3, 1.8));
    let rules: String = (0..13).map(|i| format!("M170 {} H790 M850 {} H1470 ", 236 + i * 48, 222 + i * 48)).collect();
    let _ = a;
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2f2117" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.5" />
        <circle cx="120" cy="40" r={620.0 * lamp} fill="url(#glow-lamp)" opacity="0.5" />
        <g transform="rotate(-1.2 810 400)">
            <path d="M110 58 Q470 30 812 62 Q1150 30 1510 58 L1520 772 Q1150 744 812 772 Q470 744 100 772 Z" fill="#6a2a22" stroke={INK} stroke-width="3" />
            <path d="M136 760 Q470 734 808 760 M816 760 Q1150 734 1490 760" stroke="#e8dcc0" stroke-width="5" fill="none" />
            <path d="M136 768 Q470 742 808 768 M816 768 Q1150 742 1490 768" stroke="#cbbd9c" stroke-width="3" fill="none" />
            <path d="M136 72 Q470 46 808 74 L808 752 Q470 726 136 754 Z" fill="#efe3c8" stroke={INK} stroke-width="2" />
            <path d="M816 74 Q1150 46 1484 72 L1484 754 Q1150 726 816 752 Z" fill="#f2e7cd" stroke={INK} stroke-width="2" />
            <path d="M760 74 L808 74 L808 752 L760 752 Z" fill="url(#hatch-1)" opacity="0.35" />
            <path d="M816 74 L858 74 L858 752 L816 752 Z" fill="url(#hatch-1)" opacity="0.3" />
            <path d={rules} stroke="#93a5ad" stroke-width="1" opacity="0.5" />
            <path d="M190 200 V730 M870 180 V730" stroke="#b0453a" stroke-width="1" opacity="0.45" />
            <text x="470" y="160" text-anchor="middle" font-family={SCRIPT} font-size="60" fill={INK}>"The Ledger"</text>
            <text x="470" y="204" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="24" fill={INK_SOFT}>"of predictions weighed, true or false"</text>
            {left}
            {right}
            <circle cx={gx} cy="420" r="260" fill="url(#glow-gold)" opacity={0.45 * glint} />
            <path d="M808 64 C812 120 802 260 822 360 L812 366 C796 260 800 120 804 64 Z" fill="#8c1f1a" />
            <g opacity={write_in}>
                {pen(nib.0, nib.1, 1.0)}
                {hand}
            </g>
            <ellipse cx={tip.0} cy={tip.1 + 4.0 + tapping * 0.3} rx={14.0 - tapping * 0.4} ry="4" fill="#000000" opacity={0.2 * (1.0 - gone)} />
            {finger}
        </g>
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.55" />
    </g>)
}
/// Shot E: years of failures written down. Tally at the Ledger, pen racing, pages turning,
/// volumes piling up; then a shoot comes up green in a pot in the window.
fn years(t: f32, a: &Art) -> Svgr<'static> {
    let m = Interior::Daylight;
    let w = WORKSHOP;
    let start = a.beat(4) - 1.3;
    let gardener = cue(a, 4, 1);
    let flips_until = gardener + 0.4;
    let rate = 1.6;
    let phase = ((t - start) * rate).max(0.0);
    let flipping = t < flips_until;
    let p = if flipping { phase.fract() } else { 1.0 };
    let pages = if flipping { phase.floor() } else { ((flips_until - start) * rate).floor() };
    let count = 2_116.0 + pages * 141.0 + p * 141.0;
    let ledger = (w.ledger.0, w.bench.y);
    // the camera goes from the writer to the window
    let go = ease_in_out(progress(t, gardener - 0.8, 2.4));
    let cam = view(lerp(2.2, 3.1, go), (lerp(830.0, 470.0, go), lerp(470.0, 392.0, go)), (810.0, lerp(400.0, 430.0, go)));
    // Tally on a box behind the bench, writing
    let tally = tally_bare();
    let at = Place::new(766.0, 700.0, BENCH);
    let mut tp = rig::write(t);
    tp.head = 26.0;
    tp.smile = 0.2 + 0.15 * (t * 0.7).sin();
    let mut tp = rig::alive(tp, t, 3);
    let pen_at = (ledger.0 + 30.0 + 40.0 * (t * 1.3).sin().abs(), ledger.1 - 22.0 + 3.0 * (t * 5.0).sin());
    tp.near_arm = Arm { wrist: 20.0, hand: Hand::Grip, ..tally.reach(at, &tp, true, (pen_at.0 - 10.0, pen_at.1 - 10.0)) };
    let hand = tally.hand_at(at, &tp, true);
    // volumes added to the stack as the years go by
    let shelf = ((phase.min((flips_until - start) * rate)) / 2.5).min(6.0);
    let volumes = shelf.ceil() as usize;
    let covers = ["#5b2b22", "#2f4a3a", "#3a3f5a", "#7a5a2a", "#4a2f4a", "#5a3a22"];
    let vols: Vec<Svgr> = (0..volumes)
        .map(|v| {
            let y = ledger.1 - 14.0 * (v as f32 + 4.0);
            let o = clamp01((shelf - v as f32) * 4.0);
            svgr!(<rect x={ledger.0 + 112.0 + ((v * 7) % 5) as f32 - 2.0} y={y - 10.0 * (1.0 - o)} width="74" height="13" rx="1.5" fill={covers[v % 6]} stroke={INK} stroke-width="0.8" opacity={o} />)
        })
        .collect();
    // days and nights passing over the bench
    let cycle = (1.0 - ramp(t, flips_until - 0.6, 0.8)) * ramp(t, start, 1.0);
    let night = cycle * (0.5 + 0.5 * (t * 2.2).sin());
    // the shoot in the window
    let shoot = ease_out(progress(t, gardener - 0.2, 3.6));
    let leaves = ease_out(progress(t, gardener + 1.4, 2.2));
    let glow = shoot * (0.6 + 0.2 * (t * 2.0).sin());
    let pot = (w.window.cx(), w.window.bottom() + 2.0);
    let stem_top = (pot.0 - 3.0 * shoot, pot.1 - 22.0 - 70.0 * shoot);
    let stem = curve(&[(pot.0, pot.1 - 22.0), (pot.0 + 3.0, pot.1 - 22.0 - 30.0 * shoot), (pot.0 - 5.0, pot.1 - 22.0 - 52.0 * shoot), stem_top]);
    let leaf = |side: f32| {
        let s = leaves;
        format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(stem_top.0), n(stem_top.1), n(stem_top.0 + side * 12.0 * s), n(stem_top.1 - 20.0 * s), n(stem_top.0 + side * 28.0 * s), n(stem_top.1 - 11.0 * s), n(stem_top.0 + side * 17.0 * s), n(stem_top.1 + 3.0 * s), n(stem_top.0), n(stem_top.1)
        )
    };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#1d150f" />
        <g transform={cam}>
            {shop::interior_back(m, t)}
            <g>
                <circle cx={stem_top.0} cy={stem_top.1} r={(110.0 * glow).max(1.0)} fill="url(#glow-green)" opacity={glow * 0.55} />
                <path d={format!("M{} {} l6 26 h48 l6 -26 Z", n(pot.0 - 30.0), n(pot.1 - 26.0))} fill="#b8643a" stroke={INK} stroke-width="1.4" />
                <path d={format!("M{} {} h64 v6 h-64 Z", n(pot.0 - 32.0), n(pot.1 - 30.0))} fill="#c8744a" stroke={INK} stroke-width="1.2" />
                <ellipse cx={pot.0} cy={pot.1 - 26.0} rx="28" ry="3.5" fill="#2b1d12" />
                <path d={stem} stroke={LEAF} stroke-width="3.4" stroke-linecap="round" fill="none" opacity={smooth(shoot * 3.0)} />
                <path d={leaf(1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1" opacity={leaves} />
                <path d={leaf(-1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1" opacity={leaves} />
            </g>
            {tally.draw(at, &tp, t)}
            {shop::interior_front(m, t)}
            {vols}
            {if flipping { svgr!(<g opacity={smooth((p.min(1.0 - p) * 8.0).min(1.0))}>{small_page(ledger.0, ledger.1 - 36.0, ledger.1 - 4.0, 92.0, p)}</g>) } else { Svgr::default() }}
            <text x={ledger.0 + 46.0} y={ledger.1 - 14.0} text-anchor="middle" font-family={SCRIPT} font-size="11" fill="#1c2a44">{format!("No. {}", count as u32)}</text>
            {pen_in_hand(hand)}
            {overhand(&tally, at, &tp, true)}
            {shop::interior_light(m, t)}
            <rect x="-20" y="-20" width="1660" height="840" fill="#1a2236" opacity={0.32 * night} />
            <circle cx={w.lamp.0} cy={w.lamp.1} r="300" fill="url(#glow-lamp)" opacity={0.5 * night} />
        </g>
    </g>)
}

/// A dip pen held in a hand at `h`, its nib down to the left on the page.
fn pen_in_hand(h: (f32, f32)) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate(-28)", n(h.0 - 2.0), n(h.1 + 4.0))}>
        <path d="M-1.4 0 L1.4 0 L1 -34 L-1 -34 Z" fill="#3a2a1c" stroke={INK} stroke-width="0.5" />
        <path d="M-1.6 0 L1.6 0 L0 10 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.4" />
    </g>)
}
