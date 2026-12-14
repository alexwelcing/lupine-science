//! Section one: in which I am named by a machine.
//! Canvey Marsh on a night of sleet. The night porter of the Municipal Intake finds a battery
//! crate on the steps with a child in it; the Algorithm names the child; the porter writes
//! the name in the register and passes his remark; a green shoot comes up through the step.
use super::cut;
use crate::cast::people::{Place, PORTER};
use crate::cast::rig::{self, Arm, Hand, Leg, Pose};
use crate::cast::wear;
use crate::scenery::{self, Fall};
use crate::sets::land::{self, Era, Sky};
use crate::style::*;
use crate::{Art, book};
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 6] = [
        (0.0, marsh),
        (cue(a, 1, 1) - 0.3, steps),
        (a.beat(2) - 0.2, machine),
        (a.beat(4) - 0.3, register),
        (cue(a, 4, 1) - 0.2, remark),
        (a.beat(5) - 0.2, shoot),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// Start of caption cue `c` of narration line `line`, in scene seconds.
fn cue(a: &Art, line: usize, c: usize) -> f32 {
    a.timing.lines.get(line).and_then(|l| l.cues.get(c)).map_or_else(|| a.beat(line), |c| c.start)
}

// ------------------------------------------------------------------------------ props

/// A storm lantern hanging from its ring at (x, y).
fn lantern(x: f32, y: f32, s: f32, t: f32, seed: u32) -> Svgr<'static> {
    let flicker = 0.86 + 0.14 * noise(t * 7.0, seed);
    let swing = noise(t * 0.9, seed + 3) * 5.0;
    svgr!(<g transform={format!("translate({} {}) scale({s}) rotate({:.1})", n(x), n(y), swing)}>
        <circle cx="0" cy="22" r={74.0 * flicker} fill="url(#glow-lamp)" opacity="0.85" />
        <path d="M-6 7 Q0 -5 6 7" stroke={INK} stroke-width="1.6" fill="none" />
        <circle cx="0" cy="-1" r="2.2" fill="none" stroke={INK} stroke-width="1.2" />
        <path d="M-9 10 L9 10 L5 4 L-5 4 Z" fill="#2e2b26" stroke={INK} stroke-width="1.2" />
        <rect x="-3" y="1" width="6" height="3" fill="#2e2b26" stroke={INK} stroke-width="0.8" />
        <rect x="-8" y="10" width="16" height="22" fill={LAMP} opacity={0.85 * flicker} />
        <ellipse cx="0" cy="23" rx="2.8" ry={5.6 * flicker} fill="#fff3c8" />
        <path d="M-8 10 V32 M8 10 V32 M-2.6 10 V32 M2.6 10 V32" stroke="#2e2b26" stroke-width="1.4" />
        <path d="M-8 10 H8 M-8 32 H8" stroke="#2e2b26" stroke-width="1.6" />
        <path d="M-10 32 L10 32 L8 37 L-8 37 Z" fill="#2e2b26" stroke={INK} stroke-width="1.2" />
        <path d="M-6 13 L-6 28" stroke="#fff6d8" stroke-width="1" opacity="0.6" />
    </g>)
}

/// The child, swaddled, lying in the crate with its head to the left; local coordinates
/// put the top edge of the crate at y = 0, centred on x = 0. `breath` shows cold air.
fn baby(t: f32, snow: f32, breath: bool) -> Svgr<'static> {
    let rise = 1.0 + 0.03 * (t * 2.4).sin();
    let bundle = blob(&[(-50.0, 8.0), (-46.0, -12.0), (-32.0, -24.0), (-10.0, -28.0), (14.0, -26.0), (34.0, -19.0), (48.0, -6.0), (52.0, 8.0)]);
    let folds = "M-28 -10 C-18 -18 -4 -20 8 -18 M-14 -2 C-2 -10 14 -12 28 -8 M16 -24 C22 -16 30 -10 40 -8 M-40 -2 C-34 -8 -30 -12 -24 -14";
    let mut scallops = String::new();
    for i in 0..9 {
        let x = -40.0 + i as f32 * 9.0;
        let y = -21.0 - (1.0 - ((x - 4.0) / 46.0).powi(2)).max(0.0) * 6.0;
        let _ = write!(scallops, "M{} {} q2.2 -2.6 4.4 0 ", n(x), n(y));
    }
    // the face, three-quarters, turned up toward us
    let (fx, fy) = (-25.0, -25.0);
    let twitch = ((t * 0.7).sin() * 0.5 + 0.5).powf(8.0);
    let mouth = 0.4 + 0.6 * ((t * 1.3).sin() * 0.5 + 0.5).powf(4.0);
    let puffs = if breath {
        let mut v = Vec::new();
        for k in 0..3 {
            let age = (t * 0.45 + k as f32 / 3.0).rem_euclid(1.0);
            let x = fx + 9.0 + age * 18.0;
            let y = fy + 4.0 - age * 26.0;
            v.push(svgr!(<circle cx={x} cy={y} r={2.5 + age * 7.0} fill="#ffffff" opacity={0.22 * (1.0 - age) * smooth(age * 5.0)} />));
        }
        Svgr::from(v)
    } else {
        Svgr::default()
    };
    let dust = if snow > 0.01 {
        svgr!(<path d="M-4 -27 q4 -2 8 0 M6 -27 q5 -2 10 0 q4 -2 8 1 M26 -21 q4 -2 9 1" stroke="#ffffff" stroke-width="2.4" stroke-linecap="round" fill="none" opacity={snow} />)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <g transform={format!("translate(0 6) scale(1 {rise}) translate(0 -6)")}>
            <path d={bundle.clone()} fill="#ebe3d1" stroke={INK} stroke-width="1.2" />
            <path d={bundle} fill="url(#hatch-1)" opacity="0.18" />
            <path d={folds} stroke="#a89c86" stroke-width="1" fill="none" stroke-linecap="round" />
            <path d={scallops} stroke="#b8ad96" stroke-width="0.9" fill="none" />
        </g>
        <path d="M-40 -28 C-42 -40 -28 -46 -16 -40 C-12 -37 -11 -33 -12 -30 C-20 -34 -30 -34 -38 -26 Z" fill="#d9cfb9" stroke={INK} stroke-width="1" />
        <circle cx={fx} cy={fy} r="11" fill="#f2d4ba" stroke={INK} stroke-width="1.1" />
        <path d="M-37 -27 C-38 -38 -24 -43 -13 -36 C-18 -39 -28 -38 -34 -30 Z" fill="#cfc4ad" stroke={INK} stroke-width="0.8" />
        <path d="M-36.5 -30 l2 -1.4 M-33 -34 l1.6 -1.8 M-28 -36.6 l1.0 -2 M-22 -37.4 l0.6 -2.1" stroke="#a89c86" stroke-width="0.7" />
        <ellipse cx="-29" cy="-21" rx="3.6" ry="2.4" fill="#e8a49a" opacity="0.45" />
        <ellipse cx="-17.5" cy="-22" rx="3.0" ry="2.0" fill="#e8a49a" opacity="0.4" />
        <path d="M-31.5 -26 q2.4 1.6 4.6 0 M-22 -26.8 q2.2 1.4 4.2 -0.2" stroke={INK} stroke-width="0.9" fill="none" stroke-linecap="round" />
        <path d="M-31 -25.6 l-0.6 0.9 M-29.6 -25 l-0.3 1.0 M-21.4 -26.4 l-0.4 1.0 M-20 -26 l-0.1 1.0" stroke={INK} stroke-width="0.5" />
        <path d="M-25.4 -23.2 q0.8 1.6 2.2 0.6" stroke="#b67c64" stroke-width="0.9" fill="none" />
        <path d={format!("M-26.4 -18.8 q1.4 {} 2.8 0", n(mouth))} stroke="#a85a52" stroke-width="1.1" fill="none" stroke-linecap="round" />
        <g transform={format!("rotate({:.1} -8 -22)", -12.0 * twitch)}>
            <path d="M-11 -16 C-12 -22 -8 -26 -4 -25 C-1 -24 0 -21 -1 -19 C-3 -16 -8 -14 -11 -16 Z" fill="#f2d4ba" stroke={INK} stroke-width="0.9" />
            <path d="M-6 -25 q1.2 1.6 0.6 3 M-3.4 -24 q1.0 1.6 0.4 2.8" stroke="#b67c64" stroke-width="0.6" fill="none" />
        </g>
        {dust}
        {puffs}
    </g>)
}

/// The battery crate the child was left in, its front's bottom centre at (x, y), with the
/// child in it. `snow` lays snow on its edges.
pub fn crate_box(x: f32, y: f32, s: f32, t: f32, snow: f32, breath: bool) -> Svgr<'static> {
    let mut grain = String::new();
    let mut rng = Rng::new(31);
    for row in 0..3 {
        let y0 = -60.0 + row as f32 * 21.3;
        for k in 0..4 {
            let yy = y0 + 4.0 + k as f32 * 4.2 + rng.range(-1.0, 1.0);
            let _ = write!(grain, "M-50 {} C-30 {} -10 {} 10 {} S40 {} 50 {} ", n(yy), n(yy + rng.range(-2.0, 2.0)), n(yy + rng.range(-2.0, 2.0)), n(yy), n(yy + rng.range(-1.5, 1.5)), n(yy));
        }
    }
    let snowcap = if snow > 0.01 {
        svgr!(<path d="M-62 -64 Q-50 -71 -36 -66 Q-20 -70 -6 -66 Q10 -71 26 -66 Q44 -70 62 -64 L62 -62 L-62 -62 Z" fill="#f4f6f8" stroke="#c9d3dc" stroke-width="0.8" opacity={snow} />)
    } else {
        Svgr::default()
    };
    svgr!(<g transform={format!("translate({} {}) scale({s})", n(x), n(y))}>
        <path d="M-58 -64 L58 -64 L54 -54 L-54 -54 Z" fill="#2a1d12" />
        <path d="M-48 -66 l-4 -9 M-40 -66 l2 -10 M30 -66 l5 -8 M40 -66 l-2 -9 M44 -66 l6 -6" stroke="#c9a94e" stroke-width="1.4" stroke-linecap="round" />
        <g transform="translate(0 -64)">{baby(t, snow, breath)}</g>
        <rect x="-62" y="-64" width="124" height="64" fill="#7d5838" stroke={INK} stroke-width="1.6" />
        <path d={grain} stroke="#5a3e26" stroke-width="0.6" fill="none" opacity="0.7" />
        <path d="M-62 -42.7 H62 M-62 -21.3 H62" stroke={INK} stroke-width="1.2" />
        <rect x="-62" y="-64" width="11" height="64" fill="#6a4a2e" stroke={INK} stroke-width="1.2" />
        <rect x="51" y="-64" width="11" height="64" fill="#6a4a2e" stroke={INK} stroke-width="1.2" />
        <path d="M-56.5 -60 m-1.2 0 a1.2 1.2 0 1 0 2.4 0 a1.2 1.2 0 1 0 -2.4 0 M-56.5 -5 m-1.2 0 a1.2 1.2 0 1 0 2.4 0 a1.2 1.2 0 1 0 -2.4 0 M56.5 -60 m-1.2 0 a1.2 1.2 0 1 0 2.4 0 a1.2 1.2 0 1 0 -2.4 0 M56.5 -5 m-1.2 0 a1.2 1.2 0 1 0 2.4 0 a1.2 1.2 0 1 0 -2.4 0" fill="#3a3630" />
        <rect x="-62" y="-64" width="124" height="64" fill="url(#hatch-2)" opacity="0.28" />
        <text x="-2" y="-49" text-anchor="middle" font-family={MONO} font-size="10" letter-spacing="1.5" fill="#e6d6b0" opacity="0.88">"LI-ION CELLS"</text>
        <text x="-17" y="-28" text-anchor="middle" font-family={MONO} font-size="10" letter-spacing="1.5" fill="#e6d6b0" opacity="0.88">"FRAGILE"</text>
        <text x="-14" y="-7" text-anchor="middle" font-family={MONO} font-size="7.5" letter-spacing="1" fill="#e6d6b0" opacity="0.8">"THIS WAY UP"</text>
        <path d="M26 -4 V-16 M22 -12 L26 -17 L30 -12 M36 -4 V-16 M32 -12 L36 -17 L40 -12" stroke="#e6d6b0" stroke-width="1.3" fill="none" opacity="0.85" />
        <g transform="translate(20 -39) rotate(-5)">
            <rect x="0" y="0" width="26" height="15" fill="#e9e0c6" stroke={INK} stroke-width="0.6" />
            <path d="M3 4 H23 M3 7.5 H20 M3 11 H22" stroke="#7a6a50" stroke-width="0.7" />
        </g>
        {snowcap}
    </g>)
}

/// The porter's high desk register, open: a page of foundlings.
fn register_page(t: f32, start: f32, scale: f32) -> (Svgr<'static>, (f32, f32)) {
    let reveal = |s: f32, d: f32| ease_in_out(progress(t, start + s, d));
    let cols = [
        (850.0, 86.0, reveal(0.3, 0.9), "2031/417", 22.0),
        (952.0, 214.0, reveal(1.4, 2.2), "Thallium Fenn", 34.0),
        (1184.0, 140.0, reveal(3.8, 1.3), "a crate, the steps", 21.0),
    ];
    let mut writing = Vec::new();
    for (i, (x, w, r, text, size)) in cols.iter().enumerate() {
        let id = format!("ch01-reg-{i}");
        writing.push(svgr!(<g>
            <clipPath id={id.clone()}><rect x={x - 6.0} y="196" width={((w + 12.0) * r).max(0.1)} height="70" /></clipPath>
            <text x={*x} y="249" font-family={SCRIPT} font-size={*size} fill="#1c2a44" clip-path={format!("url(#{id})")}>{text.to_string()}</text>
        </g>));
    }
    // the pen follows each stroke and glides between them
    let strokes = [(0.3, 0.9, 850.0, 86.0), (1.4, 2.2, 952.0, 214.0), (3.8, 1.3, 1184.0, 140.0)];
    let local = t - start;
    let mut pen = (850.0, 248.0);
    for (i, (s0, d, x, w)) in strokes.iter().enumerate() {
        let end = s0 + d;
        if local >= *s0 && local <= end {
            pen = (x + w * ease_in_out((local - s0) / d), 248.0);
        } else if local > end {
            pen = match strokes.get(i + 1) {
                Some((next, _, nx, _)) if local < *next => (lerp(x + w, *nx, smooth((local - end) / (next - end))), 248.0),
                _ => (x + w, 248.0),
            };
        }
    }
    let rules: String = (0..13).map(|i| format!("M180 {} H790 M840 {} H1440 ", 210 + i * 44, 210 + i * 44)).collect();
    let _ = scale;
    let page = svgr!(<g>
        <path d="M150 66 Q480 40 808 70 L808 744 Q480 720 150 748 Z" fill="#efe3c8" stroke={INK} stroke-width="2" />
        <path d="M812 70 Q1140 40 1470 66 L1470 748 Q1140 720 812 744 Z" fill="#f2e7cd" stroke={INK} stroke-width="2" />
        <path d="M770 70 L810 70 L810 744 L770 744 Z" fill="url(#hatch-1)" opacity="0.35" />
        <path d="M812 70 L846 70 L846 744 L812 744 Z" fill="url(#hatch-1)" opacity="0.3" />
        <path d={rules} stroke="#93a5ad" stroke-width="1" opacity="0.6" />
        <path d="M244 190 V720 M450 190 V720 M640 190 V720 M942 190 V720 M1174 190 V720 M1330 190 V720" stroke="#b0453a" stroke-width="1" opacity="0.45" />
        <text x="480" y="128" text-anchor="middle" font-family={SCRIPT} font-size="44" fill={INK}>"Register of Foundlings"</text>
        <text x="480" y="168" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="24" fill={INK_SOFT}>"Canvey Intake · Winter, 2031"</text>
        <g font-family={SCRIPT} font-size="24" fill="#3d4a5e" opacity="0.8">
            <text x="186" y="249">"414"</text><text x="252" y="249">"Tantalum Hobbs"</text><text x="458" y="249">"ferry steps"</text><text x="648" y="249">"quiet"</text>
            <text x="186" y="293">"415"</text><text x="252" y="293">"Technetium Rye"</text><text x="458" y="293">"bus shelter"</text><text x="648" y="293">"none"</text>
            <text x="186" y="337">"416"</text><text x="252" y="337">"Tellurium Moss"</text><text x="458" y="337">"church porch"</text><text x="648" y="337">"hungry"</text>
        </g>
        <g font-family={SERIF_SC} font-size="18" letter-spacing="1.5" fill={INK_SOFT}>
            <text x="852" y="196">"No."</text><text x="952" y="196">"Name"</text><text x="1184" y="196">"Where found"</text><text x="1338" y="196">"Remarks"</text>
        </g>
        {writing}
    </g>);
    (page, pen)
}

/// The cabinet of the Municipal Algorithm and its scrolling list of elements.
const ELEMENTS: [(&str, &str, u32); 15] = [
    ("SAMARIUM", "Sm", 62),
    ("SCANDIUM", "Sc", 21),
    ("SEABORGIUM", "Sg", 106),
    ("SELENIUM", "Se", 34),
    ("SILICON", "Si", 14),
    ("SILVER", "Ag", 47),
    ("SODIUM", "Na", 11),
    ("STRONTIUM", "Sr", 38),
    ("SULFUR", "S", 16),
    ("TANTALUM", "Ta", 73),
    ("TECHNETIUM", "Tc", 43),
    ("TELLURIUM", "Te", 52),
    ("TENNESSINE", "Ts", 117),
    ("TERBIUM", "Tb", 65),
    ("THALLIUM", "Tl", 81),
];

fn algorithm(t: f32, a: &Art) -> Svgr<'static> {
    let (b2, b3, b4) = (a.beat(2), a.beat(3), a.beat(4));
    let p = if t < b3 {
        8.6 * ease_in_out(progress(t, b2 - 0.6, b3 - b2 + 0.4))
    } else {
        8.6 + 5.4 * ease_out(progress(t, b3, b4 - b3 - 0.4))
    };
    let done = ramp(t, b4 - 0.5, 0.4);
    let center = 352.0;
    let mut rows = Vec::new();
    for (i, (name, symbol, number)) in ELEMENTS.iter().enumerate() {
        let y = center + (i as f32 - p) * 34.0;
        if !(196.0..=458.0).contains(&y) {
            continue;
        }
        let focus = clamp01(1.0 - (i as f32 - p).abs());
        let color = mix("#3f9c94", "#c9fff8", focus);
        let status = if (i as f32) < p - 0.5 {
            match *name {
                "SEABORGIUM" | "TENNESSINE" => "SKIPPED · UNSTABLE".to_owned(),
                "TERBIUM" => "SKIPPED · TOO RARE".to_owned(),
                _ => format!("ISSUED 2031/{}", 405 + i),
            }
        } else {
            String::new()
        };
        rows.push(svgr!(<g font-family={MONO} fill={color}>
            <text x="640" y={y + 6.0} font-size="17">{name.to_string()}</text>
            <text x="842" y={y + 6.0} font-size="15">{symbol.to_string()}</text>
            <text x="888" y={y + 6.0} font-size="13">{number.to_string()}</text>
            <text x="1030" y={y + 6.0} text-anchor="end" font-size="11" opacity="0.6">{status}</text>
        </g>));
    }
    let bar = mix("#0f3b38", THALLIUM, done);
    let dial = |cx: f32, seed: u32| {
        let angle = -40.0 + 80.0 * (0.5 + 0.5 * noise(t * 2.5, seed));
        svgr!(<g transform={format!("translate({cx} 600)")}>
            <circle r="27" fill="#3a2a14" />
            <circle r="23" fill="#e9dfc4" stroke={INK} stroke-width="2" />
            <path d="M-17 6 A19 19 0 0 1 17 6" fill="none" stroke={INK} stroke-width="0.8" />
            <path d="M-15 -2 l3 1 M-9 -12 l2 2.6 M0 -17 v3 M9 -12 l-2 2.6 M15 -2 l-3 1" stroke={INK} stroke-width="0.9" />
            <line x1="0" y1="4" x2="0" y2="-17" stroke={RED_INK} stroke-width="1.6" transform={format!("rotate({:.1})", angle)} />
            <circle r="2.6" fill={INK} />
        </g>)
    };
    let blink = |i: u32| if noise(t * 3.0 + i as f32 * 1.7, 9) > 0.1 { LAMP } else { "#5a3a1a" };
    let status_line = if done > 0.5 {
        "ASSIGNED ▸ THALLIUM · SURNAME BY PLACE: FENN"
    } else if (t * 2.0) as i32 % 2 == 0 {
        "SELECTING NAME …"
    } else {
        "SELECTING NAME"
    };
    let mut rivets = String::new();
    for i in 0..14 {
        let y = 86.0 + i as f32 * 46.0;
        let _ = write!(rivets, "M566 {} m-2 0 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 M1094 {} m-2 0 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 ", n(y), n(y));
    }
    let tubes: Vec<Svgr> = (0..5)
        .map(|i| {
            let x = 660.0 + i as f32 * 85.0;
            let g = 0.55 + 0.45 * (0.5 + 0.5 * noise(t * 2.0 + i as f32, 21));
            svgr!(<g>
                <circle cx={x} cy="-6" r="34" fill="url(#glow-lamp)" opacity={0.35 * g} />
                <path d={format!("M{} 30 L{} -14 Q{} -30 {} -14 L{} 30 Z", n(x - 11.0), n(x - 11.0), n(x), n(x + 11.0), n(x + 11.0))} fill="#f3e3b8" fill-opacity={0.35 + 0.3 * g} stroke={INK} stroke-width="1.4" />
                <path d={format!("M{} 22 L{} -8 M{} 22 L{} -8", n(x - 4.0), n(x - 4.0), n(x + 4.0), n(x + 4.0))} stroke={LAMP_DEEP} stroke-width="1.6" opacity={g} />
                <rect x={x - 14.0} y="28" width="28" height="12" fill="#3a2a14" stroke={INK} stroke-width="1.2" />
            </g>)
        })
        .collect();
    svgr!(<g>
        {tubes}
        <rect x="556" y="40" width="548" height="690" rx="10" fill="#6b5127" stroke={INK} stroke-width="3" />
        <rect x="556" y="40" width="548" height="690" rx="10" fill="url(#hatch-1)" opacity="0.32" />
        <path d="M570 52 L1090 52 M570 718 L1090 718" stroke="#b38f4e" stroke-width="2" opacity="0.7" />
        <path d={rivets} fill="#b38f4e" stroke={INK} stroke-width="0.6" />
        <path d="M600 40 C640 2 1020 2 1060 40 Z" fill="#7a5c2c" stroke={INK} stroke-width="3" />
        <text x="830" y="32" text-anchor="middle" font-family={SERIF_SC} font-size="20" letter-spacing="3" fill="#ecc977">"The Municipal Algorithm"</text>
        <rect x="604" y="124" width="452" height="392" rx="6" fill="#061214" stroke="#2c2210" stroke-width="6" />
        <circle cx="830" cy="330" r="240" fill="url(#glow-blue)" opacity="0.12" />
        <text x="630" y="158" font-family={MONO} font-size="14" fill="#6fe3d6">"CANVEY INTAKE · NAMING PROTOCOL 7"</text>
        <text x="630" y="181" font-family={MONO} font-size="12.5" fill="#4fb3a9">"FOUNDLING 2031/417 · RECEIVED 23:52"</text>
        <path d="M624 194 H1036" stroke="#2c6e68" stroke-width="1.2" />
        <rect x="620" y="334" width="420" height="34" fill={bar} opacity={0.75} />
        {rows}
        <path d="M624 470 H1036" stroke="#2c6e68" stroke-width="1.2" />
        <text x="630" y="497" font-family={MONO} font-size="12.5" fill={mix("#6fe3d6", "#d7ffc9", done)}>{status_line}</text>
        <rect x="604" y="124" width="452" height="392" rx="6" fill="url(#hatch-h)" opacity="0.16" />
        <path d="M612 132 L700 132 L640 190 Z" fill="#ffffff" opacity="0.05" />
        {dial(680.0, 1)}
        {dial(760.0, 2)}
        <g>
            <circle cx="860" cy="590" r="6" fill={blink(1)} stroke={INK} stroke-width="1.5" />
            <circle cx="884" cy="590" r="6" fill={blink(2)} stroke={INK} stroke-width="1.5" />
            <circle cx="908" cy="590" r="6" fill={blink(3)} stroke={INK} stroke-width="1.5" />
            <circle cx="932" cy="590" r="6" fill={blink(4)} stroke={INK} stroke-width="1.5" />
            <circle cx="956" cy="590" r="6" fill={blink(5)} stroke={INK} stroke-width="1.5" />
            <circle cx="980" cy="590" r="6" fill={blink(6)} stroke={INK} stroke-width="1.5" />
        </g>
        <path d="M1010 576 h50 v28 h-50 Z" fill="#3a2a14" stroke={INK} stroke-width="1.6" />
        <path d="M1016 584 h38 M1016 590 h30 M1016 596 h36" stroke="#b38f4e" stroke-width="1.2" />
        <rect x="660" y="648" width="340" height="52" fill="#3a2b14" stroke={INK} stroke-width="2.5" />
        <rect x="690" y="668" width="280" height="10" rx="5" fill="#120d06" />
        <text x="830" y="642" text-anchor="middle" font-family={SERIF_SC} font-size="15" letter-spacing="2" fill="#ecc977">"Receive Foundlings Here"</text>
        <path d="M1104 300 C1180 300 1200 260 1280 260 M1104 420 C1190 420 1220 470 1300 470" stroke="#5a4320" stroke-width="12" fill="none" />
        <path d="M1104 300 C1180 300 1200 260 1280 260 M1104 420 C1190 420 1220 470 1300 470" stroke={INK} stroke-width="1.2" fill="none" opacity="0.6" />
    </g>)
}

/// Dark wainscot panelling across the back of a room, its rail at `rail`.
fn panelling(rail: f32, color: &str, t: f32) -> Svgr<'static> {
    let _ = t;
    let mut panels = String::new();
    let mut x = -10.0;
    while x < 1640.0 {
        let _ = write!(panels, "M{} {} h112 v{} h-112 Z ", n(x + 10.0), n(rail + 22.0), n(792.0 - rail - 60.0));
        x += 132.0;
    }
    svgr!(<g>
        <rect x="-10" y={rail} width="1640" height={812.0 - rail} fill={color.to_owned()} />
        <path d={panels} fill={mix(color, "#000000", 0.15)} stroke={INK} stroke-width="1.2" />
        <rect x="-10" y={rail} width="1640" height="16" fill={mix(color, "#fff6e0", 0.1)} stroke={INK} stroke-width="1.5" />
        <rect x="-10" y={rail} width="1640" height={812.0 - rail} fill="url(#hatch-2)" opacity="0.35" />
    </g>)
}

// ---------------------------------------------------------------------------- poses

/// The porter in the doorway with his lantern up, looking out.
fn porter_doorway(t: f32) -> Pose {
    let mut p = rig::stand();
    p.near_arm = Arm { shoulder: 62.0, elbow: 58.0, wrist: -20.0, hand: Hand::Grip };
    p.far_arm = Arm { shoulder: 6.0, elbow: 14.0, wrist: 0.0, hand: Hand::Relaxed };
    p.head = -4.0;
    p.brow = 0.3;
    rig::alive(p, t, 11)
}

/// The porter stooping over the crate, lantern lowered toward it.
fn porter_stoop(t: f32, at: Place, lantern: (f32, f32), recoil: f32) -> Pose {
    let mut p = Pose {
        lean: 36.0 - 12.0 * recoil,
        head: 14.0 - 16.0 * recoil,
        near_leg: Leg { hip: 34.0, knee: 52.0, ankle: 0.0 },
        far_leg: Leg { hip: -6.0, knee: 20.0, ankle: 0.0 },
        brow: 0.5 - 1.4 * recoil,
        look: -0.7,
        mouth: 0.15 * recoil,
        ..Pose::default()
    };
    p.near_arm = PORTER.reach(at, &p, true, lantern);
    p.near_arm.hand = Hand::Grip;
    p.far_arm = Arm { shoulder: 36.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    rig::alive(p, t, 12)
}

/// The porter holding the child in the crook of his arms, looking down at it.
fn porter_cradle(t: f32) -> Pose {
    let mut p = rig::stand();
    p.lean = 4.0;
    p.head = 20.0;
    p.look = -0.8;
    p.smile = 0.3;
    p.near_arm = Arm { shoulder: 16.0, elbow: 76.0, wrist: 6.0, hand: Hand::Grip };
    p.far_arm = Arm { shoulder: 30.0, elbow: 70.0, wrist: 0.0, hand: Hand::Relaxed };
    rig::alive(p, t, 13)
}

// ---------------------------------------------------------------------------- shots

/// The Intake on the marsh, by night, in sleet; the porter comes to the door.
fn marsh(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let push = 1.0 + 0.2 * ease_in_out(progress(t, 2.0, 11.0));
    let cam = camera(push, 1130.0, 560.0);
    let open = ease_in_out(progress(t, b1 + 0.6, 1.6));
    let porter = ramp(t, b1 + 1.6, 1.2);
    let flicker = 0.85 + 0.15 * noise(t * 6.0, 4);
    let porter_at = Place::new(1124.0, 592.0, 0.64).flip(true);
    let pose = porter_doorway(t);
    let hand = PORTER.hand_at(porter_at, &pose, true);
    svgr!(<g>
        {land::sky(Sky::Night, t)}
        <g transform={cam}>
            {land::moon(330.0, 140.0, 20.0, 0.7)}
            {land::clouds(Sky::Night, t, 21, 30.0, 230.0, 5, 1.0)}
            {land::city(Era::Drowned, Sky::Night, t, 11, 430.0, 0.66, false)}
            {land::river(Sky::Night, t, 458.0, 600.0, 5)}
            {land::glint(330.0, 458.0, 600.0, Sky::Night, t, 40.0)}
            {land::lights_on_water(&[120.0, 520.0, 700.0, 1500.0], 458.0, Sky::Night, t)}
            {land::marsh(Sky::Night, t, 9, 566.0, 792.0)}
            {intake(t, open, flicker)}
            <g opacity={porter}>
                {PORTER.draw(porter_at, &pose, t)}
                {lantern(hand.0, hand.1 - 4.0, 0.56, t, 1)}
            </g>
            {marsh_fore(t, flicker)}
        </g>
        {scenery::precipitation(11, 320, t, Fall::Sleet, "#c9d3dc", 0.55)}
    </g>)
}

/// The Municipal Intake: a hard brick house on a bank above the marsh, its door at x
/// 1080..1180 on ground 592; `open` swings the door in.
fn intake(t: f32, open: f32, flicker: f32) -> Svgr<'static> {
    // walls: courses of brick, darker low down where the floods have been
    let mut bricks = [String::new(), String::new(), String::new()];
    let mut rng = Rng::new(88);
    let (x0, x1, top, ground) = (800.0, 1460.0, 250.0, 592.0);
    let mut row = 0;
    let mut y = top + 6.0;
    while y < ground {
        let off = if row % 2 == 0 { 0.0 } else { 11.0 };
        let mut x = x0 + off;
        while x < x1 {
            let k = (rng.next_u64() % 3) as usize;
            let _ = write!(bricks[k], "M{} {} h20 v7 h-20 Z ", n(x + 0.6), n(y + 0.6));
            x += 22.0;
        }
        y += 8.0;
        row += 1;
    }
    let windows = [880.0, 960.0, 1260.0, 1340.0];
    let mut win = Vec::new();
    for (i, wx) in windows.iter().enumerate() {
        for (j, wy) in [300.0, 420.0].iter().enumerate() {
            let lit = (i == 2 && j == 0) || (i == 0 && j == 1);
            let glass = if lit { LAMP } else { "#141a22" };
            let glow = if lit { 0.65 + 0.2 * flicker } else { 1.0 };
            win.push(svgr!(<g>
                <path d={format!("M{} {} V{} A22 22 0 0 1 {} {} V{} Z", n(wx - 4.0), n(wy + 82.0), n(wy + 22.0), n(wx + 48.0), n(wy + 22.0), n(wy + 82.0))} fill="#b5a588" stroke={INK} stroke-width="1.4" />
                <path d={format!("M{wx} {} V{} A18 18 0 0 1 {} {} V{} Z", n(wy + 78.0), n(wy + 22.0), n(wx + 40.0), n(wy + 22.0), n(wy + 78.0))} fill={glass} opacity={glow} stroke={INK} stroke-width="1.4" />
                <path d={format!("M{} {} V{} M{wx} {} H{} M{wx} {} H{}", n(wx + 20.0), n(wy + 6.0), n(wy + 78.0), n(wy + 38.0), n(wx + 40.0), n(wy + 58.0), n(wx + 40.0))} stroke={INK} stroke-width="1.3" />
                <rect x={wx - 8.0} y={wy + 78.0} width="56" height="7" fill="#c9bb9c" stroke={INK} stroke-width="1.2" />
            </g>));
            if lit {
                win.push(svgr!(<circle cx={wx + 20.0} cy={wy + 46.0} r="70" fill="url(#glow-lamp)" opacity="0.3" />));
            }
        }
    }
    // the door, hinged on the left, swings in: its leaf narrows toward the hinge
    let door_w = 100.0 * (1.0 - open * 0.86);
    let leaf_panels = format!(
        "M{} 470 h{} v50 h-{} Z M{} 530 h{} v52 h-{} Z",
        n(1080.0 + door_w * 0.16), n(door_w * 0.68), n(door_w * 0.68),
        n(1080.0 + door_w * 0.16), n(door_w * 0.68), n(door_w * 0.68)
    );
    let mut voussoirs = String::new();
    for k in 0..11 {
        let a = std::f32::consts::PI * (k as f32 / 10.0);
        let (c, s2) = (a.cos(), a.sin());
        let _ = write!(voussoirs, "M{} {} L{} {} ", n(1130.0 - 50.0 * c), n(504.0 - 50.0 * s2), n(1130.0 - 60.0 * c), n(502.0 - 60.0 * s2));
    }
    svgr!(<g>
        <path d="M740 646 C780 604 800 592 820 590 L1700 594 L1700 668 C1500 676 1300 670 1240 654 L1030 654 C940 662 840 668 740 646 Z" fill="#1b1c1d" stroke={INK} stroke-width="1.2" />
        <path d="M740 646 C780 604 800 592 820 590 L1700 594 L1700 668 C1500 676 1300 670 1240 654 L1030 654 C940 662 840 668 740 646 Z" fill="url(#hatch-3)" opacity="0.4" />
        <path d="M760 250 L1130 140 L1500 250 Z" fill="#2a2019" stroke={INK} stroke-width="2.4" />
        <path d="M760 250 L1130 140 L1500 250 Z" fill="url(#hatch-3)" opacity="0.5" />
        <path d="M800 238 L1130 150 L1460 238 M840 226 L1130 160 L1420 226" stroke="#1a140f" stroke-width="1.2" fill="none" opacity="0.8" />
        <path d="M1130 162 L1130 140 M1124 150 h12" stroke={INK} stroke-width="2" />
        <rect x="860" y="150" width="34" height="96" fill="#2c221c" stroke={INK} stroke-width="1.6" />
        <rect x="854" y="142" width="46" height="12" fill="#3a2e26" stroke={INK} stroke-width="1.4" />
        <path d="M866 142 v-8 h8 v8 M880 142 v-10 h8 v10" fill="#4a3a30" stroke={INK} stroke-width="1" />
        <rect x="1370" y="160" width="34" height="86" fill="#2c221c" stroke={INK} stroke-width="1.6" />
        <rect x="1364" y="152" width="46" height="12" fill="#3a2e26" stroke={INK} stroke-width="1.4" />
        <path d="M1378 152 v-8 h8 v8" fill="#4a3a30" stroke={INK} stroke-width="1" />
        {scenery::smoke(877.0, 132.0, t, 3, 0.55, "#4a4f55", 0.35)}
        <rect x={x0} y={top} width={x1 - x0} height={ground - top} fill="#3a2a21" />
        <path d={bricks[0].clone()} fill="#4a3329" />
        <path d={bricks[1].clone()} fill="#3f2c23" />
        <path d={bricks[2].clone()} fill="#55392c" />
        <rect x={x0} y={top} width={x1 - x0} height={ground - top} fill="url(#hatch-2)" opacity="0.42" />
        <rect x={x0} y="530" width={x1 - x0} height="62" fill="#1d1610" opacity="0.35" />
        <path d={format!("M{x0} 528 H{x1}")} stroke="#c9c0ac" stroke-width="1.2" stroke-dasharray="6 5" opacity="0.5" />
        <text x="1440" y="522" text-anchor="end" font-family={MONO} font-size="11" fill="#c9c0ac" opacity="0.55">"FLOOD 2029"</text>
        <rect x={x0 - 6.0} y={top - 6.0} width={x1 - x0 + 12.0} height="12" fill="#6e6656" stroke={INK} stroke-width="1.6" />
        <path d={format!("M{} {} H{}", n(x0 - 6.0), n(top + 8.0), n(x1 + 6.0))} stroke="#4e483e" stroke-width="3" />
        <rect x={x0} y={top} width="14" height={ground - top} fill="#7a7262" stroke={INK} stroke-width="1.2" />
        <rect x={x1 - 14.0} y={top} width="14" height={ground - top} fill="#7a7262" stroke={INK} stroke-width="1.2" />
        <path d={format!("M{x0} 290 h14 M{x0} 330 h14 M{x0} 370 h14 M{x0} 440 h14 M{x0} 480 h14 M{x0} 520 h14 M{x0} 560 h14 M{} 290 h14 M{} 330 h14 M{} 370 h14 M{} 440 h14 M{} 480 h14 M{} 520 h14 M{} 560 h14", n(x1 - 14.0), n(x1 - 14.0), n(x1 - 14.0), n(x1 - 14.0), n(x1 - 14.0), n(x1 - 14.0), n(x1 - 14.0))} stroke={INK} stroke-width="1" />
        <path d={format!("M{} 400 H{}", n(x0), n(x1))} stroke="#7a7262" stroke-width="6" />
        <path d={format!("M{} 403.5 H{}", n(x0), n(x1))} stroke={INK} stroke-width="1" />
        <rect x={x0} y={top} width={x1 - x0} height={ground - top} fill="none" stroke={INK} stroke-width="2.4" />
        {win}
        // the name, cut in a stone tablet between the upper windows
        <rect x="1036" y="304" width="188" height="68" fill="#8a806c" stroke={INK} stroke-width="1.8" />
        <rect x="1044" y="311" width="172" height="54" fill="none" stroke="#5e5646" stroke-width="1.4" />
        <rect x="1036" y="304" width="188" height="68" fill="url(#hatch-1)" opacity="0.35" />
        <text x="1130" y="337" text-anchor="middle" font-family={SERIF_SC} font-size="17" letter-spacing="1.5" fill="#2e271e">"Municipal Intake"</text>
        <text x="1130" y="356" text-anchor="middle" font-family={SERIF_SC} font-size="11" letter-spacing="2.5" fill="#3a3226">"Canvey · mmxxix"</text>
        // the lit box over the door
        <circle cx="1130" cy="420" r="96" fill="url(#glow-blue)" opacity={0.22 * flicker} />
        <rect x="1084" y="408" width="92" height="24" rx="2" fill="#071416" stroke="#3cc7c0" stroke-width="1.4" />
        <text x="1130" y="424.5" text-anchor="middle" font-family={MONO} font-size="9.5" letter-spacing="0.6" fill="#86f6ea" opacity={flicker}>"FOUNDLINGS 24H"</text>
        // the doorway: a stone surround with voussoirs and a keystone
        <path d="M1066 592 V502 A64 64 0 0 1 1194 502 V592 Z" fill="#b0a286" stroke={INK} stroke-width="2" />
        <path d={voussoirs} stroke="#6a604e" stroke-width="1.1" />
        <path d="M1122 436 L1138 436 L1135 454 L1125 454 Z" fill="#c9bb9c" stroke={INK} stroke-width="1.2" />
        <path d="M1080 592 V504 A50 50 0 0 1 1180 504 V592 Z" fill={LAMP} />
        <path d="M1080 592 V504 A50 50 0 0 1 1180 504 V592 Z" fill="url(#glow-lamp)" />
        <path d="M1080 572 H1180" stroke="#c98a3a" stroke-width="1.2" opacity="0.6" />
        <clipPath id="ch01-door"><path d="M1080 592 V504 A50 50 0 0 1 1180 504 V592 Z" /></clipPath>
        <g clip-path="url(#ch01-door)">
            <rect x="1080" y="440" width={door_w.max(0.1)} height="152" fill="#3b2a1d" stroke={INK} stroke-width="1.4" />
            <path d={leaf_panels} fill="none" stroke="#24190f" stroke-width="1.3" />
            <circle cx={1080.0 + door_w * 0.82} cy="540" r="2.4" fill={GOLD} />
        </g>
        <path d="M1080 592 V504 A50 50 0 0 1 1180 504 V592" fill="none" stroke={INK} stroke-width="1.6" />
        <rect x="1052" y="592" width="156" height="12" fill="#77706a" stroke={INK} stroke-width="1.2" />
        <rect x="1038" y="604" width="184" height="12" fill="#6d665f" stroke={INK} stroke-width="1.2" />
        <rect x="1022" y="616" width="216" height="12" fill="#635c56" stroke={INK} stroke-width="1.2" />
        <path d="M1054 593 H1206 M1040 605 H1220 M1024 617 H1236" stroke="#d9dee2" stroke-width="1.6" opacity="0.55" />
        <circle cx="1130" cy="626" r="150" fill="url(#glow-lamp)" opacity={0.25 + 0.3 * open} />
        {crate_box(1186.0, 604.0, 0.34, t, 0.0, false)}
        {lamp_post(990.0, 628.0, 0.62, flicker)}
    </g>)
}

/// A cast-iron street lamp with an electric lantern, its foot at (x, y).
fn lamp_post(x: f32, y: f32, s: f32, flicker: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) scale({s})", n(x), n(y))}>
        <path d="M-12 0 h24 l-3 -16 h-18 Z" fill="#26231f" stroke={INK} stroke-width="1.6" />
        <path d="M-7 -16 h14 l-2 -14 h-10 Z" fill="#2c2924" stroke={INK} stroke-width="1.4" />
        <path d="M-4.5 -30 L-3 -170 H3 L4.5 -30 Z" fill="#2c2924" stroke={INK} stroke-width="1.4" />
        <path d="M-1 -40 V-160 M1.6 -40 V-160" stroke="#45403a" stroke-width="0.8" />
        <path d="M-16 -150 H16" stroke="#2c2924" stroke-width="3" stroke-linecap="round" />
        <path d="M-6 -170 h12 l3 -6 h-18 Z" fill="#2c2924" stroke={INK} stroke-width="1.2" />
        <circle cx="0" cy="-192" r="64" fill="url(#glow-white)" opacity={0.3 + 0.1 * flicker} />
        <path d="M-10 -176 L-13 -204 H13 L10 -176 Z" fill="#e9f4ff" opacity={0.85 * flicker} />
        <path d="M-10 -176 L-13 -204 H13 L10 -176 Z M0 -176 V-204" fill="none" stroke="#2c2924" stroke-width="1.6" />
        <path d="M-17 -204 H17 L0 -218 Z" fill="#2c2924" stroke={INK} stroke-width="1.4" />
        <circle cx="0" cy="-221" r="2.6" fill="#2c2924" />
    </g>)
}

fn marsh_fore(t: f32, flicker: f32) -> Svgr<'static> {
    // ruts and stones of the causeway up to the steps
    let mut ruts = String::new();
    let mut rng = Rng::new(61);
    for k in 0..7 {
        let f = k as f32 / 6.0;
        let _ = write!(ruts, "M{} {} C{} {} {} {} {} {} ", n(1060.0 + f * 120.0), n(630.0), n(1020.0 + f * 120.0), n(690.0), n(900.0 + f * 170.0), n(740.0), n(640.0 + f * 260.0), n(800.0));
    }
    let mut stones = String::new();
    for _ in 0..40 {
        let f = rng.f();
        let y = 640.0 + f * 160.0;
        let cx = lerp(1130.0, 760.0, f.powf(1.2)) + rng.range(-1.0, 1.0) * lerp(90.0, 230.0, f);
        let r = lerp(2.0, 6.0, f) * rng.range(0.6, 1.3);
        let _ = write!(stones, "M{} {} a{} {} 0 1 0 {} 0 a{} {} 0 1 0 -{} 0 ", n(cx - r), n(y), n(r), n(r * 0.55), n(r * 2.0), n(r), n(r * 0.55), n(r * 2.0));
    }
    // fence posts and sagging wire along the bank
    let posts = [(260.0, 640.0, 64.0, -4.0), (350.0, 636.0, 58.0, 3.0), (440.0, 634.0, 66.0, -2.0), (530.0, 636.0, 52.0, 7.0), (620.0, 642.0, 60.0, -3.0)];
    let mut fence = String::new();
    let mut wire = String::new();
    for (i, (x, y, h, lean)) in posts.iter().enumerate() {
        let _ = write!(fence, "M{} {} l{} {} l6 1 l{} {} Z ", n(x - 3.0), n(*y), n(*lean), n(-h), n(-lean), n(*h));
        if let Some((nx, ny, nh, nl)) = posts.get(i + 1) {
            for (k, f) in [0.3_f32, 0.62].iter().enumerate() {
                let a = (x + lean * f, y - h * f);
                let b = (nx + nl * f, ny - nh * f);
                let sag = 8.0 + 5.0 * k as f32;
                let _ = write!(wire, "M{} {} Q{} {} {} {} ", n(a.0), n(a.1), n((a.0 + b.0) * 0.5), n((a.1 + b.1) * 0.5 + sag), n(b.0), n(b.1));
            }
        }
    }
    let rock = 1.5 * (t * 0.8).sin();
    svgr!(<g>
        // the causeway
        <path d="M1022 628 L1238 628 C1200 690 1080 750 980 812 L560 812 C760 740 940 690 1022 628 Z" fill="#26231f" />
        <path d="M1022 628 L1238 628 C1200 690 1080 750 980 812 L560 812 C760 740 940 690 1022 628 Z" fill="url(#hatch-3)" opacity="0.4" />
        <path d={ruts} stroke="#141210" stroke-width="1.6" fill="none" opacity="0.8" />
        <path d={stones} fill="#3a3631" />
        <ellipse cx="1040" cy="690" rx="56" ry="7" fill="#3a3b3c" />
        <ellipse cx="1046" cy="690" rx="22" ry="2.6" fill={LAMP} opacity={0.5 * flicker} />
        <ellipse cx="900" cy="752" rx="80" ry="9" fill="#333435" />
        <ellipse cx="910" cy="752" rx="30" ry="3" fill={LAMP} opacity={0.35 * flicker} />
        <ellipse cx="986" cy="720" rx="22" ry="3.4" fill="#333435" />
        // the bank, the fence and a boat left by the flood
        <path d={fence} fill="#1c1a17" stroke={INK} stroke-width="1" />
        <path d={wire} stroke="#3a3a38" stroke-width="0.9" fill="none" />
        <g transform={format!("translate(300 702) rotate({:.2})", -7.0 + rock)}>
            <path d="M-92 -6 C-70 16 60 18 96 -10 L88 -20 C40 -12 -40 -12 -84 -18 Z" fill="#2a2420" stroke={INK} stroke-width="1.6" />
            <path d="M-84 -18 C-40 -12 40 -12 88 -20" stroke="#4a3e34" stroke-width="2" fill="none" />
            <path d="M-60 -4 C-20 4 30 4 66 -6" stroke="#1a1612" stroke-width="1.2" fill="none" />
            <path d="M-20 -14 l6 -30 M-14 -44 l18 4" stroke="#2a2420" stroke-width="3" stroke-linecap="round" />
        </g>
        <ellipse cx="300" cy="712" rx="130" ry="10" fill="#2c2d2e" opacity="0.8" />
        <path d="M-60 770 C300 750 700 776 1000 766 C1300 756 1500 768 1700 760 L1700 900 L-60 900 Z" fill="#0e0f10" />
        // a leaning sign on the bank
        <g transform="translate(1440 720) rotate(6)">
            <path d="M-3 0 V-96 M3 0 V-96" stroke="#1c1a17" stroke-width="5" />
            <rect x="-46" y="-118" width="92" height="34" fill="#3a3832" stroke={INK} stroke-width="1.4" />
            <text x="0" y="-104" text-anchor="middle" font-family={MONO} font-size="9" fill="#b9b3a2" opacity="0.8">"FLOOD ROAD"</text>
            <text x="0" y="-92" text-anchor="middle" font-family={MONO} font-size="8" fill="#b9b3a2" opacity="0.7">"CLOSED"</text>
        </g>
        {land::reeds(-40.0, 560.0, 800.0, 120.0, t, 19, Sky::Night, 0.55, 0.0)}
        {land::reeds(1500.0, 1700.0, 800.0, 130.0, t, 29, Sky::Night, 0.6, 0.0)}
        {land::reeds(1250.0, 1500.0, 760.0, 64.0, t, 39, Sky::Night, 0.5, 0.2)}
    </g>)
}

/// The steps of the Intake: the porter stoops over the crate with his lantern, and draws
/// back from the smell of it.
fn steps(t: f32, a: &Art) -> Svgr<'static> {
    let c2 = cue(a, 1, 2);
    let push = 1.0 + 0.3 * ease_in_out(progress(t, c2 - 0.5, 3.0));
    let cam = camera(push, 760.0, 560.0);
    // "and smelt of them still": he wrinkles his nose
    let recoil = ramp(t, c2 + 2.6, 0.5) * (1.0 - ramp(t, c2 + 4.4, 0.8));
    let flicker = 0.85 + 0.15 * noise(t * 6.0, 4);
    let at = Place::new(1016.0, 560.0, 1.95).flip(true);
    let lantern_at = (850.0 + 6.0 * recoil, 430.0 - 30.0 * recoil);
    let pose = porter_stoop(t, at, lantern_at, recoil);
    let hand = PORTER.hand_at(at, &pose, true);
    let mut bricks = [String::new(), String::new(), String::new()];
    let mut rng = Rng::new(7);
    let mut row = 0;
    let mut y = -10.0;
    while y < 560.0 {
        let off = if row % 2 == 0 { 0.0 } else { 26.0 };
        let mut x = -30.0 + off;
        while x < 1660.0 {
            if !(x > 990.0 && x < 1370.0 && y > 150.0) {
                let k = (rng.next_u64() % 3) as usize;
                let _ = write!(bricks[k], "M{} {} h48 v17 h-48 Z ", n(x + 1.2), n(y + 1.2));
            }
            x += 52.0;
        }
        y += 19.0;
        row += 1;
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2f2219" />
        <g transform={cam}>
            <path d={bricks[0].clone()} fill="#4b3429" />
            <path d={bricks[1].clone()} fill="#40302a" />
            <path d={bricks[2].clone()} fill="#573b2d" />
            <rect x="-10" y="-10" width="1640" height="580" fill="url(#hatch-2)" opacity="0.38" />
            <rect x="-10" y="440" width="1640" height="130" fill="#140e09" opacity="0.3" />
            <path d="M980 560 V240 A200 200 0 0 1 1380 240 V560 Z" fill="#cfc1a2" stroke={INK} stroke-width="3" />
            <path d="M1010 560 V250 A170 170 0 0 1 1350 250 V560 Z" fill={LAMP} />
            <path d="M1010 560 V250 A170 170 0 0 1 1350 250 V560 Z" fill="url(#glow-lamp)" />
            <path d="M1060 560 V300 L1180 300 V560" stroke="#b99a62" stroke-width="2" fill="none" opacity="0.5" />
            <path d="M1010 560 V250 A170 170 0 0 1 1350 250 V560 Z" fill="none" stroke={INK} stroke-width="2.4" />
            <circle cx="1180" cy="60" r="200" fill="url(#glow-blue)" opacity={0.25 * flicker} />
            <rect x="1060" y="30" width="240" height="66" rx="4" fill="#071416" stroke="#3cc7c0" stroke-width="2.4" />
            <text x="1180" y="60" text-anchor="middle" font-family={MONO} font-size="21" letter-spacing="1" fill="#86f6ea" opacity={flicker}>"FOUNDLINGS 24H"</text>
            <text x="1180" y="84" text-anchor="middle" font-family={MONO} font-size="12" fill="#86f6ea" opacity={0.8 * flicker}>"MUNICIPAL INTAKE · CANVEY"</text>
            <rect x="-10" y="560" width="1640" height="40" fill="#7b746c" stroke={INK} stroke-width="1.8" />
            <rect x="-10" y="600" width="1640" height="44" fill="#6c655d" stroke={INK} stroke-width="1.8" />
            <rect x="-10" y="644" width="1640" height="48" fill="#5d5650" stroke={INK} stroke-width="1.8" />
            <rect x="-10" y="692" width="1640" height="120" fill="#3a3632" stroke={INK} stroke-width="1.8" />
            <rect x="-10" y="560" width="1640" height="252" fill="url(#hatch-1)" opacity="0.4" />
            <path d="M220 560 l-8 40 M640 600 l10 44 M1440 644 l-14 48 M380 692 l30 60" stroke={INK} stroke-width="1.2" opacity="0.6" />
            <circle cx="860" cy="560" r="300" fill="url(#glow-lamp)" opacity={0.42 * flicker} />
            <circle cx="1180" cy="580" r="260" fill="url(#glow-lamp)" opacity="0.4" />
            {crate_box(780.0, 600.0, 1.45, t, 0.0, false)}
            // dead cells spilled from the crate, and straw blown along the step
            <g stroke={INK} stroke-width="1.2">
                <g transform="translate(902 594) rotate(-8)"><rect x="-17" y="-7" width="34" height="14" rx="3" fill="#2f2b25" /><rect x="-12" y="-7" width="22" height="14" fill="#35516b" /><rect x="17" y="-3" width="3" height="6" fill="#aaa290" /></g>
                <g transform="translate(952 597) rotate(14)"><rect x="-15" y="-6" width="30" height="12" rx="3" fill="#2f2b25" /><rect x="-10" y="-6" width="18" height="12" fill="#7a3b28" /><rect x="15" y="-2.5" width="3" height="5" fill="#aaa290" /></g>
                <g transform="translate(664 596) rotate(172)"><rect x="-15" y="-6" width="30" height="12" rx="3" fill="#2f2b25" /><rect x="-10" y="-6" width="18" height="12" fill="#6b6440" /><rect x="15" y="-2.5" width="3" height="5" fill="#aaa290" /></g>
            </g>
            <path d="M628 598 l26 -5 M640 600 l30 -2 M890 604 l28 4 M990 598 l22 -6 M1004 602 l26 1" stroke="#c9a94e" stroke-width="2" stroke-linecap="round" />
            {PORTER.draw(at, &pose, t)}
            {lantern(hand.0, hand.1 - 4.0, 1.6, t, 2)}
            <path d="M160 812 V330" stroke={INK} stroke-width="12" />
            <path d="M140 330 h40 l-8 -42 h-24 Z" fill="#2e2b26" stroke={INK} stroke-width="2" />
            <circle cx="160" cy="304" r="120" fill="url(#glow-white)" opacity={0.3 + 0.08 * flicker} />
            <rect x="150" y="296" width="20" height="18" fill="#e9f4ff" />
        </g>
        {scenery::precipitation(12, 260, t, Fall::Sleet, "#c9d3dc", 0.5)}
    </g>)
}

/// The hall of the Intake: the Algorithm names the child the porter holds.
fn machine(t: f32, a: &Art) -> Svgr<'static> {
    let at = Place::new(330.0, 830.0, 2.45);
    let pose = porter_cradle(t);
    // the child lies along the near forearm, its head in the crook of the elbow
    let j = rig::solve(&PORTER.build, &pose);
    let elbow = at.to_plate((j.near_elbow.0, j.near_elbow.1 + j.lift));
    let wrist = at.to_plate((j.near_wrist.0, j.near_wrist.1 + j.lift));
    let (bx, by) = ((elbow.0 + wrist.0) * 0.5 + 14.0, (elbow.1 + wrist.1) * 0.5 - 14.0);
    let screen = 0.85 + 0.15 * (t * 2.0).sin();
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 8);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2118" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.45" />
        {panelling(430.0, "#3a2a1c", t)}
        <path d="M-10 760 H1640" stroke="#1a120b" stroke-width="3" />
        <g transform="translate(1330 110)">
            <rect x="0" y="0" width="210" height="260" fill="#e7dcc2" stroke={INK} stroke-width="2" />
            <rect x="-8" y="-8" width="226" height="276" fill="none" stroke="#5a4320" stroke-width="7" />
            <text x="105" y="34" text-anchor="middle" font-family={SERIF_SC} font-size="16" letter-spacing="2" fill={INK}>"Rules of the Intake"</text>
            <path d="M24 60 H186 M24 82 H176 M24 104 H182 M24 126 H168 M24 148 H184 M24 170 H160 M24 192 H180 M24 214 H150" stroke="#6a5a44" stroke-width="2" />
            <text x="105" y="244" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="12" fill={INK_SOFT}>"by order of the Borough"</text>
        </g>
        <g transform="translate(1440 520)">
            <circle r="44" fill="#e9dfc4" stroke="#4a3418" stroke-width="7" />
            <path d="M0 -36 v6 M36 0 h-6 M0 36 v-6 M-36 0 h6" stroke={INK} stroke-width="2" />
            <path d="M0 0 L-3 -24 M0 0 L22 -9" stroke={INK} stroke-width="3" stroke-linecap="round" />
        </g>
        <circle cx="830" cy="330" r="700" fill="url(#glow-blue)" opacity={0.16 * screen} />
        <circle cx="120" cy="560" r="300" fill="url(#glow-lamp)" opacity={0.4 * lamp} />
        <rect x="40" y="586" width="150" height="12" fill="#2a1e14" stroke={INK} stroke-width="2" />
        <path d="M60 598 V790 M170 598 V790" stroke="#2a1e14" stroke-width="9" />
        {lantern(115.0, 530.0, 1.6, t, 3)}
        {algorithm(t, a)}
        {PORTER.draw(at, &pose, t)}
        <g transform={format!("translate({} {}) rotate(-4) scale(1.3)", n(bx), n(by))}>
            {baby(t, 0.0, false)}
        </g>
        <g transform={format!("translate({} {}) rotate(158)", n(wrist.0 + 34.0), n(wrist.1 + 6.0))}>
            {wear::hand(Hand::Grip, PORTER.face.skin, PORTER.build.hand * at.scale * 1.05, None)}
        </g>
        <circle cx={bx} cy={by - 20.0} r="150" fill="url(#glow-blue)" opacity={0.2 * screen} />
    </g>)
}

/// The porter's right hand holding a dip pen, drawn large: local x runs up the pen from
/// the nib at (0, 0); local +y is the side the fingers curl to.
fn writing_hand(skin: &str, shade: &str) -> Svgr<'static> {
    let index = "M44 -3 C46 -10 56 -12 70 -10 L104 -12 C116 -13 128 -10 132 -2 C134 6 126 12 112 12 L76 12 C62 13 50 12 46 8 C43 5 43 1 44 -3 Z";
    let thumb = "M62 -12 C58 -20 64 -28 76 -30 L118 -42 C134 -46 152 -44 160 -34 C164 -26 150 -18 136 -18 L98 -14 C86 -12 72 -8 62 -12 Z";
    let middle = "M58 12 C56 20 62 26 74 26 L112 28 C124 28 134 22 134 14 L120 10 L74 12 C66 11 60 10 58 12 Z";
    let ring = "M84 28 C80 36 86 44 98 45 L124 46 C136 46 144 40 142 32 L130 26 L96 27 C90 27 86 26 84 28 Z";
    let pinky = "M98 46 C94 53 99 61 110 62 L128 63 C140 63 148 57 146 49 L134 44 L108 45 C103 45 100 44 98 46 Z";
    let back = "M118 -40 C140 -46 170 -40 200 -30 L250 -12 C262 20 262 70 248 96 L196 92 C170 88 150 76 140 62 C132 50 132 30 134 12 C132 -4 128 -24 118 -40 Z";
    let creases = "M88 -10 q2 10 0 21 M110 -12 q2 11 0 23 M92 13 q2 6 0 13 M112 28 q2 8 0 17 M118 46 q2 7 0 15 M96 -16 q-4 -6 -2 -13 M126 -21 q-3 -8 0 -16";
    let knuckles = "M132 -4 q8 4 6 14 M136 16 q8 4 6 12 M142 34 q7 4 5 12 M146 50 q6 4 4 11";
    let veins = "M168 -14 C190 -4 210 10 238 14 M170 20 C196 26 214 40 240 50 M160 50 C184 60 210 66 236 80";
    let shadow = "M58 12 C56 20 62 26 74 26 L112 28 L130 26 L142 32 L134 44 L146 49 C148 57 140 63 128 63 L110 62 C99 61 94 53 98 46 L96 45 C86 44 80 36 84 28 L74 26 Z";
    svgr!(<g>
        <path d="M250 -30 L640 -80 L660 150 L246 110 Z" fill="#2d3746" stroke={INK} stroke-width="2.4" />
        <path d="M250 -30 L640 -80 L660 150 L246 110 Z" fill="url(#hatch-2)" opacity="0.45" />
        <path d="M300 -36 C380 -20 420 30 470 40 M300 100 C380 80 450 110 520 96" stroke="#1b222c" stroke-width="2" fill="none" />
        <path d="M262 -34 L318 -42 L330 120 L258 114 Z" fill="#232b38" stroke={INK} stroke-width="2" />
        <circle cx="300" cy="-14" r="6" fill="#c9a14a" stroke={INK} stroke-width="1.2" />
        <circle cx="304" cy="26" r="6" fill="#c9a14a" stroke={INK} stroke-width="1.2" />
        <path d="M232 -26 L266 -32 L274 108 L236 104 C226 70 224 10 232 -26 Z" fill="#e2d9c4" stroke={INK} stroke-width="1.6" />
        <path d="M246 -26 L252 104" stroke="#b9ae96" stroke-width="1.2" />
        <path d={back} fill={skin.to_owned()} stroke={INK} stroke-width="2" stroke-linejoin="round" />
        <path d={pinky} fill={skin.to_owned()} stroke={INK} stroke-width="1.8" />
        <path d={ring} fill={skin.to_owned()} stroke={INK} stroke-width="1.8" />
        <path d={middle} fill={skin.to_owned()} stroke={INK} stroke-width="1.8" />
        <path d={shadow} fill={shade.to_owned()} opacity="0.45" />
        // the pen, between thumb and finger
        <path d="M30 -4.5 L300 -6 L300 6 L30 4.5 Z" fill="#3a2414" stroke={INK} stroke-width="1.6" />
        <path d="M40 -2 L290 -3" stroke="#7a5230" stroke-width="1.4" />
        <path d="M0 0 L30 -5 L30 5 Z" fill="#c9c2b4" stroke={INK} stroke-width="1.2" />
        <path d="M2 0 L22 0" stroke={INK} stroke-width="0.8" />
        <circle cx="20" cy="0" r="1.6" fill={INK} />
        <path d={index} fill={skin.to_owned()} stroke={INK} stroke-width="1.8" />
        <path d="M44 -2 C46 -8 54 -9 60 -8 L60 6 C52 7 46 6 45 3 Z" fill="#f3d9c4" stroke={INK} stroke-width="1" />
        <path d={thumb} fill={skin.to_owned()} stroke={INK} stroke-width="1.8" />
        <path d="M62 -12 C60 -18 64 -24 72 -26 L76 -16 C72 -13 66 -11 62 -12 Z" fill="#f3d9c4" stroke={INK} stroke-width="1" />
        <path d={creases} stroke={shade.to_owned()} stroke-width="1.4" fill="none" stroke-linecap="round" />
        <path d={knuckles} stroke={shade.to_owned()} stroke-width="1.6" fill="none" stroke-linecap="round" />
        <path d={veins} stroke={shade.to_owned()} stroke-width="1.2" fill="none" opacity="0.6" />
        <path d="M120 -36 C150 -40 180 -34 206 -24 M136 -2 C160 -6 190 -2 214 6" stroke="#f6dcc6" stroke-width="3" fill="none" opacity="0.5" stroke-linecap="round" />
    </g>)
}

/// The register, close: the porter's hand writes the new name.
fn register(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let (page, pen) = register_page(t, b4, 1.0);
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 8);
    let writing = ramp(t, b4 - 0.1, 0.3) * (1.0 - ramp(t, b4 + 5.2, 0.4));
    // the nib bobs as it forms the letters, and the hand rocks with it
    let busy = window(t, b4 + 0.3, b4 + 5.1, 0.2);
    let bob = busy * (4.0 * (t * 15.0).sin() + 2.0 * (t * 23.0).sin());
    let rock = busy * 2.4 * (t * 7.5).sin();
    let nib = (pen.0, pen.1 + bob);
    let angle = -33.0 + rock;
    let lift = (1.0 - writing) * 60.0;
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3b2a1c" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.55" />
        // the edge of the desk, an inkwell and the blotter beyond the book
        <g transform="translate(1546 700)">
            <ellipse cx="0" cy="34" rx="46" ry="12" fill="#000000" opacity="0.35" />
            <path d="M-36 30 L-30 -14 L30 -14 L36 30 Z" fill="#203034" stroke={INK} stroke-width="2" />
            <path d="M-30 -14 L-24 -30 L24 -30 L30 -14 Z" fill="#c9a14a" stroke={INK} stroke-width="1.6" />
            <path d="M-22 22 L-18 -8" stroke="#9fd0d8" stroke-width="3" opacity="0.5" />
        </g>
        <circle cx="1500" cy="40" r="560" fill="url(#glow-lamp)" opacity={0.5 * lamp} />
        {page}
        <rect x="150" y="40" width="1320" height="720" fill="url(#vignette)" opacity="0.7" />
        <g opacity={writing}>
            <g transform={format!("translate({} {}) rotate({}) scale(1.3)", n(nib.0 - 22.0), n(nib.1 + 24.0 - lift), n(angle))} opacity="0.28">
                <path d="M44 -12 L150 -44 L250 -20 L250 100 L130 64 L60 26 Z" fill="#140c06" />
            </g>
            <g transform={format!("translate({} {}) rotate({}) scale(1.3)", n(nib.0), n(nib.1 - lift), n(angle))}>
                {writing_hand(PORTER.face.skin, PORTER.face.shade)}
            </g>
        </g>
    </g>)
}

/// The porter at his high desk passes his remark, a finger raised, his face in the lamp
/// light; the child sleeps in the crate beside the open register.
fn remark(t: f32, a: &Art) -> Svgr<'static> {
    let c = cue(a, 4, 1);
    let talk = window(t, c + 0.3, c + 5.0, 0.3);
    let mouth = talk * (0.25 + 0.55 * ((t * 11.0).sin() * 0.5 + 0.5)) * (0.5 + 0.5 * noise(t * 4.0, 3));
    let at = Place::new(470.0, 1000.0, 4.3);
    let lift = ease_in_out(progress(t, c - 0.4, 0.9));
    let wag = talk * 7.0 * (t * 5.0).sin();
    let mut pose = rig::stand();
    pose.lean = 10.0;
    pose.head = 6.0 - 10.0 * talk;
    pose.look = 0.1;
    pose.mouth = mouth;
    pose.brow = 0.2 + 0.7 * talk;
    pose.smile = 0.35 + 0.25 * talk;
    pose.far_arm = Arm { shoulder: 0.0, elbow: 0.0, wrist: 8.0, hand: Hand::Grip };
    pose.far_arm = PORTER.reach(at, &pose, false, (668.0, 548.0));
    pose.far_arm.wrist = 8.0;
    pose.far_arm.hand = Hand::Grip;
    pose.near_arm = Arm {
        shoulder: lerp(40.0, 40.0, lift),
        elbow: lerp(50.0, 94.0, lift),
        wrist: lerp(10.0, 42.0, lift) + wag,
        hand: if lift > 0.5 { Hand::Point } else { Hand::Open },
    };
    let pose = rig::alive(pose, t, 14);
    let far = PORTER.hand_at(at, &pose, false);
    let lamp = 0.88 + 0.12 * noise(t * 6.0, 5);
    let desk = 556.0;
    // ledgers on the shelves behind
    let mut books = Vec::new();
    let mut rng = Rng::new(404);
    for (shelf, y) in [118.0_f32, 214.0, 310.0].iter().enumerate() {
        let mut x = 34.0;
        while x < 316.0 {
            let w = rng.range(18.0, 34.0);
            let h = rng.range(56.0, 82.0);
            let lean = if rng.f() > 0.9 { rng.range(-8.0, 8.0) } else { 0.0 };
            let color = *rng.pick(&["#5a2a22", "#2f4a3a", "#4a3a22", "#3a3a52", "#6a4a2a", "#3a2a22"]);
            let spine = format!("M{} {} h{} M{} {} h{}", n(x + 3.0), n(y - h + 10.0), n(w - 6.0), n(x + 3.0), n(y - 14.0), n(w - 6.0));
            books.push(svgr!(<g transform={format!("rotate({lean:.1} {} {})", n(x), n(*y))}>
                <rect x={x} y={y - h} width={w} height={h} fill={color} stroke={INK} stroke-width="1.4" />
                <path d={spine} stroke="#c9a14a" stroke-width="1.6" opacity="0.7" />
                <rect x={x + 4.0} y={y - h * 0.62} width={w - 8.0} height="12" fill="#d9c9a8" opacity="0.55" />
            </g>));
            x += w + rng.range(0.0, 3.0);
            if shelf == 2 && x > 200.0 {
                break;
            }
        }
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2b2419" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.5" />
        <path d="M-10 40 H1640" stroke="#1f1912" stroke-width="10" />
        // the window and the sleet beyond it
        <g>
            <rect x="1130" y="74" width="300" height="250" fill="#101722" />
            <circle cx="1340" cy="300" r="120" fill="url(#glow-white)" opacity="0.08" />
            <clipPath id="ch01-remark-win"><rect x="1130" y="74" width="300" height="250" /></clipPath>
            <g clip-path="url(#ch01-remark-win)">
                <path d="M1130 290 L1200 276 L1260 284 L1330 270 L1430 282 V330 H1130 Z" fill="#0b0f15" />
                {scenery::precipitation(21, 900, t, Fall::Sleet, "#9fb0bf", 0.55)}
            </g>
            <path d="M1280 74 V324 M1130 199 H1430" stroke="#3a2a1c" stroke-width="9" />
            <rect x="1118" y="62" width="324" height="274" fill="none" stroke="#2a1d12" stroke-width="14" />
            <rect x="1104" y="332" width="352" height="16" fill="#3a2a1c" stroke={INK} stroke-width="2" />
        </g>
        // the clock and the year's tally on the wall
        <g transform="translate(960 150)">
            <circle r="50" fill="#e9dfc4" stroke="#4a3418" stroke-width="8" />
            <circle r="40" fill="none" stroke="#9a8a6a" stroke-width="1" />
            <path d="M0 -40 v7 M40 0 h-7 M0 40 v-7 M-40 0 h7 M20 -34.6 l-2 3.4 M34.6 -20 l-3.4 2 M34.6 20 l-3.4 -2 M20 34.6 l-2 -3.4 M-20 34.6 l2 -3.4 M-34.6 20 l3.4 -2 M-34.6 -20 l3.4 2 M-20 -34.6 l2 3.4" stroke={INK} stroke-width="1.6" />
            <path d="M0 0 L-6 -26 M0 0 L26 2" stroke={INK} stroke-width="3" stroke-linecap="round" />
            <circle r="3" fill={INK} />
        </g>
        <g transform="translate(780 250)">
            <rect x="0" y="0" width="104" height="128" fill="#e2d6bb" stroke={INK} stroke-width="1.6" />
            <rect x="0" y="0" width="104" height="28" fill={RED_INK} />
            <text x="52" y="19" text-anchor="middle" font-family={SERIF_SC} font-size="13" letter-spacing="1" fill="#f3ead2">"December"</text>
            <text x="52" y="62" text-anchor="middle" font-family={SERIF} font-size="30" fill={INK}>"21"</text>
            <text x="52" y="84" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="13" fill={INK_SOFT}>"2031"</text>
            <path d="M14 100 H90 M14 110 H80" stroke="#8a7a5e" stroke-width="1.4" />
            <circle cx="52" cy="-6" r="3" fill="#8a7a5e" />
        </g>
        // shelves of old registers
        <path d="M24 118 H326 M24 214 H326 M24 310 H326" stroke="#3a2a1c" stroke-width="9" />
        {books}
        <circle cx="860" cy="515" r={660.0 * lamp} fill="url(#glow-lamp)" opacity="0.5" />
        {PORTER.draw(at, &pose, t)}
        <circle cx="610" cy="280" r="190" fill="url(#glow-lamp)" opacity={0.22 * lamp} />
        // the desk, and on it the register, the ink, the lamp and the crate
        <path d={format!("M-10 {} L1640 {} L1640 812 L-10 812 Z", n(desk), n(desk))} fill="#4a3322" stroke={INK} stroke-width="3" />
        <path d={format!("M-10 {} H1640", n(desk + 22.0))} stroke="#2a1d12" stroke-width="4" />
        <path d={format!("M60 {} h360 v150 h-360 Z M500 {} h360 v150 h-360 Z M940 {} h360 v150 h-360 Z M1380 {} h300 v150 h-300 Z", n(desk + 50.0), n(desk + 50.0), n(desk + 50.0), n(desk + 50.0))} fill="none" stroke="#2a1d12" stroke-width="3" />
        <rect x="-10" y={desk} width="1640" height="260" fill="url(#hatch-2)" opacity="0.42" />
        <path d={format!("M-10 {} H1640", n(desk + 2.0))} stroke="#7a5a3a" stroke-width="2" opacity="0.7" />
        <g fill="#c9a14a" stroke={INK} stroke-width="1.2">
            <path d={format!("M226 {y} h28 v6 h-28 Z M666 {y} h28 v6 h-28 Z M1106 {y} h28 v6 h-28 Z M1516 {y} h28 v6 h-28 Z", y = n(desk + 120.0))} />
        </g>
        <path d={format!("M240 {y} v10 M680 {y} v10 M1120 {y} v10 M1530 {y} v10", y = n(desk + 96.0))} stroke={INK} stroke-width="3" />
        <circle cx="860" cy={desk + 10.0} r={340.0 * lamp} fill="url(#glow-lamp)" opacity="0.3" />
        <path d={format!("M560 {} L700 {} L712 {} L548 {} Z", n(desk - 10.0), n(desk - 12.0), n(desk + 6.0), n(desk + 8.0))} fill="#efe3c8" stroke={INK} stroke-width="1.6" />
        <path d={format!("M700 {} L842 {} L860 {} L712 {} Z", n(desk - 12.0), n(desk - 10.0), n(desk + 8.0), n(desk + 6.0))} fill="#f2e7cd" stroke={INK} stroke-width="1.6" />
        <path d={format!("M572 {} L694 {} M568 {} L696 {} M716 {} L836 {} M720 {} L842 {}", n(desk - 4.0), n(desk - 6.0), n(desk + 1.0), n(desk), n(desk - 6.0), n(desk - 4.0), n(desk), n(desk + 1.0))} stroke="#93a5ad" stroke-width="1" />
        <text x="724" y={desk - 2.0} font-family={SCRIPT} font-size="11" fill="#1c2a44">"Thallium Fenn"</text>
        <g transform={format!("translate(930 {})", n(desk))}>
            <path d="M-14 0 L-11 -18 L11 -18 L14 0 Z" fill="#203034" stroke={INK} stroke-width="1.4" />
            <path d="M-11 -18 L-8 -24 L8 -24 L11 -18 Z" fill="#c9a14a" stroke={INK} stroke-width="1.2" />
            <path d="M2 -24 L30 -70" stroke="#3a2414" stroke-width="3" stroke-linecap="round" />
        </g>
        {lantern(1010.0, desk - 84.0, 2.2, t, 4)}
        {crate_box(1300.0, desk + 4.0, 1.7, t, 0.0, false)}
        <path d={format!("M{} {} l-6 4 l4 4", n(far.0), n(far.1))} stroke="none" fill="none" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#vignette)" />
    </g>)
}

/// A green shoot comes up through the step beside the sleeping child, and the green line
/// draws itself along the far edge of the marsh.
fn shoot(t: f32, a: &Art) -> Svgr<'static> {
    let b5 = a.beat(5);
    let grow = ease_out(progress(t, b5 + 0.6, 5.5));
    let leaves = ease_out(progress(t, b5 + 3.6, 3.0));
    let line = ease_in_out(progress(t, b5 + 6.0, 3.2));
    let glow = 0.25 + 0.75 * grow;
    let push = 1.0 + 0.08 * ease_in_out(progress(t, b5, 11.0));
    let cam = camera(push, 1000.0, 520.0);
    let stem_top = (1102.0 - 10.0 * grow, 560.0 - 120.0 * grow);
    let stem = curve(&[(1104.0, 562.0), (1110.0, 560.0 - 50.0 * grow), (1098.0, 560.0 - 90.0 * grow), stem_top]);
    let leaf = |side: f32| {
        let s = leaves;
        let tip = (stem_top.0 + side * 46.0 * s, stem_top.1 - 18.0 * s);
        format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(stem_top.0), n(stem_top.1), n(stem_top.0 + side * 20.0 * s), n(stem_top.1 - 34.0 * s), n(tip.0), n(tip.1),
            n(stem_top.0 + side * 28.0 * s), n(stem_top.1 + 6.0 * s), n(stem_top.0), n(stem_top.1)
        )
    };
    let vein = |side: f32| {
        let s = leaves;
        format!("M{} {} Q{} {} {} {}", n(stem_top.0), n(stem_top.1), n(stem_top.0 + side * 22.0 * s), n(stem_top.1 - 16.0 * s), n(stem_top.0 + side * 40.0 * s), n(stem_top.1 - 16.0 * s))
    };
    let mut stones = String::new();
    let mut rng = Rng::new(5);
    for i in 0..9 {
        let x = -10.0 + i as f32 * 190.0 + rng.range(-20.0, 20.0);
        let _ = write!(stones, "M{} 562 l{} 116 ", n(x), n(rng.range(-10.0, 10.0)));
    }
    let mut chisel = String::new();
    for _ in 0..140 {
        let x = rng.range(-10.0, 1630.0);
        let y = rng.range(570.0, 676.0);
        let _ = write!(chisel, "M{} {} l{} {} ", n(x), n(y), n(rng.range(2.0, 7.0)), n(rng.range(-1.0, 1.0)));
    }
    let snow_depth = ramp(t, 0.0, 8.0);
    let door = 0.85 + 0.15 * noise(t * 5.0, 6);
    svgr!(<g>
        {land::sky(Sky::Night, t)}
        <g transform={cam}>
            {land::clouds(Sky::Night, t, 23, 30.0, 200.0, 4, 1.1)}
            {land::city(Era::Drowned, Sky::Night, t, 17, 400.0, 0.4, false)}
            {land::river(Sky::Night, t, 432.0, 500.0, 3)}
            {land::lights_on_water(&[300.0, 820.0, 1300.0], 432.0, Sky::Night, t)}
            {book::green_line(0.0, 437.0, 1620.0 * line, line * 0.9)}
            <path d="M-20 474 C300 466 600 480 900 470 C1200 462 1400 476 1640 468 V560 H-20 Z" fill="#0f1215" />
            {land::reeds(-20.0, 1640.0, 520.0, 56.0, t, 57, Sky::Night, 0.5, 0.3)}
            // the step, its stones and its snow
            <rect x="-10" y="560" width="1640" height="120" fill="#6a645d" stroke={INK} stroke-width="2" />
            <path d={stones} stroke={INK} stroke-width="1.4" />
            <path d={chisel} stroke="#4e4943" stroke-width="0.9" />
            <rect x="-10" y="560" width="1640" height="120" fill="url(#hatch-1)" opacity="0.35" />
            <path d={format!("M-10 562 Q200 {} 420 560 T 900 560 T1640 561", n(558.0 - 4.0 * snow_depth))} stroke="#eef2f5" stroke-width={2.0 + 4.0 * snow_depth} fill="none" opacity="0.85" />
            <rect x="-10" y="680" width="1640" height="130" fill="#4e4943" stroke={INK} stroke-width="2" />
            <rect x="-10" y="680" width="1640" height="130" fill="url(#hatch-3)" opacity="0.5" />
            <path d="M-10 682 Q400 678 800 683 T1640 681" stroke="#e4e9ee" stroke-width={2.0 + 3.0 * snow_depth} fill="none" opacity="0.7" />
            // the door of the Intake, ajar, its light across the step
            <path d={format!("M1380 560 L1460 560 L1640 690 L1640 812 L1250 812 Z")} fill={LAMP} opacity={0.14 * door} />
            <rect x="1440" y="-20" width="200" height="580" fill="#2d241c" />
            <rect x="1440" y="-20" width="44" height="580" fill="#a89a7e" stroke={INK} stroke-width="2" />
            <rect x="1440" y="-20" width="44" height="580" fill="url(#hatch-1)" opacity="0.4" />
            <path d="M1440 80 h44 M1440 190 h44 M1440 300 h44 M1440 410 h44 M1440 520 h44" stroke={INK} stroke-width="1.2" />
            <rect x="1484" y="-20" width="20" height="580" fill={LAMP} opacity={0.75 * door} />
            <circle cx="1494" cy="400" r="260" fill="url(#glow-lamp)" opacity={0.3 * door} />
            <g transform="translate(1340 560)">
                <path d="M-30 0 V-30 M30 0 V-30 M-34 -30 H34" stroke="#2a2622" stroke-width="5" fill="none" />
                <path d="M-30 -32 q30 -6 60 0" stroke="#eef2f5" stroke-width="3" fill="none" opacity={0.4 + 0.5 * snow_depth} />
            </g>
            <path d="M1104 562 L1092 598 L1110 640 L1102 680" stroke={INK} stroke-width="2.5" fill="none" />
            <ellipse cx="600" cy="566" rx="280" ry="16" fill="#000000" opacity="0.3" />
            {crate_box(600.0, 562.0, 3.2, t, 0.3 + 0.6 * snow_depth, true)}
            <circle cx={stem_top.0} cy={stem_top.1} r={150.0 * glow} fill="url(#glow-green)" opacity={glow * 0.8} />
            <path d={stem} stroke={LEAF} stroke-width="6" stroke-linecap="round" fill="none" />
            <path d={leaf(1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.5" opacity={leaves} />
            <path d={leaf(-1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.5" opacity={leaves} />
            <path d={format!("{} {}", vein(1.0), vein(-1.0))} stroke="#3f7a2e" stroke-width="1.1" fill="none" opacity={leaves} />
        </g>
        {scenery::precipitation(23, 150, t, Fall::Snow, "#e8edf2", 0.75)}
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#vignette)" />
    </g>)
}
