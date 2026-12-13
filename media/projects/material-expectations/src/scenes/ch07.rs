//! Chapter the Seventh: The Weighing.
//! A cold spring night: the shop with Mr. Thrum ill upstairs; the pellet cooled under frost;
//! its resistance falling and never reaching nothing; Mr. Glister's paper; and the Ledger.
use super::cut;
use crate::figures::{Figure, Kind};
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

const COLD: &str = "#cfe8ff";
const NIGHT_WALL: &str = "#1b2633";

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 6] = [
        (0.0, outside),
        (a.beat(1) - 0.2, bell_jar),
        (a.beat(3) - 0.2, graph),
        (a.beat(4) - 0.2, doorway),
        (a.beat(4) + 2.5, offer),
        (a.beat(6) - 0.2, refusal),
    ];
    cut(a.t, &shots, 1.0, a)
}

/// The front of the Assayer's shop between two warehouses, at night.
/// `upstairs` and `downstairs` are how lit the windows are (0..1).
fn shop_front(t: f32, upstairs: f32, downstairs: f32) -> Svgr<'static> {
    let candle = 0.75 + 0.25 * noise(t * 6.0, 13);
    svgr!(<g>
        <rect x="300" y="170" width="360" height="500" fill="#2a2226" stroke={INK} stroke-width="2.4" />
        <rect x="300" y="170" width="360" height="500" fill="url(#bricks)" opacity="0.3" />
        <path d="M380 420 h180 v250 h-180 Z" fill="#14100e" stroke={INK} stroke-width="2" />
        <rect x="1000" y="190" width="380" height="480" fill="#2a2226" stroke={INK} stroke-width="2.4" />
        <rect x="1000" y="190" width="380" height="480" fill="url(#bricks)" opacity="0.3" />
        <path d="M660 670 V110 L830 40 L1000 110 V670 Z" fill="#3a2d2a" stroke={INK} stroke-width="2.6" />
        <path d="M660 670 V110 L830 40 L1000 110 V670 Z" fill="url(#bricks)" opacity="0.3" />
        <path d="M660 670 V110 L830 40 L1000 110 V670 Z" fill="url(#hatch-2)" opacity="0.35" />
        <path d="M890 130 h60 v60 h-60 Z M710 230 h60 v80 h-60 Z M890 230 h60 v80 h-60 Z" fill="#141820" stroke={INK} stroke-width="2" />
        <rect x="710" y="130" width="60" height="60" fill={LAMP} opacity={0.6 * upstairs * candle} stroke={INK} stroke-width="2" />
        <circle cx="740" cy="160" r="70" fill="url(#glow-lamp)" opacity={0.45 * upstairs * candle} />
        <path d="M740 130 V190 M710 160 H770" stroke={INK} stroke-width="2.5" />
        <rect x="670" y="340" width="320" height="80" fill="#1c1410" stroke="#5a4320" stroke-width="3" />
        <text x="830" y="370" text-anchor="middle" font-family={DISPLAY_SC} font-size="20" letter-spacing="2" fill="#8a7240">"A. Thrum · Assayer"</text>
        <text x="830" y="402" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="18" fill="#8a7240">"We Weigh What the Machines Dream"</text>
        <circle cx="830" cy="490" r="220" fill="url(#glow-blue)" opacity={0.5 * downstairs} />
        <rect x="680" y="440" width="200" height="100" fill={mix("#141820", COLD, downstairs)} stroke={INK} stroke-width="2.6" />
        <clipPath id="ch07-window"><rect x="680" y="440" width="200" height="100" /></clipPath>
        <g clip-path="url(#ch07-window)" opacity={downstairs}>
            <path d="M680 520 H880 V540 H680 Z" fill="#41566e" />
            {Figure::new(Kind::Youth, 790.0, 600.0, 1.55).time(t).arm(0.35).seed(4).draw()}
            <path d="M716 520 V476 A26 22 0 0 1 768 476 V520 Z" fill="none" stroke="#7aa7c7" stroke-width="2" />
        </g>
        <path d="M780 440 V540 M680 490 H880" stroke={INK} stroke-width="3" />
        <path d="M900 670 V450 H970 V670 Z" fill="#1c1410" stroke={INK} stroke-width="2.4" />
    </g>)
}

/// Shot A: the shop at night; Mr. Thrum's candle upstairs, the cold light below.
fn outside(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    // "and so the weighing fell to me" starts 2.6 s into the line
    let push = ease_in_out(progress(t, b0 + 2.4, 3.2));
    let zoom = 1.0 + 0.06 * progress(t, 4.5, 6.0) + 0.6 * push;
    let cam = camera(zoom, 780.0, 490.0);
    let upstairs = 0.5 + 0.5 * window(t, b0 - 0.4, b0 + 2.6, 0.6);
    let fog: String = (0..5)
        .map(|i| {
            let y = 610.0 + i as f32 * 30.0;
            let x = -200.0 + (t * (10.0 + i as f32 * 4.0) + i as f32 * 300.0).rem_euclid(700.0);
            format!("M{} {} a520 18 0 1 0 1040 0 a520 18 0 1 0 -1040 0 Z ", n(x), n(y))
        })
        .collect();
    svgr!(<g>
        {sky("sky-night", 0.3)}
        {stars(71, 70, t, (0.0, 0.0, 1620.0, 300.0), "#dfe6f0")}
        <g transform={cam}>
            {moon(1450.0, 110.0, 30.0, 0.8)}
            {water(600.0, t, "water-night", "#56657a", &[(1450.0, "#cfd8e6"), (830.0, COLD)])}
            {shop_front(t, upstairs, 1.0)}
            <rect x="-200" y="670" width="2000" height="40" fill="#2a2a30" stroke={INK} stroke-width="2" />
            <rect x="-200" y="670" width="2000" height="40" fill="url(#stipple)" opacity="0.5" />
            <path d="M200 670 V430" stroke={INK} stroke-width="6" />
            <circle cx="200" cy="420" r="70" fill="url(#glow-white)" opacity="0.5" />
            <rect x="188" y="404" width="24" height="22" fill="#e9f4ff" stroke={INK} stroke-width="2" />
            <path d={fog} fill="#9fb0c4" opacity="0.06" />
        </g>
    </g>)
}

/// Frost growing up over the glass of the bell jar, `grow` 0..1.
fn frost(grow: f32) -> Svgr<'static> {
    let mut d = String::new();
    let mut rng = Rng::new(707);
    for k in 0..12 {
        let x0 = 668.0 + k as f32 * 26.0 + rng.range(-6.0, 6.0);
        let len = rng.range(60.0, 150.0) * grow;
        if len < 2.0 {
            continue;
        }
        let lean = rng.range(-0.35, 0.35);
        let (mut x, mut y) = (x0, 558.0);
        let steps = 6;
        for s in 0..steps {
            let seg = len / steps as f32;
            let nx = x + lean * seg;
            let ny = y - seg;
            let _ = write!(d, "M{} {} L{} {} ", n(x), n(y), n(nx), n(ny));
            let side = seg * 0.6 * (1.0 - s as f32 / steps as f32);
            let _ = write!(d, "M{} {} l{} {} M{} {} l{} {} ", n(nx), n(ny), n(-side * 0.8), n(-side * 0.6), n(nx), n(ny), n(side * 0.8), n(-side * 0.6));
            x = nx;
            y = ny;
        }
    }
    let haze = 0.3 * grow;
    svgr!(<g>
        <rect x="640" y={560.0 - 260.0 * grow} width="340" height={260.0 * grow + 1.0} fill="url(#ch07-haze)" opacity={haze} />
        <path d={d} stroke="#f2fbff" stroke-width="1.1" stroke-linecap="round" fill="none" opacity={0.42 * clamp01(grow * 3.0)} />
    </g>)
}

/// Shot B: the pellet cooled under the bell jar; it lifts at one corner, like an iron filing.
fn bell_jar(t: f32, a: &Art) -> Svgr<'static> {
    let (b1, b2) = (a.beat(1), a.beat(2));
    // phrases: "until frost bloomed upon the glass" +1.4 s, "and set it on the magnet" +4.1 s;
    // "at one corner" +1.2 s, "the way a common iron filing lifts" +2.4 s, "and no more" +5.0 s
    let pour = window(t, b1 - 0.4, b1 + 4.0, 0.6);
    let grow = ease_out(progress(t, b1 + 1.3, 3.6));
    let lower = ease_in_out(progress(t, b1 + 4.0, 1.3));
    let tongs = 1.0 - ramp(t, b1 + 5.4, 0.6);
    let tilt = 16.0 * ease_out(progress(t, b2 + 0.1, 1.6));
    let filing = 13.0 * ease_out(progress(t, b2 + 2.4, 1.0)) + 20.0;
    let filing_glow = window(t, b2 + 2.3, b2 + 5.4, 0.4);
    let tags = ramp(t, b2 + 2.4, 0.6);
    let pellet_y = lerp(430.0, 508.0, lower);
    let zoom = 1.0 + 1.25 * ease_in_out(progress(t, b2 - 0.5, 1.4));
    let cam = camera(zoom, 830.0, 520.0);
    // vapour spilling over the dewar's lip and across the bench
    let mut vapour = Vec::new();
    for i in 0..14 {
        let life = ((t * 0.32 + i as f32 / 14.0).fract()) * pour.max(0.15);
        let x = 330.0 + life * 420.0 + noise(life * 4.0 + i as f32, 3) * 30.0;
        let y = 300.0 + life * 230.0 - (life * 3.0).sin() * 20.0;
        let r = 18.0 + life * 60.0;
        let o = (1.0 - life) * smooth(life * 5.0) * 0.38 * pour.max(0.2);
        vapour.push(svgr!(<circle cx={x} cy={y} r={r} fill="#eef6ff" opacity={o} />));
    }
    svgr!(<g>
        <defs>
            <linearGradient id="ch07-haze" x1="0" y1="1" x2="0" y2="0">
                <stop offset="0" stop-color="#f2fbff" stop-opacity="1" />
                <stop offset="1" stop-color="#f2fbff" stop-opacity="0" />
            </linearGradient>
        </defs>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT_WALL} />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.45" />
        <g transform={cam}>
        <circle cx="820" cy="120" r="640" fill="url(#glow-white)" opacity="0.28" />
        <rect x="-10" y="560" width="1640" height="252" fill="#3a3a40" stroke={INK} stroke-width="2.4" />
        <rect x="-10" y="560" width="1640" height="252" fill="url(#hatch-2)" opacity="0.4" />
        <rect x="200" y="290" width="150" height="270" rx="16" fill="#9aa4ad" stroke={INK} stroke-width="2.4" />
        <path d="M222 300 V550 M246 300 V550" stroke="#e8f0f6" stroke-width="5" opacity="0.6" />
        <rect x="190" y="276" width="170" height="26" rx="8" fill="#7c868f" stroke={INK} stroke-width="2.2" />
        <path d="M352 300 Q392 296 400 320" stroke="#7c868f" stroke-width="12" fill="none" stroke-linecap="round" />
        <rect x="222" y="420" width="106" height="44" fill="#efe3c8" stroke={INK} stroke-width="1.2" />
        <text x="275" y="440" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="15" fill={INK}>"Nitrogen, liquid"</text>
        <text x="275" y="458" text-anchor="middle" font-family={MONO} font-size="13" fill={INK}>"77 K"</text>
        {vapour}
        <ellipse cx="810" cy="560" rx="170" ry="16" fill="#000000" opacity="0.25" />
        <path d="M750 560 V524 H870 V560 Z" fill="#b8bcc2" stroke={INK} stroke-width="2" />
        <path d="M750 524 H810 V560 H750 Z" fill={RED_INK} opacity="0.85" />
        <ellipse cx="810" cy="524" rx="60" ry="10" fill="#d6d9dd" stroke={INK} stroke-width="2" />
        <g transform={format!("rotate({:.1} 852 516)", -filing)}>
            <path d="M852 516 L894 512 L895 518 L853 520 Z" fill="#2b2b2b" stroke={INK} stroke-width="1" />
        </g>
        <circle cx="874" cy="500" r="40" fill="url(#glow-white)" opacity={0.6 * filing_glow} />
        <g transform={format!("rotate({:.1} 786 {})", -tilt, n(pellet_y + 8.0))}>
            <path d={format!("M786 {} v8 a24 8 0 0 0 48 0 v-8 Z", n(pellet_y))} fill="#7d7b78" stroke={INK} stroke-width="1.6" />
            <ellipse cx="810" cy={pellet_y} rx="24" ry="8" fill="#9c9a96" stroke={INK} stroke-width="1.6" />
        </g>
        <g opacity={tongs}>
            <path d={format!("M790 {} L770 {} M830 {} L850 {}", n(pellet_y - 4.0), n(pellet_y - 260.0), n(pellet_y - 4.0), n(pellet_y - 260.0))} stroke="#5c6670" stroke-width="7" stroke-linecap="round" />
        </g>
        <g opacity={tags}>
            <path d="M770 506 Q700 470 640 470" stroke={INK} stroke-width="1" fill="none" />
            <rect x="540" y="452" width="104" height="34" fill="#efe3c8" stroke={INK} stroke-width="1.2" transform="rotate(-6 592 469)" />
            <text x="592" y="475" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="17" fill={INK} transform="rotate(-6 592 469)">"Glisterium"</text>
            <path d="M890 504 Q960 470 1010 470" stroke={INK} stroke-width="1" fill="none" />
            <rect x="1006" y="452" width="112" height="34" fill="#efe3c8" stroke={INK} stroke-width="1.2" transform="rotate(5 1062 469)" />
            <text x="1062" y="475" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="17" fill={INK} transform="rotate(5 1062 469)">"an iron filing"</text>
        </g>
        <path d="M650 560 V390 A160 140 0 0 1 970 390 V560 Z" fill="#cfe8ff" opacity="0.16" stroke={INK} stroke-width="2.6" />
        <clipPath id="ch07-bell"><path d="M650 560 V390 A160 140 0 0 1 970 390 V560 Z" /></clipPath>
        <g clip-path="url(#ch07-bell)">{frost(grow)}</g>
        <path d="M676 540 V400 A132 116 0 0 1 760 286" stroke="#ffffff" stroke-width="6" fill="none" opacity="0.35" />
        <path d="M790 252 h40 v-22 h-40 Z" fill="#9aa4ad" stroke={INK} stroke-width="2" />
        <circle cx="810" cy="222" r="12" fill="#9aa4ad" stroke={INK} stroke-width="2" />
        </g>
    </g>)
}

/// The resistance curve: y on the plate for temperature position x (warm right, cold left).
fn resistance(x: f32) -> f32 {
    let sig = |v: f32| 1.0 / (1.0 + (-v).exp());
    200.0
        + 185.0 * sig((1050.0 - x) / 38.0)
        + 125.0 * sig((800.0 - x) / 34.0)
        + 75.0 * sig((615.0 - x) / 30.0)
        + 30.0 * (1.0 - (-(540.0 - x).max(0.0) / 120.0).exp())
}

/// Where the pen is at scene second `t`, keyed to "fall; and fall; and fall; and never".
fn pen_x(t: f32, b3: f32) -> f32 {
    // offsets from the start of the line, measured on the narration
    let keys = [
        (0.0, 1450.0),
        (1.35, 1140.0),
        (2.5, 930.0),
        (2.92, 900.0),
        (3.6, 720.0),
        (3.9, 700.0),
        (4.58, 540.0),
        (4.9, 520.0),
        (6.8, 230.0),
    ];
    let s = t - b3;
    if s <= 0.0 {
        return 1450.0;
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if s <= b.0 {
            let u = smooth((s - a.0) / (b.0 - a.0));
            return lerp(a.1, b.1, u);
        }
    }
    230.0
}

/// Shot C: the graph that falls, and falls, and falls, and never reaches nothing.
fn graph(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let head = pen_x(t, b3);
    let mut d = String::new();
    let mut x = 1450.0;
    let mut first = true;
    while x >= head {
        let _ = write!(d, "{}{} {} ", if first { "M" } else { "L" }, n(x), n(resistance(x)));
        first = false;
        x -= 6.0;
    }
    let _ = write!(d, "L{} {}", n(head), n(resistance(head)));
    let never = ramp(t, b3 + 5.4, 0.6);
    let nothing = ramp(t, b3 + 5.9, 0.6);
    let gap_end = resistance(232.0);
    let pen_opacity = ramp(t, b3 - 0.35, 0.3) * (1.0 - ramp(t, b3 + 6.9, 0.45));
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#f2ecda" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#graph-paper)" opacity="0.8" />
        <text x="230" y="76" font-family={SERIF} font-style="italic" font-size="34" fill={INK}>"Sample I, Glisterium. — Resistance as it cooled."</text>
        <path d="M200 110 V700 H1490" stroke={INK} stroke-width="3" fill="none" />
        <path d="M192 124 L200 108 L208 124 M1476 692 L1492 700 L1476 708" stroke={INK} stroke-width="3" fill="none" />
        <text x="150" y="400" text-anchor="middle" font-family={SERIF_SC} font-size="24" letter-spacing="4" fill={INK} transform="rotate(-90 150 400)">"Resistance"</text>
        <text x="845" y="748" text-anchor="middle" font-family={SERIF_SC} font-size="24" letter-spacing="4" fill={INK}>"Temperature"</text>
        <text x="230" y="748" font-family={SERIF} font-style="italic" font-size="22" fill={INK_SOFT}>"colder"</text>
        <text x="1460" y="748" text-anchor="end" font-family={SERIF} font-style="italic" font-size="22" fill={INK_SOFT}>"warmer"</text>
        <path d="M200 700 H1490" stroke={RED_INK} stroke-width="2.5" stroke-dasharray="10 8" opacity={0.35 + 0.65 * nothing} />
        <path d={d} stroke="#1c2a44" stroke-width="4.5" fill="none" stroke-linecap="round" stroke-linejoin="round" />
        <g opacity={never}>
            <path d={format!("M262 {} V690 M254 {} L262 {} L270 {} M254 682 L262 694 L270 682", n(gap_end + 6.0), n(gap_end + 16.0), n(gap_end + 4.0), n(gap_end + 16.0))} stroke={RED_INK} stroke-width="2.4" fill="none" />
        </g>
        <text x="300" y="676" font-family={SCRIPT} font-size="40" fill={RED_INK} opacity={nothing}>"nothing"</text>
        <g transform={format!("translate({} {}) rotate(34)", n(head), n(resistance(head)))} opacity={pen_opacity}>
            <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
            <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
            <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        </g>
    </g>)
}

/// Shot D1: the shop door opens on the night; Mr. Glister in the doorway.
fn doorway(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let open = ease_in_out(progress(t, b4 - 0.2, 1.2));
    let door_w = 150.0 * (1.0 - open * 0.85);
    let enter = ramp(t, b4 + 0.4, 0.8);
    let turn = t > b4 + 1.2;
    let lamp = 0.85 + 0.15 * noise(t * 4.0, 2);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT_WALL} />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.4" />
        <rect x="-10" y="640" width="1640" height="172" fill="#1a1c22" stroke={INK} stroke-width="2" />
        <rect x="560" y="180" width="300" height="460" fill="#0f1218" stroke={INK} stroke-width="3" />
        <g opacity={open}>
            <rect x="570" y="190" width="280" height="450" fill="#9fb7cf" />
            <rect x="570" y="190" width="280" height="450" fill="url(#hatch-h)" opacity="0.25" />
            <circle cx="780" cy="260" r="160" fill="url(#glow-white)" opacity={0.8 * lamp} />
            <path d="M790 640 V300" stroke="#3a4350" stroke-width="7" />
            <rect x="776" y="270" width="28" height="30" fill="#ffffff" stroke="#3a4350" stroke-width="2" />
            <path d="M570 560 H850" stroke="#6b7c90" stroke-width="2" />
            <path d={format!("M600 640 L560 812 L{} 812 L{} 640 Z", n(560.0 + 260.0 * enter), n(600.0 + 60.0 * enter))} fill="#9fb7cf" opacity="0.35" />
        </g>
        <path d={format!("M570 190 h{} v450 h-{} Z", n(door_w), n(door_w))} fill="#3a2a1c" stroke={INK} stroke-width="2.4" />
        <path d={format!("M560 640 L{} 812 L{} 812 L700 640 Z", n(560.0 - 60.0 * enter), n(820.0 - 30.0 * enter))} fill="#000000" opacity={0.45 * enter} />
        <g opacity={enter}>
            {Figure::new(Kind::Gent, 700.0, 640.0, 3.4).fill("#100c0a").time(t).arm(0.1).seed(7).draw()}
        </g>
        <rect x="980" y="520" width="660" height="40" fill="#3a3a40" stroke={INK} stroke-width="2" />
        <path d="M1100 520 V400 A90 80 0 0 1 1280 400 V520 Z" fill="#cfe8ff" opacity="0.14" stroke={INK} stroke-width="2" />
        <circle cx="1190" cy="500" r="200" fill="url(#glow-blue)" opacity="0.25" />
        {Figure::new(Kind::Youth, 1400.0, 812.0, 4.2).time(t).flip(turn).arm(0.15).seed(4).draw()}
    </g>)
}

/// Shot D2: the paper laid on the bench, its sum, the pen, and the shadow over it.
fn offer(t: f32, a: &Art) -> Svgr<'static> {
    let (b4, b5) = (a.beat(4), a.beat(5));
    // "and laid a paper on the bench" +2.7 s, "with a sum upon it" +4.8 s;
    // "Only sign" at line 5, "Who will ever know?" +2.3 s
    let slide = ease_out(progress(t, b4 + 2.5, 1.4));
    let px = lerp(-560.0, 520.0, slide);
    let glove = ramp(t, b4 + 2.3, 0.4) * (1.0 - ramp(t, b4 + 4.3, 0.6)) + window(t, b5 - 0.3, b5 + 1.8, 0.4);
    let glove_x = if t < b5 - 0.5 { px + 40.0 } else { lerp(1150.0, 1010.0, ease_in_out(progress(t, b5, 1.2))) };
    let glove_y = if t < b5 - 0.5 { 460.0 } else { 560.0 };
    let sum = ramp(t, b4 + 4.8, 0.6);
    let pen_shift = ease_in_out(progress(t, b5, 1.2));
    let shade = ramp(t, b5 + 2.2, 1.2);
    let candle = 0.85 + 0.15 * noise(t * 7.0, 17);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#4a3424" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.45" />
        <path d="M-10 160 H1640 M-10 330 H1640 M-10 500 H1640 M-10 670 H1640" stroke={INK} stroke-width="1.5" opacity="0.4" />
        <circle cx="1400" cy="120" r="420" fill="url(#glow-lamp)" opacity={0.5 * candle} />
        <circle cx="1400" cy="120" r="160" fill="url(#glow-blue)" opacity="0.2" />
        <rect x="1386" y="96" width="28" height="80" fill="#efe3c8" stroke={INK} stroke-width="1.6" />
        <path d={format!("M1400 96 q-9 -16 0 -{} q9 {} 0 {} Z", n(34.0 * candle), n(18.0 * candle), n(16.0 * candle))} fill={LAMP} stroke={LAMP_DEEP} stroke-width="1" />
        <g transform={format!("translate({} 0)", n(px))}>
            <rect x="0" y="120" width="560" height="560" fill="#f4ebd3" stroke={INK} stroke-width="2.2" />
            <rect x="16" y="136" width="528" height="528" fill="none" stroke={GOLD_DEEP} stroke-width="2.5" />
            <rect x="24" y="144" width="512" height="512" fill="none" stroke={GOLD_DEEP} stroke-width="1" />
            <text x="280" y="214" text-anchor="middle" font-family={SERIF_SC} font-size="22" letter-spacing="3" fill={INK}>"Promissory Note"</text>
            <text x="280" y="272" text-anchor="middle" font-family={SCRIPT} font-size="34" fill="#1c2a44">"Pay to Mr. Thallium Fenn"</text>
            <text x="280" y="318" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="22" fill={INK_SOFT}>"the sum of"</text>
            <circle cx="280" cy="372" r="170" fill="url(#glow-gold)" opacity={0.5 * sum} />
            <text x="280" y="384" text-anchor="middle" font-family={SCRIPT} font-size="54" fill={mix("#1c2a44", GOLD_DEEP, sum)}>"Two Million Pounds"</text>
            <text x="280" y="436" text-anchor="middle" font-family={CANON} font-size="34" fill={INK}>"£2,000,000"</text>
            <text x="280" y="482" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="19" fill={INK_SOFT}>"for the Assayer’s seal upon Glisterium"</text>
            <path d="M300 600 H510" stroke={INK} stroke-width="1.4" />
            <text x="405" y="622" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="16" fill={INK_SOFT}>"sign here"</text>
            <text x="60" y="598" font-family={SCRIPT} font-size="36" fill="#1c2a44">"Q. Glister"</text>
            <path d="M58 608 C120 620 190 590 240 612" stroke="#1c2a44" stroke-width="1.6" fill="none" />
        </g>
        <path d="M1150 560 a50 22 0 1 0 100 0 v-46 a50 22 0 1 0 -100 0 Z" fill="#1c2026" stroke={INK} stroke-width="2.2" />
        <ellipse cx="1200" cy="514" rx="50" ry="22" fill="#2a2f38" stroke={INK} stroke-width="2" />
        <ellipse cx="1200" cy="514" rx="22" ry="9" fill="#0c0c10" />
        <g transform={format!("translate({} {}) rotate({:.1})", n(lerp(1200.0, 1040.0, pen_shift)), n(lerp(510.0, 600.0, pen_shift)), lerp(20.0, 58.0, pen_shift))}>
            <path d="M-3.5 -26 L3.5 -26 L3 -200 L-3 -200 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
            <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
            <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        </g>
        <g transform={format!("translate({} {})", n(glove_x), n(glove_y))} opacity={clamp01(glove)}>
            <path d="M0 0 C-20 -30 -10 -60 30 -60 L120 -50 L150 -20 L150 20 L40 30 C10 30 0 20 0 0 Z" fill="#141014" stroke={INK} stroke-width="2" />
            <path d="M150 -24 H420 V24 H150 Z" fill="#2a1e2a" stroke={INK} stroke-width="2" />
            <circle cx="160" cy="0" r="7" fill={GOLD} stroke={INK} stroke-width="1.2" />
        </g>
        <g opacity={0.55 * shade}>
            <path d={format!("M{} -20 L{} -20 L{} 240 C{} 300 {} 330 {} 330 L{} 330 C{} 330 {} 300 {} 240 Z", n(560.0), n(740.0), n(760.0), n(800.0), n(820.0), n(900.0), n(400.0), n(480.0), n(500.0), n(540.0))} fill="#000000" />
        </g>
    </g>)
}

/// Shot E: Tally pushes the paper away; on the shelf, the Ledger glows.
fn refusal(t: f32, a: &Art) -> Svgr<'static> {
    let b6 = a.beat(6);
    // "And so would the Ledger." begins 1.8 s into the line
    let push = ease_in_out(progress(t, b6 - 0.1, 1.3));
    let fall = ease_in(progress(t, b6 + 1.1, 0.8));
    let paper_x = lerp(900.0, 560.0, push) - 60.0 * fall;
    let paper_y = 542.0 + 200.0 * fall;
    let paper_rot = -55.0 * fall;
    let ledger = ramp(t, b6 + 1.6, 1.0);
    let leave = ramp(t, b6 + 2.8, 1.4);
    let pulse = 0.85 + 0.15 * (t * 2.0).sin();
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT_WALL} />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.4" />
        <rect x="-10" y="-10" width="1640" height="812" fill="#7a5320" opacity={0.35 * ledger} />
        <circle cx="1250" cy="200" r={420.0 + 80.0 * ledger} fill="url(#glow-gold)" opacity={0.9 * ledger * pulse} />
        <path d="M980 300 H1560" stroke="#4a3424" stroke-width="12" />
        <rect x="1010" y="236" width="44" height="64" fill="#3d5a7a" stroke={INK} stroke-width="1.6" />
        <rect x="1058" y="226" width="40" height="74" fill="#6b2a24" stroke={INK} stroke-width="1.6" />
        <rect x="1160" y="200" width="180" height="100" rx="6" fill={mix("#5a3a1e", "#a8742a", ledger)} stroke={INK} stroke-width="2.4" />
        <path d="M1172 212 H1328 M1172 288 H1328" stroke={GOLD} stroke-width="3" />
        <text x="1250" y="262" text-anchor="middle" font-family={DISPLAY_SC} font-size="26" letter-spacing="3" fill={mix("#c9a85a", "#fff2c4", ledger)}>"Ledger"</text>
        <rect x="1360" y="240" width="50" height="60" fill="#4a5a3a" stroke={INK} stroke-width="1.6" />
        <rect x="-10" y="640" width="1640" height="172" fill="#2a2420" stroke={INK} stroke-width="2" />
        <rect x="-10" y="640" width="1640" height="172" fill="url(#hatch-3)" opacity="0.4" />
        <g opacity={1.0 - leave}>
            <path d="M120 560 V160 H360 V560" fill="#9fb7cf" opacity="0.25" />
            <g transform={format!("translate(250 0) scale({:.3} 1) translate(-250 0)", (std::f32::consts::PI * smooth(progress(t, b6 + 2.45, 0.32))).cos())}>
                {Figure::new(Kind::Gent, 250.0, 560.0, 2.6).fill("#100c0a").time(t).seed(7).draw()}
            </g>
        </g>
        {Figure::new(Kind::Youth, 1080.0, 820.0, 4.6).time(t).arm(0.38 * (1.0 - 0.4 * fall) + 0.1).flip(true).seed(4).draw()}
        <rect x="560" y="548" width="1100" height="14" fill="#6b4a2e" stroke={INK} stroke-width="2" />
        <rect x="580" y="562" width="1060" height="90" fill="#4a3424" stroke={INK} stroke-width="2" />
        <rect x="580" y="562" width="1060" height="90" fill="url(#hatch-2)" opacity="0.4" />
        <g transform={format!("translate({} {}) rotate({:.1})", n(paper_x), n(paper_y), paper_rot)}>
            <path d="M-90 -6 L90 -6 L96 6 L-84 6 Z" fill="#f4ebd3" stroke={INK} stroke-width="1.6" />
            <path d="M-70 -1 H60" stroke={GOLD_DEEP} stroke-width="1" />
        </g>
    </g>)
}
