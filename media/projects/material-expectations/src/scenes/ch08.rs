//! Chapter the Eighth: Failed.
//! The red word in the Ledger; letters to every newspaper; the papers spin in as the
//! bubble bursts; a stone, worse words, Selenium walking away; the fall that stops; and
//! Mr. Thrum's last winter, by one candle.
use super::cut;
use crate::figures::{Figure, Kind};
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 7] = [
        (0.0, ledger),
        (cue(a, 0, 1) - 0.1, envelopes),
        (a.beat(1) - 0.2, newspapers),
        (a.beat(2) - 0.1, window),
        (a.beat(3) - 0.2, chart),
        (a.beat(4) - 0.3, rooftops),
        (cue(a, 4, 1) - 0.3, deathbed),
    ];
    cut(a.t, &shots, 1.1, a)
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

/// A dip pen, its nib at (x, y).
fn pen(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate(34)", n(x), n(y))} opacity={opacity}>
        <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
        <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L0 -18" stroke={INK} stroke-width="0.6" />
    </g>)
}

/// A candle on its dish, the flame's base at (x, y); `k` shrinks the flame to nothing.
pub(crate) fn candle(x: f32, y: f32, t: f32, k: f32, seed: u32) -> Svgr<'static> {
    let sway = noise(t * 3.0, seed) * 3.0;
    let tall = (34.0 + noise(t * 9.0, seed + 1) * 4.0) * k;
    let flame = format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
        n(x - 7.0 * k),
        n(y),
        n(x - 9.0 * k),
        n(y - tall * 0.5),
        n(x + sway - 2.0),
        n(y - tall * 0.8),
        n(x + sway),
        n(y - tall),
        n(x + sway + 2.0),
        n(y - tall * 0.8),
        n(x + 9.0 * k),
        n(y - tall * 0.5),
        n(x + 7.0 * k),
        n(y)
    );
    let inner = format!("M{} {} Q{} {} {} {} Q{} {} {} {} Z", n(x - 3.0 * k), n(y), n(x), n(y - tall * 0.6), n(x + 3.0 * k), n(y), n(x), n(y + 3.0 * k), n(x - 3.0 * k), n(y));
    svgr!(<g>
        <rect x={x - 12.0} y={y + 8.0} width="24" height="92" fill="#eee5cf" stroke={INK} stroke-width="1.5" />
        <path d={format!("M{} {} q4 8 0 16", n(x + 9.0), n(y + 12.0))} stroke="#e2d7bd" stroke-width="4" fill="none" />
        <path d={format!("M{} {} v-8", n(x), n(y + 8.0))} stroke={INK} stroke-width="1.6" />
        <ellipse cx={x} cy={y + 102.0} rx="40" ry="9" fill="#8a6a34" stroke={INK} stroke-width="1.6" />
        <path d={flame} fill="#ffcf6e" opacity={k} />
        <path d={inner} fill="#fff6dc" opacity={k} />
    </g>)
}

fn ledger(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    let write = ease_in_out(progress(t, b0 + 1.0, 2.8));
    let flourish = ease_out(progress(t, b0 + 3.9, 0.9));
    let blot = ramp(t, b0 + 4.7, 0.25);
    let push = 1.0 + 0.08 * ease_in_out(progress(t, 4.5, 9.0));
    let flick = 0.88 + 0.12 * noise(t * 7.0, 3);
    let rules: String = (0..13).map(|i| format!("M352 {} H1268 ", 160 + i * 46)).collect();
    let pen_on = if write > 0.0 && write < 1.0 { 1.0 } else { 0.0 };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a1d13" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.55" />
        <circle cx="150" cy="230" r={680.0 * flick} fill="url(#glow-lamp)" opacity="0.5" />
        {candle(150.0, 262.0, t, 1.0, 5)}
        <g transform={camera(push, 880.0, 560.0)}>
            <g transform="rotate(-2.2 810 410)">
                <path d="M346 70 Q810 50 1290 70 L1290 788 Q810 770 346 788 Z" fill="#000000" opacity="0.35" transform="translate(14 12)" />
                <path d="M330 56 Q810 36 1276 56 L1276 774 Q810 756 330 774 Z" fill="#efe3c8" stroke={INK} stroke-width="2" />
                <path d="M330 56 L372 54 L372 772 L330 774 Z" fill="url(#hatch-1)" opacity="0.4" />
                <path d={rules} stroke="#93a5ad" stroke-width="1" opacity="0.55" />
                <path d="M430 118 V770 M1124 118 V770" stroke="#b0453a" stroke-width="1" opacity="0.45" />
                <text x="810" y="104" text-anchor="middle" font-family={SCRIPT} font-size="46" fill={INK}>"The Ledger"</text>
                <text x="810" y="136" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="21" fill={INK_SOFT}>"A. Thrum, Assayer of Predicted Matter · Spring, 2048"</text>
                <g font-family={SCRIPT} font-size="25" fill="#3d4a5e" opacity="0.85">
                    <text x="360" y="200">"9,412"</text><text x="446" y="200">"Sodium–iron cell · Brack & Daughters"</text><text x="1134" y="200">"true"</text>
                    <text x="360" y="246">"9,413"</text><text x="446" y="246">"Perovskite paint, batch 7 · Leeds"</text><text x="1134" y="246">"failed"</text>
                    <text x="360" y="292">"9,414"</text><text x="446" y="292">"Crystal sponge, cage 41 · Cairo"</text><text x="1134" y="292">"true"</text>
                </g>
                <g font-family={SCRIPT} fill="#1c2a44">
                    <text x="360" y="338" font-size="25">"9,415"</text>
                    <text x="446" y="338" font-size="30">"Glisterium · Mr. Q. Glister"</text>
                    <text x="470" y="384" font-size="24">"magnet: lifts at one corner only, as iron does"</text>
                    <text x="470" y="430" font-size="24">"resistance at 77 K: falls, and falls, but never to nothing"</text>
                </g>
                <clipPath id="ch08-failed"><rect x="500" y="440" width={(760.0 * write).max(0.01)} height="250" /></clipPath>
                <g transform="rotate(-4 520 610)">
                    <text x="520" y="610" font-family={CANON} font-style="italic" font-size="160" letter-spacing="6" fill={RED_INK} clip-path="url(#ch08-failed)">"FAILED"</text>
                    <path d="M520 646 C700 660 900 636 1060 626 C1160 620 1226 610 1196 592 C1170 578 1128 612 1186 630" stroke={RED_INK} stroke-width="5" fill="none" stroke-linecap="round" stroke-dasharray="1400" stroke-dashoffset={1400.0 * (1.0 - flourish)} />
                    <g opacity={blot}>
                        <circle cx="1218" cy="560" r={9.0 * blot.max(0.05)} fill={RED_INK} />
                        <circle cx="1232" cy="552" r={3.5 * blot.max(0.05)} fill={RED_INK} />
                        <circle cx="1206" cy="574" r={2.5 * blot.max(0.05)} fill={RED_INK} />
                    </g>
                    {pen(520.0 + 690.0 * write, 600.0 - 20.0 * (write * 9.0).sin().abs(), pen_on)}
                </g>
            </g>
        </g>
    </g>)
}

/// An envelope with paper wings, flapping.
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

fn envelopes(t: f32, a: &Art) -> Svgr<'static> {
    let c = cue(a, 0, 1);
    let flick = 0.88 + 0.12 * noise(t * 7.0, 3);
    let mut birds = Vec::new();
    for i in 0..16u64 {
        let mut rng = Rng::new(800 + i);
        let launch = c - 0.7 + i as f32 * 0.2 + rng.f() * 0.1;
        let span = 3.0 + rng.f();
        let p = progress(t, launch, span);
        if p <= 0.0 {
            continue;
        }
        let x0 = rng.range(420.0, 900.0);
        let tx = rng.range(380.0, 1260.0);
        let ty = rng.range(140.0, 380.0);
        let e = ease_out(p);
        let arc = 4.0 * e * (1.0 - e);
        let x = lerp(x0, tx, e) + (t * 2.3 + i as f32).sin() * 12.0 * (1.0 - e);
        let y = lerp(880.0, ty, e) - 110.0 * arc;
        let s = lerp(2.6, 0.3, e.powf(0.7));
        let flap = (t * (11.0 + rng.f() * 4.0) + i as f32 * 1.7).sin();
        let tilt = (tx - x0).signum() * 14.0 * (1.0 - e) + noise(t + i as f32, 4) * 9.0;
        let o = 1.0 - 0.5 * ramp(p, 0.75, 0.25);
        birds.push(envelope_bird(x, y, s, tilt, flap, o));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#1b140f" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.55" />
        <clipPath id="ch08-window"><rect x="330" y="60" width="960" height="600" /></clipPath>
        <g clip-path="url(#ch08-window)">
            {sky("sky-night", 0.25)}
            {stars(81, 70, t, (330.0, 60.0, 960.0, 300.0), "#f3ead2")}
            {moon(1150.0, 165.0, 30.0, 0.8)}
            {cloud(520.0 + t * 2.0, 150.0, 0.9, "#26303b", 0.85)}
            {skyline(88, 300.0, 1330.0, 662.0, 250.0, Era::Old, "#1b2129", LAMP, 0.45, t)}
            {smoke(520.0, 470.0, t, 4, 0.5, "#3a4049", 0.3)}
        </g>
        <path d="M330 60 L250 96 L250 628 L330 660 Z" fill="#20303f" stroke="#3a2a1c" stroke-width="12" />
        <path d="M330 60 L250 96 L250 628 L330 660 Z" fill="none" stroke={INK} stroke-width="2" />
        <path d="M290 78 L290 644 M250 360 L330 360" stroke="#3a2a1c" stroke-width="7" />
        <path d="M262 140 L318 190 M262 420 L318 470" stroke="#e8f0f6" stroke-width="2" opacity="0.15" />
        <path d="M1290 60 L1370 96 L1370 628 L1290 660 Z" fill="#20303f" stroke="#3a2a1c" stroke-width="12" />
        <path d="M1290 60 L1370 96 L1370 628 L1290 660 Z" fill="none" stroke={INK} stroke-width="2" />
        <path d="M1330 78 L1330 644 M1290 360 L1370 360" stroke="#3a2a1c" stroke-width="7" />
        <rect x="330" y="60" width="960" height="600" fill="none" stroke="#3a2a1c" stroke-width="20" />
        <rect x="320" y="50" width="980" height="620" fill="none" stroke={INK} stroke-width="2" />
        <rect x="290" y="660" width="1040" height="26" fill="#3d2b1b" stroke={INK} stroke-width="2" />
        <rect x="-10" y="712" width="1640" height="90" fill="#2c1f15" stroke={INK} stroke-width="2" />
        <rect x="-10" y="712" width="1640" height="90" fill="url(#hatch-2)" opacity="0.5" />
        <circle cx="150" cy="560" r={560.0 * flick} fill="url(#glow-lamp)" opacity="0.45" />
        {candle(150.0, 596.0, t, 1.0, 6)}
        {birds}
    </g>)
}

/// The share price of Glisterium: the bubble, the crash and the level that held,
/// as unit points (u across, v up).
const PRICE_RISE: [(f32, f32); 10] = [
    (0.0, 0.08), (0.08, 0.09), (0.16, 0.11), (0.25, 0.15), (0.33, 0.2), (0.4, 0.29), (0.46, 0.42), (0.51, 0.6), (0.55, 0.8), (0.58, 0.95),
];
const PRICE_CRASH: [(f32, f32); 7] = [(0.58, 0.95), (0.6, 0.88), (0.62, 0.66), (0.64, 0.42), (0.66, 0.24), (0.68, 0.14), (0.7, 0.115)];
const PRICE_FLAT: [(f32, f32); 7] = [(0.7, 0.115), (0.73, 0.1), (0.76, 0.108), (0.8, 0.1), (0.86, 0.102), (0.93, 0.1), (1.0, 0.1)];

/// The price line in the box (x, y, w, h): rise and crash and flat drawn to their fractions.
fn price_line(bx: (f32, f32, f32, f32), rise: f32, crash: f32, flat: f32) -> String {
    let map = |p: &(f32, f32)| (bx.0 + p.0 * bx.2, bx.1 + bx.3 - p.1 * bx.3);
    let mut pts: Vec<(f32, f32)> = partial(&PRICE_RISE.iter().map(map).collect::<Vec<_>>(), rise);
    if rise >= 1.0 {
        pts.extend(partial(&PRICE_CRASH.iter().map(map).collect::<Vec<_>>(), crash).into_iter().skip(1));
        if crash >= 1.0 {
            pts.extend(partial(&PRICE_FLAT.iter().map(map).collect::<Vec<_>>(), flat).into_iter().skip(1));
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

fn newspapers(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let crash = ease_in(progress(t, b1 - 0.4, 2.4));
    let price = 1240.0 * (1.0 - 0.9 * crash);
    let board_box = (120.0, 150.0, 1380.0, 520.0);
    let line = price_line(board_box, 1.0, crash, 0.0);
    let papers: [(f32, f32, f32, f32, &'static str, &'static str, &'static str, u64); 3] = [
        (b1 - 0.5, 520.0, 290.0, -8.0, "The London Lattice", "Glisterium Fails Assay", "The young assayer's ledger: the resistance never reached nothing", 1),
        (b1 + 0.35, 1090.0, 410.0, 7.0, "The Evening Crucible", "Bubble Bursts", "Half the city holds paper now worth less than the paper", 2),
        (b1 + 1.1, 830.0, 590.0, -3.0, "The Daily Assay", "Shares in Freefall", "Mr. Glister is not at home to callers", 3),
    ];
    let mut drawn = Vec::new();
    for (start, x, y, angle, masthead, headline, sub, seed) in papers {
        let p = ease_out(progress(t, start, 0.85));
        if p <= 0.0 {
            continue;
        }
        let settle = (1.0 - ramp(t, start + 0.85, 0.4)) * ((t - start) * 18.0).sin() * 0.02 * f32::from(p >= 1.0);
        let spin = angle + (1.0 - p) * 600.0;
        let s = (0.05 + 0.95 * p) * (1.0 + settle) * 0.95;
        drawn.push(svgr!(<g transform={format!("translate({} {}) rotate({}) scale({:.3})", n(x), n(y), n(spin), s)}>
            {newspaper(masthead, headline, sub, seed)}
        </g>));
    }
    let arrows: String = (0..3)
        .map(|i| format!("M{} 88 l16 0 l-8 18 Z ", 1430 + i * 26))
        .collect();
    let arrows_on = ramp(crash, 0.05, 0.1);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#16201b" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.22" />
        <rect x="60" y="40" width="1500" height="712" fill="none" stroke="#5a4128" stroke-width="16" />
        <path d="M120 670 H1500 M120 150 V670" stroke="#c9cfc4" stroke-width="2" opacity="0.6" />
        <path d={line} stroke="#f1efe6" stroke-width="4" fill="none" stroke-linejoin="round" opacity="0.9" />
        <text x="130" y="110" font-family={MONO} font-size="30" fill="#f1efe6" opacity="0.85">{format!("GLISTERIUM  Q.G.&CO.  £{:.0}", price)}</text>
        <path d={arrows} fill="#e0533e" opacity={0.9 * arrows_on} />
        {drawn}
    </g>)
}

/// A letter through the letterbox; some carry worse words.
fn letter(x: f32, y: f32, angle: f32, i: u64) -> Svgr<'static> {
    let words = match i {
        3 => "SHAME",
        7 => "you RUINED us",
        11 => "LIAR",
        _ => "",
    };
    let scrawl = if i % 3 == 1 {
        svgr!(<path d="M-22 -4 q6 -6 12 0 t12 0 t12 0 M-18 6 q5 -5 10 0 t10 0" stroke={RED_INK} stroke-width="1.6" fill="none" />)
    } else {
        Svgr::default()
    };
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <rect x="-36" y="-22" width="72" height="44" fill="#ece4d0" stroke={INK} stroke-width="1.4" />
        <path d="M-36 -22 L0 2 L36 -22" fill="none" stroke={INK} stroke-width="0.9" opacity="0.6" />
        {scrawl}
        <text x="0" y="14" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="14" fill={RED_INK}>{words}</text>
    </g>)
}

fn window(t: f32, a: &Art) -> Svgr<'static> {
    let b2 = a.beat(2);
    let c2 = cue(a, 2, 1);
    let hit = b2 + 2.3;
    let shake = if t > hit && t < hit + 0.45 { (1.0 - (t - hit) / 0.45) * 8.0 } else { 0.0 };
    let jitter = format!("translate({:.1} {:.1})", shake * (t * 90.0).sin(), shake * (t * 71.0).cos());
    let flick = 0.88 + 0.12 * noise(t * 7.0, 9);
    // the stone, flying in from the street
    let fly = progress(t, hit - 0.35, 0.35);
    let stone = if fly > 0.0 && fly < 1.0 {
        svgr!(<circle cx={lerp(300.0, 450.0, fly)} cy={lerp(520.0, 300.0, fly) - 60.0 * (4.0 * fly * (1.0 - fly))} r={3.0 + 9.0 * fly} fill="#2a2520" stroke={INK} stroke-width="1" />)
    } else {
        Svgr::default()
    };
    // cracks radiating from the hole
    let grow = ease_out(progress(t, hit, 0.28));
    let mut cracks = String::new();
    if grow > 0.0 {
        let mut rng = Rng::new(404);
        let (cx, cy) = (450.0, 300.0);
        let mut rays = Vec::new();
        for k in 0..9 {
            let ang = k as f32 / 9.0 * std::f32::consts::TAU + rng.range(-0.25, 0.25);
            let len = rng.range(110.0, 300.0) * grow;
            rays.push(ang);
            let _ = write!(cracks, "M{} {}", n(cx), n(cy));
            for s in 1..=4 {
                let r = len * s as f32 / 4.0;
                let a2 = ang + rng.range(-0.16, 0.16);
                let _ = write!(cracks, " L{} {}", n(cx + a2.cos() * r), n(cy + a2.sin() * r));
            }
            let _ = write!(cracks, " ");
        }
        for ring in [42.0, 96.0] {
            for k in 0..9 {
                if rng.f() > 0.75 {
                    continue;
                }
                let a0 = rays[k];
                let a1 = rays[(k + 1) % 9] + if k == 8 { std::f32::consts::TAU } else { 0.0 };
                let r = ring * grow;
                let _ = write!(cracks, "M{} {} L{} {} ", n(cx + a0.cos() * r), n(cy + a0.sin() * r), n(cx + ((a0 + a1) / 2.0).cos() * r * 1.08), n(cy + ((a0 + a1) / 2.0).sin() * r * 1.08));
                let _ = write!(cracks, "L{} {} ", n(cx + a1.cos() * r), n(cy + a1.sin() * r));
            }
        }
    }
    let hole = if grow > 0.0 {
        svgr!(<path d={blob(&[(438.0, 290.0), (452.0, 284.0), (463.0, 293.0), (460.0, 309.0), (446.0, 313.0), (437.0, 304.0)])} fill="#0e0b08" opacity={grow} />)
    } else {
        Svgr::default()
    };
    // Selenium walks away along the street; the leaves fall; a year passes
    let walk = progress(t, c2 + 1.6, 4.6);
    let selenium = if walk > 0.0 && walk < 1.0 {
        Figure::new(Kind::Woman, lerp(200.0, 860.0, walk), 596.0, 1.9).time(t).walk(t * 5.5).fill("#1a1410").draw()
    } else {
        Svgr::default()
    };
    let fall = ramp(t, c2 + 2.4, 1.5);
    let mut leaves = String::new();
    let mut leaves2 = String::new();
    if fall > 0.0 {
        let mut rng = Rng::new(1717);
        for i in 0..30 {
            let x0 = rng.range(110.0, 790.0);
            let speed = rng.range(40.0, 75.0);
            let y = (rng.f() * 520.0 + (t - c2) * speed).rem_euclid(540.0) + 90.0;
            let x = x0 + (t * 1.3 + i as f32).sin() * 24.0;
            let ang = t * rng.range(60.0, 180.0) + rng.f() * 360.0;
            let (s, c) = ang.to_radians().sin_cos();
            let target = if i % 2 == 0 { &mut leaves } else { &mut leaves2 };
            let _ = write!(target, "M{} {} l{} {} l{} {} l{} {} Z ", n(x - 7.0 * c), n(y - 7.0 * s), n(7.0 * c - 3.0 * s), n(7.0 * s + 3.0 * c), n(7.0 * c + 3.0 * s), n(7.0 * s - 3.0 * c), n(-7.0 * c + 3.0 * s), n(-7.0 * s - 3.0 * c));
        }
    }
    // letters through the letterbox, piling on the mat
    let mut letters = Vec::new();
    for i in 0..14u64 {
        let mut rng = Rng::new(900 + i);
        let start = c2 - 0.3 + i as f32 * 0.38 + rng.f() * 0.12;
        let p = progress(t, start, 0.95);
        if p <= 0.0 {
            continue;
        }
        let rest = (rng.range(1030.0, 1290.0), rng.range(660.0, 712.0) - i as f32 * 2.0, rng.range(-50.0, 50.0));
        let slot = (1150.0, 404.0);
        let (x, y, ang) = if p < 0.3 {
            (slot.0, slot.1 + 6.0 + 18.0 * (p / 0.3), 0.0)
        } else {
            let e = ease_in((p - 0.3) / 0.7);
            (lerp(slot.0, rest.0, e), lerp(slot.1 + 24.0, rest.1, e), rest.2 * e)
        };
        letters.push(letter(x, y, ang, i));
    }
    svgr!(<g transform={jitter}>
        <rect x="-20" y="-20" width="1660" height="832" fill="#231911" />
        <rect x="-20" y="-20" width="1660" height="832" fill="url(#hatch-3)" opacity="0.5" />
        <rect x="-20" y="650" width="1660" height="170" fill="#2d2015" />
        <path d="M-20 680 H1640 M-20 716 H1640 M-20 756 H1640" stroke={INK} stroke-width="1.5" opacity="0.6" />
        <clipPath id="ch08-street"><rect x="130" y="116" width="620" height="484" /></clipPath>
        <g clip-path="url(#ch08-street)">
            {sky("sky-dusk", 0.2)}
            {skyline(57, 90.0, 800.0, 560.0, 230.0, Era::Old, "#3a3034", LAMP, 0.4, t)}
            <rect x="100" y="552" width="700" height="60" fill="#4a4038" />
            <rect x="100" y="552" width="700" height="60" fill="url(#stipple)" opacity="0.5" />
            <path d="M690 552 V420" stroke={INK} stroke-width="5" />
            <circle cx="690" cy="412" r="60" fill="url(#glow-lamp)" opacity="0.6" />
            <rect x="680" y="402" width="20" height="16" fill={LAMP} stroke={INK} stroke-width="2" />
            {selenium}
            <path d={leaves} fill="#c0662a" stroke={INK} stroke-width="0.6" opacity={fall} />
            <path d={leaves2} fill="#c99a2e" stroke={INK} stroke-width="0.6" opacity={fall} />
            {stone}
            <path d="M160 140 L330 600 M420 116 L560 600" stroke="#ffffff" stroke-width="14" opacity="0.05" />
            <path d={cracks} stroke="#f4f1ea" stroke-width="1.6" fill="none" opacity="0.9" />
            {hole}
        </g>
        <path d="M130 358 H750 M337 116 V600 M543 116 V600" stroke="#3a2a1c" stroke-width="9" />
        <rect x="120" y="106" width="640" height="504" fill="none" stroke="#3a2a1c" stroke-width="22" />
        <rect x="106" y="92" width="668" height="532" fill="none" stroke={INK} stroke-width="2" />
        <rect x="96" y="610" width="688" height="22" fill="#3d2b1b" stroke={INK} stroke-width="2" />
        <rect x="820" y="520" width="150" height="160" fill="#3a2819" stroke={INK} stroke-width="2" />
        <rect x="820" y="520" width="150" height="160" fill="url(#hatch-2)" opacity="0.5" />
        <circle cx="880" cy="470" r={300.0 * flick} fill="url(#glow-lamp)" opacity="0.45" />
        <path d="M868 506 h24 l-4 -30 h-16 Z" fill="#7e6a3c" stroke={INK} stroke-width="1.5" />
        <ellipse cx="880" cy="470" rx="9" ry="14" fill="#ffd98a" opacity={flick} />
        <rect x="1010" y="130" width="300" height="530" fill="#4a3220" stroke={INK} stroke-width="2.5" />
        <rect x="1010" y="130" width="300" height="530" fill="url(#hatch-2)" opacity="0.45" />
        <rect x="1040" y="160" width="240" height="190" fill="none" stroke={INK} stroke-width="2" />
        <rect x="1040" y="440" width="240" height="190" fill="none" stroke={INK} stroke-width="2" />
        <rect x="1095" y="392" width="110" height="22" rx="3" fill="#b8913f" stroke={INK} stroke-width="2" />
        <rect x="1105" y="399" width="90" height="8" fill="#0e0b08" />
        <circle cx="1040" cy="410" r="9" fill="#b8913f" stroke={INK} stroke-width="1.5" />
        <rect x="1000" y="650" width="320" height="22" fill="#5c4a2c" stroke={INK} stroke-width="1.5" />
        {shelves(t)}
        {letters}
    </g>)
}

/// Shelves of the assay shop, with jars of crystals catching the lamp.
fn shelves(t: f32) -> Svgr<'static> {
    let mut rng = Rng::new(3131);
    let mut jars = Vec::new();
    for row in 0..3 {
        let y = 250.0 + row as f32 * 140.0;
        let mut x = 1380.0;
        while x < 1600.0 {
            let w = rng.range(26.0, 40.0);
            let h = rng.range(44.0, 78.0);
            let tint = *rng.pick(&["#6f8f9a", "#8a7a4a", "#5f7a5a", "#8a5a4a", "#7a7f96"]);
            let glint = 0.25 + 0.2 * noise(t * 0.8 + x, 7);
            jars.push(svgr!(<g>
                <rect x={x} y={y - h} width={w} height={h} rx="5" fill={tint} opacity="0.55" stroke={INK} stroke-width="1.5" />
                <rect x={x + 4.0} y={y - h - 8.0} width={w - 8.0} height="9" fill="#3b2817" stroke={INK} stroke-width="1.2" />
                <rect x={x + 5.0} y={y - h + 8.0} width="4" height={h - 18.0} fill="#ffffff" opacity={glint} />
            </g>));
            x += w + rng.range(8.0, 16.0);
        }
        jars.push(svgr!(<rect x="1366" y={y} width="260" height="12" fill="#3b2817" stroke={INK} stroke-width="1.5" />));
    }
    Svgr::from(jars)
}

fn chart(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let flat = ease_in_out(progress(t, b3 + 0.2, 2.6));
    let hand = ramp(t, b3 + 2.3, 0.6);
    let bx = (170.0, 110.0, 1300.0, 560.0);
    let line = price_line(bx, 1.0, 1.0, flat);
    let floor_y = bx.1 + bx.3 - 0.1 * bx.3;
    let bob = (t * 3.0).sin() * 6.0;
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#efe5cc" />
        <rect x="170" y="110" width="1300" height="560" fill="url(#graph-paper)" opacity="0.8" />
        <rect x="170" y="110" width="1300" height="560" fill="none" stroke={INK} stroke-width="2" />
        <text x="820" y="72" text-anchor="middle" font-family={SERIF_SC} font-size="30" letter-spacing="4" fill={INK}>"Glisterium Shares · Spring, 2048"</text>
        <g font-family={SERIF} font-size="22" fill={INK_SOFT} text-anchor="end">
            <text x="158" y="118">"£1,200"</text>
            <text x="158" y="258">"£900"</text>
            <text x="158" y="398">"£600"</text>
            <text x="158" y="538">"£300"</text>
            <text x="158" y="676">"£0"</text>
        </g>
        <text x="1470" y="708" text-anchor="end" font-family={SERIF} font-style="italic" font-size="24" fill={INK_SOFT}>"weeks"</text>
        <path d={line} stroke={INK} stroke-width="4" fill="none" stroke-linejoin="round" stroke-linecap="round" />
        <g opacity={hand}>
            <path d={format!("M170 {floor_y} H1470")} stroke={RED_INK} stroke-width="2" stroke-dasharray="10 8" opacity="0.8" />
            <text x="1270" y={floor_y - 40.0} text-anchor="middle" font-family={SCRIPT} font-size="40" fill={RED_INK}>"and went no further"</text>
            <g transform={format!("translate({} {}) rotate(-90) scale(1.3)", n(1258.0), n(floor_y + 172.0 + bob))}>
                <rect x="0" y="8" width="22" height="34" fill="#f3ecda" stroke={INK} stroke-width="2" />
                <path d="M7 8 V42 M14 8 V42" stroke={INK} stroke-width="1" />
                <path d={blob(&[(22.0, 10.0), (46.0, 6.0), (60.0, 11.0), (64.0, 25.0), (58.0, 40.0), (32.0, 43.0), (22.0, 37.0)])} fill="#f3ecda" stroke={INK} stroke-width="2" />
                <rect x="56" y="10" width="64" height="12" rx="6" fill="#f3ecda" stroke={INK} stroke-width="2" />
                <ellipse cx="62" cy="28" rx="9" ry="4.8" fill="#f3ecda" stroke={INK} stroke-width="1.6" />
                <ellipse cx="60" cy="35" rx="8" ry="4.5" fill="#f3ecda" stroke={INK} stroke-width="1.6" />
                <ellipse cx="55" cy="41" rx="7" ry="4" fill="#f3ecda" stroke={INK} stroke-width="1.6" />
            </g>
        </g>
    </g>)
}

/// A gabled house of the Lime Street terrace, its front wall from `x` to `x + w`.
fn house(x: f32, w: f32, wall_top: f32, peak: f32, lit: Option<f32>, seed: u64, t: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let roof = format!("M{} {} L{} {} L{} {} Z", n(x - 8.0), n(wall_top), n(x + w / 2.0), n(peak), n(x + w + 8.0), n(wall_top));
    let snow = format!("M{} {} L{} {} L{} {}", n(x - 6.0), n(wall_top - 2.0), n(x + w / 2.0), n(peak - 2.0), n(x + w + 6.0), n(wall_top - 2.0));
    let chim_x = x + w * rng.range(0.2, 0.7);
    let chim_top = peak + (chim_x - (x + w / 2.0)).abs() / (w / 2.0) * (wall_top - peak) - 46.0;
    let mut windows = String::new();
    let mut sills = String::new();
    let cols = ((w - 30.0) / 52.0).max(1.0) as usize;
    for c in 0..cols {
        let wx = x + 22.0 + c as f32 * ((w - 44.0) / cols as f32) + 6.0;
        for row in 0..3 {
            let wy = wall_top + 34.0 + row as f32 * 110.0;
            let _ = write!(windows, "M{} {} h30 v52 h-30 Z ", n(wx), n(wy));
            let _ = write!(sills, "M{} {} h38 ", n(wx - 4.0), n(wy + 54.0));
        }
    }
    let lit_window = lit.map_or_else(Svgr::default, |flick| {
        let wx = x + w / 2.0 - 30.0;
        let wy = wall_top + 30.0;
        svgr!(<g>
            <circle cx={wx + 30.0} cy={wy + 40.0} r={150.0 * flick} fill="url(#glow-lamp)" opacity="0.7" />
            <rect x={wx} y={wy} width="60" height="78" fill={LAMP} opacity={0.75 + 0.25 * flick} stroke={INK} stroke-width="2.5" />
            <path d={format!("M{} {} V{} M{} {} H{}", n(wx + 30.0), n(wy), n(wy + 78.0), n(wx), n(wy + 39.0), n(wx + 60.0))} stroke={INK} stroke-width="3" />
            <path d={format!("M{} {} q10 30 0 78 M{} {} q-10 30 0 78", n(wx + 4.0), n(wy), n(wx + 56.0), n(wy))} stroke="#7a3a22" stroke-width="7" fill="none" opacity="0.8" />
        </g>)
    });
    let smoke_on = rng.f() > 0.35;
    let plume = if smoke_on { smoke(chim_x + 14.0, chim_top, t, seed as u32, 0.45, "#5a6069", 0.32) } else { Svgr::default() };
    svgr!(<g>
        {plume}
        <rect x={chim_x} y={chim_top} width="28" height="70" fill="#2a2420" stroke={INK} stroke-width="1.5" />
        <rect x={chim_x - 3.0} y={chim_top - 6.0} width="34" height="8" fill="#e9eef3" />
        <rect x={x} y={wall_top} width={w} height={900.0 - wall_top} fill="#2b2520" stroke={INK} stroke-width="2" />
        <rect x={x} y={wall_top} width={w} height={900.0 - wall_top} fill="url(#bricks)" opacity="0.22" />
        <rect x={x} y={wall_top} width={w} height={900.0 - wall_top} fill="url(#hatch-2)" opacity="0.5" />
        <path d={windows} fill="#141922" stroke={INK} stroke-width="1.8" />
        <path d={sills} stroke="#e9eef3" stroke-width="4" stroke-linecap="round" />
        {lit_window}
        <path d={roof.clone()} fill="#1f242c" stroke={INK} stroke-width="2" />
        <path d={roof} fill="url(#hatch-2)" opacity="0.45" />
        <path d={snow} stroke="#e9eef3" stroke-width="8" fill="none" stroke-linecap="round" stroke-linejoin="round" />
    </g>)
}

fn rooftops(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let push = 1.0 + 0.32 * ease_in_out(progress(t, b4 - 0.6, 6.5));
    let flick = 0.82 + 0.18 * noise(t * 7.0, 21);
    let specs: [(f32, f32, f32, f32, u64); 9] = [
        (-80.0, 190.0, 470.0, 380.0, 1),
        (104.0, 160.0, 430.0, 350.0, 2),
        (258.0, 210.0, 492.0, 396.0, 3),
        (462.0, 176.0, 446.0, 372.0, 4),
        (632.0, 0.0, 0.0, 0.0, 0),
        (928.0, 186.0, 452.0, 370.0, 6),
        (1108.0, 214.0, 488.0, 392.0, 7),
        (1316.0, 170.0, 430.0, 352.0, 8),
        (1480.0, 220.0, 476.0, 384.0, 9),
    ];
    let mut houses = Vec::new();
    for (x, w, top, peak, seed) in specs {
        if w > 0.0 {
            houses.push(house(x, w, top, peak, None, seed, t));
        }
    }
    let shop = house(640.0, 290.0, 380.0, 268.0, Some(flick), 5, t);
    svgr!(<g>
        {sky("sky-night", 0.28)}
        <g transform={camera(push, 785.0, 450.0)}>
            {stars(48, 60, t, (0.0, 0.0, 1620.0, 300.0), "#dfe6ee")}
            {moon(1330.0, 120.0, 34.0, 0.8)}
            {cloud(1250.0 + t * 3.0, 160.0, 1.2, "#26303b", 0.8)}
            {skyline(61, -40.0, 1680.0, 420.0, 170.0, Era::Old, "#1a1f27", "#e9c27a", 0.25, t)}
            {houses}
            {shop}
        </g>
        {precipitation(77, 240, t, Fall::Snow, "#eef2f6", 0.85)}
    </g>)
}

fn deathbed(t: f32, a: &Art) -> Svgr<'static> {
    let c1 = cue(a, 4, 1);
    let out_t = a.beat_end(4) + 0.3;
    let flame_k = 1.0 - ease_in(progress(t, out_t, 0.5));
    let glow_k = 1.0 - ease_in_out(progress(t, out_t, 0.9));
    let smoke_p = progress(t, out_t + 0.15, 2.2);
    let flick = 0.85 + 0.15 * noise(t * 8.0, 11);
    // the Ledger passes from his hand into mine
    let lift = ease_in_out(progress(t, c1 - 1.4, 1.5));
    let give = ease_in_out(progress(t, c1 + 0.4, 1.4));
    let drop = ease_in_out(progress(t, c1 + 2.0, 1.8));
    let rest = (540.0, 536.0);
    let reach = (622.0, 476.0);
    let tally_hand = (654.0, 462.0);
    let held = (lerp(rest.0, reach.0, lift), lerp(rest.1, reach.1, lift));
    let hand = (lerp(held.0, 536.0, drop), lerp(held.1, 540.0, drop));
    let book = (lerp(held.0 + 10.0, tally_hand.0, give), lerp(held.1 - 4.0, tally_hand.1, give));
    let book_angle = lerp(-14.0, 8.0, give);
    let shoulder = (446.0, 482.0);
    let arm = format!("M{} {} Q{} {} {} {}", n(shoulder.0), n(shoulder.1), n((shoulder.0 + hand.0) / 2.0), n(shoulder.1 - 6.0 - 26.0 * lift * (1.0 - drop)), n(hand.0), n(hand.1));
    let smoke_curl = if smoke_p > 0.0 && smoke_p < 1.0 {
        let pts: Vec<(f32, f32)> = (0..22)
            .map(|k| {
                let kf = k as f32;
                (126.0 + (kf * 0.55 + t * 1.6).sin() * 3.0 * kf / 6.0, 444.0 - kf * 11.0 * smoke_p.powf(0.6))
            })
            .collect();
        svgr!(<path d={curve(&pts)} stroke="#b9c2cc" stroke-width="2.4" fill="none" opacity={(1.0 - smoke_p) * 0.8} />)
    } else {
        Svgr::default()
    };
    // Mr. Thrum propped on his pillows, in profile toward me, in his nightcap
    let pillow = blob(&[(272.0, 566.0), (270.0, 470.0), (296.0, 418.0), (346.0, 404.0), (384.0, 430.0), (380.0, 520.0), (352.0, 572.0)]);
    let torso = blob(&[(380.0, 472.0), (420.0, 462.0), (452.0, 476.0), (464.0, 520.0), (460.0, 566.0), (392.0, 572.0), (372.0, 522.0)]);
    let whiskers = blob(&[(440.0, 446.0), (454.0, 442.0), (466.0, 448.0), (464.0, 464.0), (452.0, 474.0), (440.0, 466.0)]);
    let nightcap = blob(&[(460.0, 414.0), (446.0, 397.0), (422.0, 394.0), (404.0, 404.0), (394.0, 424.0), (380.0, 448.0), (366.0, 468.0), (372.0, 444.0), (386.0, 412.0), (404.0, 398.0), (430.0, 392.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#1d1610" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.5" />
        <rect x="-10" y="700" width="1640" height="110" fill="#271b12" />
        <path d="M-10 730 H1640 M-10 764 H1640" stroke={INK} stroke-width="1.5" opacity="0.6" />
        <g transform={camera(1.16 + 0.05 * progress(t, c1 - 1.5, 8.0), 300.0, 520.0)}>
        <circle cx="720" cy="250" r="420" fill="url(#glow-blue)" opacity="0.22" />
        <clipPath id="ch08-snow"><rect x="560" y="90" width="320" height="320" /></clipPath>
        <g clip-path="url(#ch08-snow)">
            <rect x="560" y="90" width="320" height="320" fill="#22344a" />
            {moon(820.0, 150.0, 22.0, 0.8)}
            {precipitation(91, 110, t, Fall::Snow, "#eef2f6", 0.9)}
        </g>
        <path d="M560 250 H880 M720 90 V410" stroke="#3a2a1c" stroke-width="9" />
        <rect x="553" y="83" width="334" height="334" fill="none" stroke="#3a2a1c" stroke-width="14" />
        <rect x="544" y="74" width="352" height="352" fill="none" stroke={INK} stroke-width="2" />
        {Figure::new(Kind::Youth, 760.0, 702.0, 4.4).flip(true).time(t).arm(0.25).draw()}
        <circle cx="126" cy="437" r={(720.0 * flick * glow_k).max(1.0)} fill="url(#glow-lamp)" opacity={0.75 * glow_k} />
        <rect x="40" y="542" width="170" height="16" fill="#3b2817" stroke={INK} stroke-width="2" />
        <path d="M58 558 V700 M192 558 V700" stroke="#3b2817" stroke-width="9" />
        <g fill="none" stroke="#c8b07a" stroke-width="2">
            <circle cx="170" cy="534" r="7" />
            <circle cx="188" cy="534" r="7" />
            <path d="M177 534 h4" />
        </g>
        {candle(126.0, 434.0, t, flame_k, 13)}
        {smoke_curl}
        <path d="M206 700 V330 Q236 286 266 330 V700 Z" fill="#3b2817" stroke={INK} stroke-width="2.5" />
        <path d="M206 700 V330 Q236 286 266 330 V700 Z" fill="url(#hatch-2)" opacity="0.4" />
        <path d="M1078 700 V452 Q1098 430 1118 452 V700 Z" fill="#3b2817" stroke={INK} stroke-width="2.5" />
        <rect x="240" y="600" width="870" height="52" fill="#3b2817" stroke={INK} stroke-width="2" />
        <path d={pillow.clone()} fill="#e8e0cc" stroke={INK} stroke-width="2" />
        <path d={pillow} fill="url(#hatch-1)" opacity="0.3" />
        <path d={torso} fill="#d9cfb8" stroke={INK} stroke-width="1.8" />
        <path d="M404 470 C410 500 408 530 400 560 M430 470 C436 490 438 510 436 530" stroke={INK} stroke-width="1" fill="none" opacity="0.5" />
        <circle cx="432" cy="428" r="28" fill={INK} />
        <circle cx="432" cy="428" r="28" fill="none" stroke="#d98f45" stroke-width="2.2" opacity={0.5 * glow_k} />
        <path d="M456 418 L470 434 L456 440 Z" fill={INK} />
        <path d={whiskers} fill="#efe6d2" stroke={INK} stroke-width="1" />
        <path d={nightcap} fill="#ddd3bd" stroke={INK} stroke-width="1.6" />
        <path d="M398 420 C404 408 420 400 440 400" stroke="#9a5a3a" stroke-width="4" fill="none" />
        <circle cx="366" cy="472" r="7" fill="#ddd3bd" stroke={INK} stroke-width="1.4" />
        <path d={blob(&[(300.0, 602.0), (420.0, 522.0), (560.0, 508.0), (720.0, 502.0), (860.0, 512.0), (980.0, 530.0), (1060.0, 548.0), (1100.0, 602.0)])} fill="#55584a" stroke={INK} stroke-width="2" />
        <path d={blob(&[(300.0, 602.0), (420.0, 522.0), (560.0, 508.0), (720.0, 502.0), (860.0, 512.0), (980.0, 530.0), (1060.0, 548.0), (1100.0, 602.0)])} fill="url(#hatch-1)" opacity="0.45" />
        <path d="M470 560 C560 540 650 548 720 560 M760 540 C840 530 920 540 990 560 M560 590 C640 578 760 580 860 592" stroke={INK} stroke-width="1.2" fill="none" opacity="0.6" />
        <path d={arm.clone()} stroke={INK} stroke-width="22" fill="none" stroke-linecap="round" />
        <path d={arm} stroke="#d9cfb8" stroke-width="17" fill="none" stroke-linecap="round" />
        <g transform={format!("translate({} {}) rotate({})", n(book.0), n(book.1), n(book_angle))}>
            <rect x="-46" y="-30" width="92" height="60" rx="3" fill="#5a2a1f" stroke={INK} stroke-width="2" />
            <rect x="-46" y="21" width="92" height="9" fill="#e8dcc0" stroke={INK} stroke-width="1" />
            <rect x="-37" y="-22" width="74" height="38" fill="none" stroke="#c9a24a" stroke-width="1.6" />
            <text x="0" y="1" text-anchor="middle" font-family={SERIF_SC} font-size="12" fill="#d9b864">"Ledger"</text>
        </g>
        <circle cx={hand.0} cy={hand.1} r="9.5" fill={INK} />
        </g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#05070a" opacity={(1.0 - glow_k) * 0.45} />
    </g>)
}
