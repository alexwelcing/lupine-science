//! Chapter the Fourth: The Ledger.
//! A crystal grown in the dark like frost; X-ray rings read like stars; the Ledger and
//! its failures; pages turning, and a shoot rising from the compost.
use super::cut;
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::f32::consts::PI;
use std::fmt::Write as _;
use std::sync::LazyLock;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 4] = [
        (0.0, frost),
        (a.beat(1) - 0.2, rings),
        (a.beat(2) + 0.4, ledger),
        (a.beat(4) - 0.2, compost),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// Start of caption cue `cue` of narration line `line`, in scene seconds.
fn cue(a: &Art, line: usize, cue: usize) -> f32 {
    a.timing
        .lines
        .get(line)
        .and_then(|l| l.cues.get(cue))
        .map_or_else(|| a.beat(line), |c| c.start)
}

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
        grow(&mut out, 810.0, 372.0, angle, len, 0, 5.2 + rng.range(0.0, 0.25), 30.0, 3, &mut rng);
    }
    for (x, y, angle, len, birth) in [
        (676.0, 560.0, -0.55, 70.0, 6.4),
        (944.0, 520.0, PI + 0.5, 64.0, 7.2),
        (680.0, 300.0, 0.35, 52.0, 8.0),
        (942.0, 280.0, PI - 0.3, 48.0, 8.6),
    ] {
        grow(&mut out, x, y, angle, len, 1, birth, 24.0, 3, &mut rng);
    }
    out
});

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
    let push = 1.0 + 0.12 * ease_in_out(progress(t, 4.5, 8.0));
    let cam = camera(push, 810.0, 390.0);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0b0a09" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-4)" opacity="0.3" />
        <g transform={cam}>
            <circle cx="190" cy="530" r={260.0 * flame} fill="url(#glow-lamp)" opacity="0.4" />
            <path d="M-20 610 H1640 V820 H-20 Z" fill="#1d150f" />
            <path d="M-20 610 H1640 V820 H-20 Z" fill="url(#hatch-2)" opacity="0.5" />
            <path d="M-20 610 H1640" stroke="#3a2a1d" stroke-width="3" />
            <g transform="translate(190 606)">
                <rect x="-14" y="-12" width="28" height="12" fill="#5a4330" stroke={INK} stroke-width="1.5" />
                <rect x="-6" y="-56" width="12" height="44" fill="#e8dcc0" stroke={INK} stroke-width="1.2" />
                <path d={format!("M0 -58 q-5 -10 0 -{} q5 10 0 {}", n(18.0 * flame), n(18.0 * flame))} fill={LAMP} />
                <path d="M-40 -90 L40 -90 L28 -54 L-28 -54 Z" fill="#2a2018" stroke={INK} stroke-width="1.5" opacity="0.9" />
            </g>
            <circle cx="810" cy="380" r={60.0 + 330.0 * fullness} fill="url(#glow-blue)" opacity={0.15 + 0.5 * fullness} />
            <path d="M662 196 H958 V584 Q958 604 938 604 H682 Q662 604 662 584 Z" fill="#9fc9de" fill-opacity="0.08" />
            <path d="M664 236 Q810 248 956 236" stroke="#c9d6dc" stroke-width="1.4" fill="none" opacity="0.45" />
            <path d="M810 186 V372" stroke="#d8ccb0" stroke-width="1.2" opacity="0.8" />
            <path d={by_depth[3].clone()} stroke="#e8fbff" stroke-width="0.9" opacity="0.8" />
            <path d={by_depth[2].clone()} stroke="#e8fbff" stroke-width="1.3" />
            <path d={by_depth[1].clone()} stroke={CRYSTAL} stroke-width="5" opacity="0.22" stroke-linecap="round" />
            <path d={by_depth[1].clone()} stroke="#f4fdff" stroke-width="2" stroke-linecap="round" />
            <path d={by_depth[0].clone()} stroke={CRYSTAL} stroke-width="8" opacity="0.25" stroke-linecap="round" />
            <path d={by_depth[0].clone()} stroke="#ffffff" stroke-width="3.2" stroke-linecap="round" />
            <circle cx="810" cy="372" r="6" fill="#ffffff" />
            <path d="M662 196 H958 V584 Q958 604 938 604 H682 Q662 604 662 584 Z" fill="none" stroke="#c9d6dc" stroke-width="3" opacity="0.6" />
            <path d="M690 220 V570 M705 230 V420" stroke="#ffffff" stroke-width="5" opacity="0.12" stroke-linecap="round" />
            <path d="M930 230 V560" stroke="#ffffff" stroke-width="3" opacity="0.1" stroke-linecap="round" />
            <path d="M682 152 H938 V196 H682 Z" fill="#6b4a2e" stroke={INK} stroke-width="2" />
            <path d="M682 152 H938 V196 H682 Z" fill="url(#hatch-2)" opacity="0.45" />
            <path d="M696 166 H924 M696 180 H924" stroke={INK} stroke-width="0.8" opacity="0.5" />
        </g>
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
            <rect x="500" y="86" width="620" height="620" fill="#0b0d11" stroke="#3a3f46" stroke-width="4" />
            <rect x="500" y="86" width="620" height="620" fill="url(#hatch-h)" opacity="0.08" />
            <text x="512" y="694" font-family={MONO} font-size="13" fill="#7c8a96">"PLATE 2041/62 · Cu K-ALPHA · 40 kV"</text>
        </g>
        <circle cx="810" cy="396" r={120.0 + 200.0 * ramp(t, b1, 3.0)} fill="url(#glow-blue)" opacity={0.25 * (1.0 - sea)} />
        {ring_svg}
        <g opacity={1.0 - sea}>
            <path d="M810 396 L1120 706" stroke="#20242a" stroke-width="7" />
            <circle cx="810" cy="396" r="20" fill="#14171b" stroke="#3a3f46" stroke-width="2" />
        </g>
        <path d={lines} stroke="#e8dcc0" stroke-width="1.3" stroke-dasharray="5 6" fill="none" opacity={0.8 * sea} />
        <path d={sparkle} fill="#ffffff" stroke="#ffffff" stroke-width="1" />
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
    let p = ramp(t, when, 0.22);
    if p <= 0.0 {
        return Svgr::default();
    }
    let s = 1.0 + 0.5 * (1.0 - p);
    svgr!(<g transform={format!("translate({} {}) rotate({}) scale({})", n(x), n(y), n(angle), s)} opacity={p * 0.92}>
        <rect x="-62" y="-22" width="124" height="34" rx="3" fill="none" stroke={RED_INK} stroke-width="3" />
        <text x="0" y="5" text-anchor="middle" font-family={SERIF_SC} font-size="25" letter-spacing="4" fill={RED_INK}>"Failed"</text>
    </g>)
}

/// Mr. Thrum's hand, its bent forefinger tapping the page. The fingertip is at (0, 0).
fn finger(x: f32, y: f32, lift: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y - lift), n(-6.0 - lift * 0.4))}>
        <path d="M150 -78 L520 -150 L560 -40 L170 10 Z" fill="#1c1611" />
        <path d="M150 -78 L520 -150 L560 -40 L170 10 Z" fill="url(#hatch-3)" opacity="0.35" />
        <path d="M150 -80 L168 12 L182 10 L164 -82 Z" fill="#e8dcc0" stroke={INK} stroke-width="1" />
        <path d={blob(&[(150.0, -78.0), (100.0, -86.0), (66.0, -70.0), (54.0, -46.0), (70.0, -20.0), (110.0, -4.0), (152.0, 8.0)])} fill={INK} />
        <path d="M70 -58 L40 -40 L24 -22 L8 -10 L0 0 L8 6 L22 -6 L40 -20 L62 -32 Z" fill={INK} />
        <path d="M30 -30 q4 -4 9 -3" stroke="#3a2e22" stroke-width="1.2" fill="none" />
        <path d="M78 -16 q-10 10 -4 22 q10 2 16 -8 Z M100 -6 q-8 10 -2 20 q10 0 14 -10 Z" fill={INK} />
        <path d="M118 -82 q-26 -14 -44 -6 q-6 10 6 14 q20 -6 38 -8 Z" fill={INK} />
    </g>)
}

fn ledger(t: f32, a: &Art) -> Svgr<'static> {
    let b2 = a.beat(2);
    let b3 = a.beat(3);
    let start = b2 - 1.3;
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 8);
    // left page: older entries, already failed
    let mut left = Vec::new();
    for (i, parts) in ENTRIES[..3].iter().enumerate() {
        let y = 300.0 + i as f32 * 96.0;
        left.push(entry(200.0, y, parts, "#3d4a5e"));
        left.push(stamp(640.0, y + 34.0, t, 0.0, -4.0 + i as f32 * 2.5));
    }
    // right page: written one after another, each failing as soon as it is weighed
    let mut right = Vec::new();
    let mut pen_at = None;
    for (i, parts) in ENTRIES[3..].iter().enumerate() {
        let y = 196.0 + i as f32 * 104.0;
        let write = b2 + 0.4 + i as f32 * 2.7;
        let r = ease_in_out(progress(t, write, 1.6));
        if r <= 0.0 {
            continue;
        }
        if r < 1.0 {
            pen_at = Some((880.0 + 560.0 * r, y));
        }
        let id = format!("ledger-line-{i}");
        let body = entry(870.0, y, parts, "#1c2a44");
        right.push(svgr!(<g>
            <clipPath id={id.clone()}><rect x="860" y={y - 40.0} width={600.0 * r} height="60" /></clipPath>
            <g clip-path={format!("url(#{id})")}>{body}</g>
        </g>));
        right.push(stamp(1340.0, y + 40.0, t, write + 1.8, -6.0 + i as f32 * 3.1));
    }
    let pen = pen_at.map_or_else(Svgr::default, |(x, y)| {
        svgr!(<g transform={format!("translate({} {}) rotate(34)", n(x), n(y))}>
            <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
            <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
            <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        </g>)
    });
    // the bent finger taps the page through line 3
    let hand_in = ramp(t, b3 - 0.6, 0.9) * (1.0 - ramp(t, a.beat_end(3) + 0.2, 0.8));
    let tap = if (b3..a.beat_end(3)).contains(&t) { ((t - b3) * 1.5 * PI).sin().max(0.0).powf(0.6) * 16.0 } else { 6.0 };
    let hand = if hand_in > 0.0 {
        svgr!(<g transform={format!("translate({} 0)", n(420.0 * (1.0 - hand_in)))}>
            <ellipse cx="1000" cy="408" rx={18.0 - tap * 0.6} ry="5" fill="#000000" opacity={0.18 * hand_in} />
            {finger(1000.0, 404.0, tap)}
        </g>)
    } else {
        Svgr::default()
    };
    let rules: String = (0..13).map(|i| format!("M170 {} H790 M850 {} H1470 ", 236 + i * 48, 222 + i * 48)).collect();
    let push = 1.0 + 0.05 * ease_in_out(progress(t, start, 15.0));
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2f2117" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.5" />
        <circle cx="120" cy="40" r={620.0 * lamp} fill="url(#glow-lamp)" opacity="0.5" />
        <g transform={format!("{} rotate(-1.2 810 400)", camera(push, 810.0, 400.0))}>
            <path d="M110 58 Q470 30 812 62 Q1150 30 1510 58 L1520 772 Q1150 744 812 772 Q470 744 100 772 Z" fill="#5b2b22" stroke={INK} stroke-width="3" />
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
            {pen}
            <path d="M808 64 C812 120 802 260 822 360 L812 366 C796 260 800 120 804 64 Z" fill="#8c1f1a" />
            {hand}
        </g>
    </g>)
}

/// A page turning over the spine at `sx`: `p` 0 lying right, 1 lying left.
fn turning_page(sx: f32, top: f32, bottom: f32, width: f32, p: f32) -> Svgr<'static> {
    let theta = p * PI;
    let ex = sx + width * theta.cos();
    let lift = theta.sin() * 46.0;
    let d = format!(
        "M{} {} Q{} {} {} {} L{} {} Q{} {} {} {} Z",
        n(sx),
        n(top),
        n((sx + ex) / 2.0),
        n(top - lift * 1.4),
        n(ex),
        n(top - lift),
        n(ex),
        n(bottom - lift * 0.5),
        n((sx + ex) / 2.0),
        n(bottom - lift * 0.9),
        n(sx),
        n(bottom)
    );
    let shade = 0.15 + 0.5 * theta.sin();
    let mut lines = String::new();
    if theta.cos().abs() > 0.25 {
        for k in 0..7 {
            let y = top + 40.0 + k as f32 * 36.0;
            let _ = write!(lines, "M{} {} L{} {} ", n(sx + (ex - sx) * 0.12), n(y - lift * 0.6), n(sx + (ex - sx) * 0.85), n(y - lift * 0.6));
        }
    }
    svgr!(<g>
        <path d={d.clone()} fill="#f2e7cd" stroke={INK} stroke-width="1.6" />
        <path d={d} fill="url(#hatch-1)" opacity={shade} />
        <path d={lines} stroke="#3d4a5e" stroke-width="2" opacity="0.35" />
    </g>)
}

fn compost(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(4) - 1.3;
    let gardener = cue(a, 4, 1);
    let flips_until = gardener + 0.5;
    let flipping = t < flips_until;
    let rate = 1.25;
    let phase = ((t - start) * rate).max(0.0);
    let p = if flipping { phase.fract() } else { 1.0 };
    let pages = if flipping { phase.floor() } else { ((flips_until - start) * rate).floor() };
    let count = 214.0 + pages * 287.0 + p * 287.0;
    let thick = 8.0 + pages.min(14.0) * 1.6;
    let shoot = ease_out(progress(t, gardener - 0.2, 4.0));
    let leaves = ease_out(progress(t, gardener + 1.6, 2.4));
    let glow = shoot * (0.6 + 0.2 * (t * 2.0).sin());
    let stem_top = (1318.0 - 6.0 * shoot, 498.0 - 92.0 * shoot);
    let stem = curve(&[(1322.0, 500.0), (1326.0, 500.0 - 40.0 * shoot), (1314.0, 500.0 - 70.0 * shoot), stem_top]);
    let leaf = |side: f32| {
        let s = leaves;
        format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(stem_top.0),
            n(stem_top.1),
            n(stem_top.0 + side * 16.0 * s),
            n(stem_top.1 - 26.0 * s),
            n(stem_top.0 + side * 36.0 * s),
            n(stem_top.1 - 14.0 * s),
            n(stem_top.0 + side * 22.0 * s),
            n(stem_top.1 + 4.0 * s),
            n(stem_top.0),
            n(stem_top.1)
        )
    };
    let push = 1.0 + 0.22 * ease_in_out(progress(t, gardener - 1.0, 5.0));
    let cam = camera(push, 1180.0, 420.0);
    // finished ledgers pile up on the desk as the pages turn
    let volumes = (1.0 + pages / 2.0).min(7.0) as usize;
    let covers = ["#5b2b22", "#3d4a2e", "#5a4330", "#2e3d4a"];
    let numerals = ["I", "II", "III", "IV", "V", "VI", "VII"];
    let vols: Vec<Svgr> = (0..volumes)
        .map(|v| {
            let y = 600.0 - (v as f32 + 1.0) * 30.0;
            let x = 800.0 + ((v * 37) % 13) as f32 - 6.0;
            svgr!(<g>
                <rect x={x} y={y} width="196" height="28" rx="2" fill={covers[v % 4]} stroke={INK} stroke-width="1.5" />
                <path d={format!("M{} {} V{} M{} {} V{}", n(x + 22.0), n(y + 2.0), n(y + 26.0), n(x + 174.0), n(y + 2.0), n(y + 26.0))} stroke="#c9a24e" stroke-width="2" />
                <text x={x + 98.0} y={y + 19.0} text-anchor="middle" font-family={SERIF_SC} font-size="13" letter-spacing="2" fill="#e6c574">{format!("Ledger · {}", numerals[v])}</text>
            </g>)
        })
        .collect();
    let mut stack = String::new();
    for k in 0..(thick as usize / 2) {
        let y = 640.0 + k as f32 * 2.0;
        let _ = write!(stack, "M238 {} Q465 {} 692 {} ", n(y + 52.0), n(y + 36.0), n(y + 52.0));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2f2117" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.5" />
        <g transform={cam}>
            <rect x="1040" y="60" width="520" height="400" fill="url(#sky-gold)" />
            {skyline(91, 1030.0, 1570.0, 460.0, 110.0, Era::Old, "#7a6a5a", "#000000", 0.0, t)}
            {cloud(1250.0 + t * 2.0, 150.0, 0.9, "#f3d9a8", 0.6)}
            <path d="M1040 60 H1560 V460 H1040 Z M1300 60 V460 M1040 260 H1560" fill="none" stroke="#1a130d" stroke-width="12" />
            <circle cx="1300" cy="300" r="460" fill="url(#glow-lamp)" opacity="0.35" />
            <rect x="1010" y="456" width="580" height="22" fill="#4a3526" stroke={INK} stroke-width="2" />
            <path d="M1260 456 L1270 500 L1376 500 L1386 456 Z" fill="#a8582f" stroke={INK} stroke-width="2" transform="translate(0 -44)" />
            <path d="M1252 404 H1394 V416 H1252 Z" fill="#b8643a" stroke={INK} stroke-width="2" />
            <ellipse cx="1323" cy="408" rx="64" ry="7" fill="#2b1d12" />
            <g transform="translate(0 -92)">
                <circle cx={stem_top.0} cy={stem_top.1} r={(120.0 * glow).max(1.0)} fill="url(#glow-green)" opacity={glow * 0.55} />
                <path d={stem} stroke={LEAF} stroke-width="5" stroke-linecap="round" fill="none" opacity={smooth(shoot * 3.0)} />
                <path d={leaf(1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.3" opacity={leaves} />
                <path d={leaf(-1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.3" opacity={leaves} />
            </g>
            <path d="M-20 560 H1640 V820 H-20 Z" fill="#4a3526" stroke={INK} stroke-width="2" />
            <path d="M-20 560 H1640 V820 H-20 Z" fill="url(#hatch-1)" opacity="0.4" />
            {vols}
            <path d="M196 704 L234 292 L696 292 L734 704 Z" fill="#4a3424" stroke={INK} stroke-width="2.5" />
            <path d="M196 704 L234 292 L696 292 L734 704 Z" fill="url(#hatch-2)" opacity="0.4" />
            <path d="M440 704 L452 800 L478 800 L490 704 Z" fill="#3a2a1d" stroke={INK} stroke-width="2" />
            <path d="M190 704 H740 V716 H190 Z" fill="#3a2a1d" stroke={INK} stroke-width="2" />
            <path d="M236 318 Q350 300 465 318 Q580 300 694 318 L702 692 Q580 678 465 694 Q350 678 228 692 Z" fill="#5b2b22" stroke={INK} stroke-width="2" />
            <path d={stack} stroke="#e8dcc0" stroke-width="1.2" fill="none" />
            <path d="M250 326 Q356 308 462 326 L462 682 Q356 668 244 682 Z" fill="#efe3c8" stroke={INK} stroke-width="1.6" />
            <path d="M468 326 Q574 308 680 326 L686 682 Q574 668 468 682 Z" fill="#f2e7cd" stroke={INK} stroke-width="1.6" />
            <path d="M432 322 L462 326 L462 682 L432 680 Z M468 326 L496 322 L496 680 L468 682 Z" fill="url(#hatch-1)" opacity="0.35" />
            <path d="M272 404 H440 M272 444 H428 M272 484 H440 M272 524 H420 M272 564 H436 M272 604 H410" stroke="#3d4a5e" stroke-width="2" opacity="0.3" />
            <path d="M490 364 H660 M490 404 H650 M490 444 H664 M490 484 H640 M490 524 H658 M490 564 H630" stroke="#3d4a5e" stroke-width="2" opacity="0.3" />
            <text x="356" y="370" text-anchor="middle" font-family={SCRIPT} font-size="30" fill="#1c2a44">{format!("No. {}", count as u32)}</text>
            <text x="590" y="640" text-anchor="middle" font-family={SERIF_SC} font-size="22" letter-spacing="4" fill={RED_INK} opacity="0.85" transform="rotate(-5 590 640)">"Failed"</text>
            {if flipping { turning_page(465.0, 326.0, 682.0, 216.0, p) } else { Svgr::default() }}
            <circle cx="140" cy="300" r="360" fill="url(#glow-lamp)" opacity="0.35" />
        </g>
    </g>)
}
