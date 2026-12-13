//! Chapter the Fifth: In Which the World Begins to Change.
//! A montage in which colour first comes into the book: the Ledger's first TRUE, the
//! salt-and-iron cell, the Heap falling silent, the crystal sponge in the desert, the
//! painted roofs of London, the sea wall that heals itself, and the weighing at the bench.
use super::cut;
use crate::figures::{Figure, Kind};
use crate::scenery::*;
use crate::style::*;
use crate::{Art, book};
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let heap_cue = a.timing.lines[1].cues.get(1).map_or(a.beat(1) + 6.0, |c| c.start);
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 7] = [
        (0.0, ledger),
        (a.beat(1) - 0.2, cell),
        (heap_cue + 0.35, school),
        (a.beat(2) - 0.2, sponge),
        (a.beat(3) - 0.2, roofs),
        (a.beat(4) - 0.2, sea_wall),
        (a.beat(5) - 0.2, bench),
    ];
    cut(a.t, &shots, 1.0, a)
}

/// A dip pen with its nib at (x, y), leaning back to the right.
fn pen(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate(34)", n(x), n(y))} opacity={opacity}>
        <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
        <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L0 -18" stroke={INK} stroke-width="0.6" />
    </g>)
}

/// Shot A: the Ledger, and the first entry that is TRUE.
fn ledger(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    let number = ease_in_out(progress(t, b0 + 0.1, 0.8));
    let name = ease_in_out(progress(t, b0 + 0.9, 1.7));
    let word = ease_in_out(progress(t, b0 + 2.95, 0.8));
    let glow = ramp(t, b0 + 3.1, 1.0) * (0.85 + 0.15 * (t * 2.4).sin());
    let zoom = 1.0 + 0.16 * ease_in_out(progress(t, 6.4, 7.5));
    let cam = camera(zoom, 760.0, 520.0);
    let rules: String = (0..13).map(|i| format!("M250 {} H1390 ", 196 + i * 48)).collect();
    let old: [(&str, &str); 6] = [
        ("2,109", "Li4Co2Ti3O10 · predicted stable"),
        ("2,110", "K2Mn7F19 · predicted stable"),
        ("2,111", "Ba2CuSnO4 · predicted a conductor"),
        ("2,112", "CsV3Sb5Se · predicted stable"),
        ("2,113", "Mg3Bi2Te6 · predicted a magnet"),
        ("2,114", "Rb2Co3P4 · predicted stable"),
    ];
    let rows: Vec<Svgr> = old
        .iter()
        .enumerate()
        .map(|(i, (no, what))| {
            let y = 189.0 + i as f32 * 48.0;
            svgr!(<g font-family={SCRIPT} fill="#3d4a5e" opacity="0.85">
                <text x="262" y={y} font-size="24">{no.to_string()}</text>
                <text x="370" y={y} font-size="25">{what.to_string()}</text>
                <text x="1210" y={y} font-size="25" fill="#8a3a2a">"failed"</text>
            </g>)
        })
        .collect();
    let y_new = 189.0 + 6.0 * 48.0;
    // The pen follows each stroke and glides across the gaps between them; it fades in
    // before the first and out after the last, so it never pops.
    let nib = if word > 0.0 {
        (1206.0 + 110.0 * word, y_new - 4.0)
    } else if t > b0 + 2.6 {
        let p = smooth((t - (b0 + 2.6)) / 0.35);
        (lerp(890.0, 1206.0, p), y_new - lerp(2.0, 4.0, p))
    } else if name > 0.0 {
        (370.0 + 520.0 * name, y_new - 2.0)
    } else if t > b0 + 0.9 {
        (332.0 + 38.0 * smooth((t - (b0 + 0.9)) / 0.05), y_new - 2.0)
    } else {
        (262.0 + 70.0 * number, y_new - 2.0)
    };
    let pen_opacity = ramp(t, b0 - 0.25, 0.3) * (1.0 - ramp(t, b0 + 3.8, 0.4));
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 8);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3b2a1c" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.55" />
        <circle cx="1480" cy="60" r="560" fill="url(#glow-lamp)" opacity={0.45 * lamp} />
        <g transform={cam}>
            <path d="M200 52 Q800 30 1440 56 L1440 776 Q800 752 200 780 Z" fill="#f2e7cd" stroke={INK} stroke-width="2" />
            <path d="M200 52 L246 52 L246 780 L200 780 Z" fill="url(#hatch-1)" opacity="0.32" />
            <path d={rules} stroke="#93a5ad" stroke-width="1" opacity="0.6" />
            <path d="M352 150 V748 M1190 150 V748" stroke="#b0453a" stroke-width="1" opacity="0.5" />
            <text x="820" y="104" text-anchor="middle" font-family={SCRIPT} font-size="46" fill={INK}>"Ledger of Assays"</text>
            <text x="820" y="138" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="22" fill={INK_SOFT}>"A. Thrum · Lime Street Wharf · vol. xiv"</text>
            {rows}
            <clipPath id="ch05-no"><rect x="256" y={y_new - 40.0} width={(80.0 * number).max(0.1)} height="56" /></clipPath>
            <text x="262" y={y_new} font-family={SCRIPT} font-size="24" fill="#1c2a44" clip-path="url(#ch05-no)">"2,115"</text>
            <clipPath id="ch05-name"><rect x="364" y={y_new - 44.0} width={(540.0 * name).max(0.1)} height="60" /></clipPath>
            <text x="370" y={y_new} font-family={SCRIPT} font-size="27" fill="#1c2a44" clip-path="url(#ch05-name)">"NaFePO4 · a cell of salt and iron"</text>
            <circle cx="1262" cy={y_new - 12.0} r="150" fill="url(#glow-green)" opacity={glow * 0.85} />
            <clipPath id="ch05-word"><rect x="1200" y={y_new - 50.0} width={(130.0 * word).max(0.1)} height="70" /></clipPath>
            <text x="1208" y={y_new + 2.0} font-family={SCRIPT} font-size="40" fill="#1f7a12" clip-path="url(#ch05-word)">"TRUE"</text>
            {pen(nib.0, nib.1, pen_opacity)}
        </g>
    </g>)
}

/// Shot B: the salt-and-iron cell, engraved like a plate in an encyclopaedia.
fn cell(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let cut_away = ramp(t, b1 + 0.6, 1.0);
    let labels = |i: usize| ramp(t, b1 + 0.7 + i as f32 * 0.45, 0.6);
    // "as dull as a doorstop" starts 2.2 s into the line, "that wanted no cobalt" 4.0 s
    let doorstop = ramp(t, b1 + 2.0, 0.7);
    let no_cobalt = ramp(t, b1 + 3.9, 0.5);
    let strike = ease_out(progress(t, b1 + 4.5, 0.5));
    let title = ramp(t, b1 - 0.2, 0.8);
    // sodium ions shuttle through the separator
    let mut ions = Vec::new();
    for i in 0..9 {
        let phase = i as f32 * 0.7;
        let u = 0.5 + 0.5 * ((t * 1.1 + phase).sin());
        let x = 512.0 + u * 300.0;
        let y = 300.0 + (i as f32 * 37.0) % 260.0;
        ions.push(svgr!(<g opacity={cut_away}>
            <circle cx={x} cy={y} r="20" fill="url(#glow-lamp)" opacity="0.65" />
            <circle cx={x} cy={y} r="7.5" fill="#ffb347" stroke={INK} stroke-width="1.2" />
            <text x={x} y={y + 3.5} text-anchor="middle" font-family={SERIF} font-size="9" fill={INK}>"+"</text>
        </g>));
    }
    let leader = |x1: f32, y1: f32, x2: f32, y2: f32, label: &'static str, o: f32| {
        let (tx, anchor) = if x2 < x1 { (x2 - 8.0, "end") } else { (x2 + 8.0, "start") };
        svgr!(<g opacity={o}>
            <path d={format!("M{x1} {y1} L{x2} {y2}")} stroke={INK} stroke-width="1.1" fill="none" />
            <circle cx={x1} cy={y1} r="3" fill={INK} />
            <text x={tx} y={y2 + 7.0} text-anchor={anchor} font-family={SERIF} font-style="italic" font-size="27" fill={INK}>{label}</text>
        </g>)
    };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#efe3c8" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.08" />
        <g opacity={title}>
            <text x="810" y="84" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="40" fill={INK}>"Fig. I. — The Cell of Salt and Iron."</text>
            {book::rule(810.0, 112.0, 220.0, INK, 1.0)}
        </g>
        <path d="M420 230 L480 180 L960 180 L900 230 Z" fill="#a19d95" stroke={INK} stroke-width="2.2" />
        <path d="M420 230 L480 180 L960 180 L900 230 Z" fill="url(#hatch-1)" opacity="0.3" />
        <path d="M900 230 L960 180 L960 590 L900 640 Z" fill="#6f6c66" stroke={INK} stroke-width="2.2" />
        <path d="M900 230 L960 180 L960 590 L900 640 Z" fill="url(#hatch-3)" opacity="0.45" />
        <rect x="420" y="230" width="480" height="410" fill="#8d8a84" stroke={INK} stroke-width="2.4" />
        <rect x="420" y="230" width="480" height="410" fill="url(#hatch-1)" opacity="0.25" />
        <path d="M520 190 a26 9 0 1 0 52 0 v-26 a26 9 0 1 0 -52 0 Z" fill="#b4b0a8" stroke={INK} stroke-width="1.8" />
        <path d="M800 190 a26 9 0 1 0 52 0 v-26 a26 9 0 1 0 -52 0 Z" fill="#b4b0a8" stroke={INK} stroke-width="1.8" />
        <path d="M536 163 H556" stroke={INK} stroke-width="3" />
        <text x="826" y="172" text-anchor="middle" font-family={SERIF} font-size="26" fill={INK}>"+"</text>
        <g opacity={cut_away}>
            <rect x="460" y="270" width="400" height="330" fill="#efe3c8" stroke={INK} stroke-width="1.6" />
            <rect x="466" y="276" width="96" height="318" fill="#2b2a28" />
            <rect x="466" y="276" width="96" height="318" fill="url(#hatch-light)" opacity="0.4" />
            <rect x="652" y="276" width="10" height="318" fill="none" stroke={INK} stroke-width="1" stroke-dasharray="4 5" />
            <rect x="752" y="276" width="102" height="318" fill="#8a5d46" />
            <rect x="752" y="276" width="102" height="318" fill="url(#hatch-2)" opacity="0.35" />
            <rect x="562" y="276" width="190" height="318" fill="#d9e4e8" opacity="0.55" />
            <path d="M466 276 V594 M854 276 V594" stroke="#b87333" stroke-width="4" />
        </g>
        {ions}
        {leader(510.0, 330.0, 380.0, 300.0, "hard carbon", labels(0))}
        {leader(700.0, 470.0, 980.0, 300.0, "salt: sodium, Na", labels(1))}
        {leader(800.0, 520.0, 980.0, 420.0, "iron phosphate, Fe", labels(2))}
        <g opacity={doorstop}>
            <path d="M1050 650 L1330 650 L1330 568 Z" fill="#8d8a84" stroke={INK} stroke-width="2" />
            <path d="M1050 650 L1330 650 L1330 568 Z" fill="url(#hatch-1)" opacity="0.35" />
            <text x="1190" y="700" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="24" fill={INK}>"Fig. II. — A doorstop, for comparison."</text>
        </g>
        <text x="1250" y="200" text-anchor="middle" font-family={DISPLAY_SC} font-size="78" letter-spacing="6" fill={INK} opacity={labels(1)}>"Na · Fe"</text>
        <g opacity={no_cobalt}>
            {book::element_tile(1360.0, 330.0, 120.0, 27, "Co", "Cobalt", "#2f4d8f", 0.0)}
            <path d={format!("M1360 330 L{} {} M1480 330 L{} {}", n(1360.0 + 120.0 * strike), n(330.0 + 120.0 * strike), n(1480.0 - 120.0 * strike), n(330.0 + 120.0 * strike))} stroke={RED_INK} stroke-width="6" stroke-linecap="round" />
            <text x="1420" y="490" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="28" fill={RED_INK}>"none wanted"</text>
        </g>
        <path d="M380 640 H1000" stroke={INK} stroke-width="1.5" opacity="0.5" />
    </g>)
}

/// A point on a cubic Bézier.
fn bezier(p: [(f32, f32); 4], u: f32) -> (f32, f32) {
    let v = 1.0 - u;
    let a = v * v * v;
    let b = 3.0 * v * v * u;
    let c = 3.0 * v * u * u;
    let d = u * u * u;
    (
        a * p[0].0 + b * p[1].0 + c * p[2].0 + d * p[3].0,
        a * p[0].1 + b * p[1].1 + c * p[2].1 + d * p[3].1,
    )
}

/// Shot B2: the Heap falls silent and the cell-larks walk to school.
fn school(t: f32, a: &Art) -> Svgr<'static> {
    // "and the Heap at Erith fell silent" (cue start), "and the cell-larks were sent to school" (+2.2 s)
    let cue = a.timing.lines[1].cues.get(1).map_or(a.beat(1) + 6.0, |c| c.start);
    let start = cue - 0.9;
    let clear = ramp(t, cue + 0.5, 3.0);
    let ring = ramp(t, cue + 2.2, 0.6);
    let bell = (t * 5.0).sin() * 26.0 * ring;
    let path = [(250.0, 800.0), (560.0, 700.0), (900.0, 690.0), (1250.0, 612.0)];
    let mut track = String::new();
    for i in 0..=24 {
        let (x, y) = bezier(path, i as f32 / 24.0);
        let _ = write!(track, "{}{} {} ", if i == 0 { "M" } else { "L" }, n(x), n(y));
    }
    let mut children = Vec::new();
    for i in 0..8 {
        let u = clamp01(-0.12 * i as f32 + (t - start) * 0.085 + 0.05);
        if u <= 0.0 || u >= 0.99 {
            continue;
        }
        let (x, y) = bezier(path, u);
        let scale = lerp(1.7, 0.75, u);
        let kind = if i % 3 == 1 { Kind::Girl } else { Kind::Boy };
        children.push(
            Figure::new(kind, x, y, scale)
                .time(t + i as f32)
                .walk(t * 7.0 + i as f32)
                .seed(i as u32 + 3)
                .draw(),
        );
    }
    let birds: Vec<Svgr> = (0..5)
        .map(|i| {
            let x = 300.0 + i as f32 * 90.0 + (t - start) * 28.0;
            let y = 150.0 + (i as f32 * 1.7).sin() * 40.0 + (t * 3.0 + i as f32).sin() * 4.0;
            let w = 9.0 + (t * 9.0 + i as f32).sin() * 3.0;
            svgr!(<path d={format!("M{} {} q{} {} {} 0 q{} {} {} 0", n(x - w), n(y), n(w / 2.0), n(-w / 1.5), n(w), n(w / 2.0), n(-w / 1.5), n(w))} stroke={INK} stroke-width="1.8" fill="none" opacity={clear} />)
        })
        .collect();
    let grass = mix("#565044", "#6f8a4a", clear);
    svgr!(<g>
        {sky("sky-smog", 0.25)}
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#sky-day)" opacity={clear * 0.85} />
        {birds}
        {heap((520.0, 250.0), 980.0, 650.0, t, 1.0 - clear, 0.0)}
        {smoke(420.0, 360.0, t, 5, 1.0, "#57524a", 0.55 * (1.0 - clear))}
        {smoke(650.0, 300.0, t + 2.0, 6, 0.8, "#57524a", 0.5 * (1.0 - clear))}
        <path d="M-20 640 C300 610 700 660 1000 600 C1200 560 1450 590 1640 570 L1640 812 L-20 812 Z" fill={grass} stroke={INK} stroke-width="2" />
        <path d="M-20 640 C300 610 700 660 1000 600 C1200 560 1450 590 1640 570 L1640 812 L-20 812 Z" fill="url(#hatch-1)" opacity="0.35" />
        <path d={track.clone()} stroke="#c2ad83" stroke-width="30" stroke-linecap="round" fill="none" />
        <path d={track} stroke={INK} stroke-width="1" stroke-dasharray="3 9" fill="none" opacity="0.5" />
        <rect x="1240" y="440" width="260" height="176" fill={BRICK} stroke={INK} stroke-width="2" />
        <rect x="1240" y="440" width="260" height="176" fill="url(#bricks)" opacity="0.35" />
        <path d="M1220 444 L1370 360 L1520 444 Z" fill="#5d5f63" stroke={INK} stroke-width="2" />
        <path d="M1220 444 L1370 360 L1520 444 Z" fill="url(#hatch-2)" opacity="0.4" />
        <rect x="1346" y="300" width="48" height="64" fill="#efe3c8" stroke={INK} stroke-width="2" />
        <path d="M1338 304 L1370 276 L1402 304 Z" fill="#5d5f63" stroke={INK} stroke-width="2" />
        <g transform={format!("rotate({:.1} 1370 312)", bell)}>
            <path d="M1370 312 L1370 318 M1356 346 Q1356 318 1370 318 Q1384 318 1384 346 Z" fill={GOLD} stroke={INK} stroke-width="1.6" />
            <circle cx="1370" cy="350" r="3.5" fill={INK} />
        </g>
        <path d="M1412 326 q8 8 0 16 M1424 320 q12 14 0 28" stroke={INK} stroke-width="1.6" fill="none" opacity={ring * (0.5 + 0.5 * (t * 5.0).cos().abs())} />
        <path d="M1272 520 v-36 a18 18 0 0 1 36 0 v36 Z M1432 520 v-36 a18 18 0 0 1 36 0 v36 Z" fill={LAMP} stroke={INK} stroke-width="1.6" />
        <path d="M1346 616 v-62 a24 24 0 0 1 48 0 v62 Z" fill="#2a1d14" stroke={INK} stroke-width="1.8" />
        <text x="1370" y="432" text-anchor="middle" font-family={SERIF_SC} font-size="17" letter-spacing="2" fill="#efe3c8">"School"</text>
        {children}
    </g>)
}

/// A porous framework, metal nodes joined by organic linkers, turned in three dimensions;
/// its eight pores fill with water as it drinks (`fill` 0..1).
fn framework(cx: f32, cy: f32, size: f32, yaw: f32, pitch: f32, fill: f32) -> Svgr<'static> {
    let (sy, cyw) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let project = |p: [f32; 3]| -> (f32, f32, f32, f32) {
        let x = p[0] * cyw + p[2] * sy;
        let z = -p[0] * sy + p[2] * cyw;
        let y = p[1] * cp - z * sp;
        let z = p[1] * sp + z * cp;
        let persp = 4.0 / (4.0 + z);
        (cx + x * size * persp, cy + y * size * persp, persp, z)
    };
    let idx = |i: i32, j: i32, k: i32| ((i + 1) * 9 + (j + 1) * 3 + (k + 1)) as usize;
    let mut nodes = Vec::with_capacity(27);
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                nodes.push(project([i as f32, j as f32, k as f32]));
            }
        }
    }
    let mut struts = String::new();
    let mut linkers = String::new();
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                let a = idx(i, j, k);
                let mut ends = Vec::new();
                if i < 1 {
                    ends.push(idx(i + 1, j, k));
                }
                if j < 1 {
                    ends.push(idx(i, j + 1, k));
                }
                if k < 1 {
                    ends.push(idx(i, j, k + 1));
                }
                for b in ends {
                    let (pa, pb) = (nodes[a], nodes[b]);
                    let _ = write!(struts, "M{} {} L{} {} ", n(pa.0), n(pa.1), n(pb.0), n(pb.1));
                    let (mx, my, s) = ((pa.0 + pb.0) / 2.0, (pa.1 + pb.1) / 2.0, (pa.2 + pb.2) / 2.0);
                    let r = 9.0 * s;
                    for h in 0..6 {
                        let ang = std::f32::consts::FRAC_PI_3 * h as f32 + yaw * 0.5;
                        let _ = write!(linkers, "{}{} {} ", if h == 0 { "M" } else { "L" }, n(mx + ang.cos() * r), n(my + ang.sin() * r));
                    }
                    linkers.push_str("Z ");
                }
            }
        }
    }
    let mut pores = Vec::new();
    let mut centres: Vec<(f32, f32, f32, f32)> = Vec::new();
    for x in [-0.5, 0.5] {
        for y in [-0.5, 0.5] {
            for z in [-0.5, 0.5] {
                centres.push(project([x, y, z]));
            }
        }
    }
    centres.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));
    for (px, py, s, _) in &centres {
        let r = 0.33 * size * s * fill;
        if r > 0.5 {
            pores.push(svgr!(<g>
                <circle cx={*px} cy={*py} r={r} fill={WATER} opacity="0.55" stroke={CRYSTAL_DEEP} stroke-width="1" />
                <circle cx={px - r * 0.35} cy={py - r * 0.38} r={r * 0.25} fill="#ffffff" opacity="0.6" />
            </g>));
        }
    }
    let mut order: Vec<usize> = (0..nodes.len()).collect();
    order.sort_by(|a, b| nodes[*b].3.partial_cmp(&nodes[*a].3).unwrap_or(std::cmp::Ordering::Equal));
    let mut beads = String::new();
    let mut shine = String::new();
    for i in order {
        let (x, y, s, _) = nodes[i];
        let r = 8.5 * s;
        let _ = write!(beads, "M{} {} h{} v{} h-{} Z ", n(x - r), n(y - r), n(2.0 * r), n(2.0 * r), n(2.0 * r));
        let _ = write!(shine, "M{} {} h{} v{} h-{} Z ", n(x - r * 0.6), n(y - r * 0.6), n(r * 0.5), n(r * 0.5), n(r * 0.5));
    }
    svgr!(<g>
        <circle cx={cx} cy={cy} r={size * 1.9} fill="url(#glow-blue)" opacity={0.25 + 0.3 * fill} />
        {pores}
        <path d={struts.clone()} stroke={INK} stroke-width="5" fill="none" stroke-linecap="round" />
        <path d={struts} stroke="#b9c7cf" stroke-width="2" fill="none" stroke-linecap="round" />
        <path d={linkers} fill="#efe3c8" stroke={INK} stroke-width="1.3" />
        <path d={beads} fill={CRYSTAL_DEEP} stroke={INK} stroke-width="1.4" />
        <path d={shine} fill="#e8fbff" opacity="0.8" />
    </g>)
}

/// Shot C: a crystal sponge drinking the desert air.
fn sponge(t: f32, a: &Art) -> Svgr<'static> {
    let b2 = a.beat(2);
    let wet = ease_in_out(progress(t, b2 + 0.3, 3.2));
    let level = ease_out(progress(t, b2 + 1.0, 4.5));
    let sprout = ease_out(progress(t, b2 + 1.8, 3.5));
    let yaw = 0.5 + t * 0.22;
    // motes of moisture spiralling in toward the sponge
    let mut motes = String::new();
    let mut rng = Rng::new(55);
    for _ in 0..40 {
        let ang0 = rng.f() * std::f32::consts::TAU;
        let speed = rng.range(0.1, 0.18);
        let life = (t * speed + rng.f()).fract();
        let r = 460.0 * (1.0 - life) + 40.0;
        let ang = ang0 + life * 2.5;
        let x = 780.0 + ang.cos() * r;
        let y = 350.0 + ang.sin() * r * 0.55;
        let s = 1.8 + 2.6 * life;
        let _ = write!(motes, "M{} {} m-{s:.1} 0 a{s:.1} {s:.1} 0 1 0 {:.1} 0 a{s:.1} {s:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), s * 2.0, s * 2.0);
    }
    // a drop falls from the funnel into the jar every so often
    let drops: Vec<Svgr> = (0..3)
        .map(|i| {
            let cycle = ((t - b2 - 0.8 + i as f32 * 0.37) / 1.1).rem_euclid(1.0);
            let y = 505.0 + 150.0 * cycle * cycle;
            let o = if t > b2 + 0.8 { 1.0 - ramp(cycle, 0.9, 0.1) } else { 0.0 };
            svgr!(<path d={format!("M780 {} q-5 9 0 12 q5 -3 0 -12 Z", n(y))} fill={CRYSTAL_DEEP} opacity={o} />)
        })
        .collect();
    let water_top = 700.0 - 80.0 * level;
    let leaf = |side: f32, size: f32, y: f32| {
        let s = sprout * size;
        format!(
            "M1000 {} q{} {} {} {} q{} {} {} {} Z",
            n(y),
            n(side * 18.0 * s),
            n(-30.0 * s),
            n(side * 48.0 * s),
            n(-16.0 * s),
            n(-side * 24.0 * s),
            n(20.0 * s),
            n(-side * 48.0 * s),
            n(16.0 * s)
        )
    };
    let stem_top = 700.0 - 100.0 * sprout;
    let shimmer: String = (0..6)
        .map(|i| {
            let y = 440.0 - ((t * 20.0 + i as f32 * 40.0) % 240.0);
            let x = 200.0 + i as f32 * 230.0;
            format!("M{} {} q15 -6 30 0 t30 0 t30 0 ", n(x), n(y))
        })
        .collect();
    svgr!(<g>
        {sky("sky-gold", 0.12)}
        <rect x="-10" y="-10" width="1640" height="812" fill="#f4c27a" opacity="0.22" />
        <circle cx="1330" cy="160" r="300" fill="url(#glow-gold)" opacity="0.85" />
        <circle cx="1330" cy="160" r="62" fill="#fff1c9" />
        <path d={shimmer} stroke="#fff6dd" stroke-width="1.6" fill="none" opacity="0.4" />
        <path d="M-20 470 C200 430 420 470 640 440 C900 400 1150 470 1640 430 L1640 812 L-20 812 Z" fill="#e6c48b" stroke={INK} stroke-width="1.6" />
        <path d="M-20 560 C260 500 520 590 820 540 C1100 495 1300 560 1640 520 L1640 812 L-20 812 Z" fill="#d6ac6a" stroke={INK} stroke-width="1.8" />
        <path d="M-20 560 C260 500 520 590 820 540 C1100 495 1300 560 1640 520 L1640 812 L-20 812 Z" fill="url(#stipple)" opacity="0.35" />
        <path d="M-20 690 C300 640 600 700 900 660 C1200 625 1400 680 1640 650 L1640 812 L-20 812 Z" fill="#c8995a" stroke={INK} stroke-width="2" />
        <path d="M-20 690 C300 640 600 700 900 660 C1200 625 1400 680 1640 650 L1640 812 L-20 812 Z" fill="url(#stipple)" opacity="0.5" />
        <path d={motes} fill={CRYSTAL} opacity={0.8 * (1.0 - ramp(t, b2 + 5.5, 1.0))} />
        <path d="M700 700 L730 470 M860 700 L830 470 M780 720 L780 500" stroke="#6b4a2e" stroke-width="6" />
        <path d="M690 470 H870 L856 490 H704 Z" fill="#8a6a3c" stroke={INK} stroke-width="2" />
        <path d="M756 490 H804 L786 512 H774 Z" fill="#9a9690" stroke={INK} stroke-width="1.5" />
        {framework(780.0, 352.0, 100.0, yaw, 0.38, wet)}
        {drops}
        <path d="M730 600 L732 708 Q780 720 828 708 L830 600 Z" fill="#dfe9ea" opacity="0.35" stroke={INK} stroke-width="2" />
        <path d={format!("M732 {} L732 708 Q780 720 828 708 L828 {} Q780 {} 732 {} Z", n(water_top), n(water_top), n(water_top + 8.0), n(water_top))} fill={WATER} opacity="0.85" />
        <path d="M740 612 V700" stroke="#ffffff" stroke-width="3" opacity="0.6" />
        <path d={format!("M1000 702 Q1006 {} 1000 {}", n(700.0 - 60.0 * sprout), n(stem_top))} stroke={LEAF} stroke-width={3.0 + 3.0 * sprout} fill="none" stroke-linecap="round" opacity={ramp(sprout, 0.0, 0.05)} />
        <path d={leaf(1.0, 1.0, stem_top)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.4" opacity={ramp(sprout, 0.3, 0.2)} />
        <path d={leaf(-1.0, 0.85, stem_top + 26.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.4" opacity={ramp(sprout, 0.5, 0.2)} />
    </g>)
}

/// Shot D: the solar paint spreading over the roofs of London, tile and slate alike.
fn roofs(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let zoom = 1.0 + 0.06 * progress(t, b3 - 1.2, 7.0);
    let cam = camera(zoom, 810.0, 520.0);
    let rows = 5;
    let tiles = ["#6f6a66", "#9a4a32", "#7c8288", "#5d5753", "#8a4c36", "#76706a"];
    let mut rng = Rng::new(2061);
    let mut y = 252.0;
    let mut layers = Vec::new();
    for r in 0..rows {
        let depth = r as f32 / (rows - 1) as f32;
        let s = 0.55 + 0.62 * depth;
        let base_hf = 78.0 * s;
        let (hb, fh, gap) = (24.0 * s, 42.0 * s, 22.0 * s);
        let ridge_base = y + hb;
        let street = ridge_base + base_hf + fh;
        let skew = 16.0 * s;
        let mut backs = String::new();
        let mut walls = String::new();
        let mut windows = String::new();
        let mut chimneys = String::new();
        let mut painted = Vec::new();
        let mut x = -90.0 + rng.f() * 60.0;
        while x < 1700.0 {
            let w = 150.0 * s * rng.range(0.7, 1.4);
            let ridge = ridge_base + rng.range(-12.0, 10.0) * s;
            let gutter = ridge + base_hf * rng.range(0.82, 1.08);
            let (x0, x1) = (x, x + w);
            let _ = write!(backs, "M{} {} L{} {} L{} {} L{} {} Z ", n(x0), n(ridge), n(x1), n(ridge), n(x1 - skew * 0.5), n(ridge - hb), n(x0 - skew * 0.5), n(ridge - hb));
            let _ = write!(walls, "M{} {} H{} V{} H{} Z ", n(x0 + skew), n(gutter), n(x1 + skew), n(street), n(x0 + skew));
            let wins = ((w / (30.0 * s)) as usize).max(1);
            for k in 0..wins {
                let wx = x0 + skew + 10.0 * s + k as f32 * (w - 14.0 * s) / wins as f32;
                let _ = write!(windows, "M{} {} h{} v{} h-{} Z ", n(wx), n(gutter + 9.0 * s), n(10.0 * s), n(16.0 * s), n(10.0 * s));
            }
            if rng.f() > 0.45 {
                let cx = x1 - 14.0 * s;
                let _ = write!(chimneys, "M{} {} v-{} h{} v{} Z M{} {} v-{} h{} v{} Z ", n(cx), n(ridge + 2.0), n(30.0 * s), n(16.0 * s), n(30.0 * s), n(cx + 3.0 * s), n(ridge - 28.0 * s), n(7.0 * s), n(4.0 * s), n(7.0 * s));
            }
            let tile = tiles[(rng.next_u64() % tiles.len() as u64) as usize];
            let mid = (x0 + x1) * 0.5 / 1620.0;
            let d = 0.58 * mid + 0.42 * (1.0 - depth);
            let p = ramp(t, b3 - 0.3 + d * 3.9, 0.8);
            let face = format!(
                "M{} {} L{} {} L{} {} L{} {} Z",
                n(x0),
                n(ridge),
                n(x1),
                n(ridge),
                n(x1 + skew),
                n(gutter),
                n(x0 + skew),
                n(gutter)
            );
            let fill = mix(tile, "#2b2e86", p);
            let wet = if p > 0.02 && p < 0.98 { 1.0 - (2.0 * p - 1.0).abs() } else { 0.0 };
            let glint_u = (t * 0.3 + rng.f()).fract();
            let gx = lerp(x0, x1, glint_u);
            let glint = format!("M{} {} L{} {}", n(gx), n(ridge), n(gx + skew + 20.0 * s), n(gutter));
            painted.push(svgr!(<g>
                <path d={face.clone()} fill={fill} stroke={INK} stroke-width="1.3" />
                <path d={face.clone()} fill="url(#hatch-1)" opacity={0.4 * (1.0 - p)} />
                <path d={face.clone()} fill="url(#ch05-cells)" opacity={0.55 * p} />
                <path d={face} fill="none" stroke="#c9d6ff" stroke-width={4.0 * s} opacity={0.9 * wet} />
                <path d={glint} stroke="#d6e2ff" stroke-width={3.0 * s} opacity={0.5 * p} />
            </g>));
            x = x1 + 3.0;
        }
        let tower = if r == 1 {
            svgr!(<g>
                <rect x="890" y="120" width="70" height={street - 120.0} fill="#8b8580" stroke={INK} stroke-width="2" />
                <rect x="890" y="120" width="70" height={street - 120.0} fill="url(#hatch-1)" opacity="0.35" />
                <path d="M884 122 L925 20 L966 122 Z" fill="#5d5753" stroke={INK} stroke-width="2" />
                <circle cx="925" cy="170" r="16" fill="#efe3c8" stroke={INK} stroke-width="2" />
                <path d="M925 170 V158 M925 170 L934 174" stroke={INK} stroke-width="1.6" />
                <path d="M904 210 v-26 a10 10 0 0 1 20 0 v26 Z M928 210 v-26 a10 10 0 0 1 20 0 v26 Z" fill="#1f1a16" />
            </g>)
        } else {
            Svgr::default()
        };
        layers.push(svgr!(<g>
            <path d={backs} fill="#4f4b47" stroke={INK} stroke-width="1" />
            <path d={walls.clone()} fill={BRICK} stroke={INK} stroke-width="1" />
            <path d={walls} fill="url(#bricks)" opacity="0.25" />
            <path d={windows} fill="#1f1a16" />
            {painted}
            <path d={chimneys} fill="#6d3f2c" stroke={INK} stroke-width="1" />
            {tower}
            <rect x="-20" y={street} width="1660" height={gap} fill="#2a2420" opacity="0.92" />
        </g>));
        y = street + gap;
    }
    let spread = ramp(t, b3, 2.5);
    svgr!(<g>
        <defs>
            <pattern id="ch05-cells" patternUnits="userSpaceOnUse" width="18" height="11" patternTransform="skewX(12)">
                <path d="M0 0.5 H18 M0.5 0 V11" stroke="#9fb4ff" stroke-width="0.9" fill="none" />
            </pattern>
        </defs>
        {sky("sky-day", 0.14)}
        <g transform={cam}>
            {skyline(12, -60.0, 1700.0, 214.0, 70.0, Era::Old, "#9aa2a6", LAMP, 0.0, t)}
            <path d="M1180 214 V180 H1280 V214 Z M1186 182 A44 44 0 0 1 1274 182 Z M1224 138 h12 v-18 h-12 Z M1230 116 v-14 M1224 108 h12" fill="#8f979c" stroke="#7b8388" stroke-width="2" />
            <path d="M-20 214 C400 206 900 228 1640 214 L1640 246 L-20 246 Z" fill={WATER} opacity="0.75" />
            {layers}
        </g>
        <circle cx="1450" cy="120" r="300" fill="url(#glow-white)" opacity={0.3 * spread} />
    </g>)
}

/// Points of a crack in the sea wall, top to bottom.
fn crack_points(seed: u64, x: f32, y: f32, len: f32) -> Vec<(f32, f32)> {
    let mut rng = Rng::new(seed);
    let mut pts = vec![(x, y)];
    let steps = 7;
    for i in 1..=steps {
        let px = x + rng.range(-18.0, 18.0);
        let py = y + len * i as f32 / steps as f32;
        pts.push((px, py));
    }
    pts
}

/// The first `frac` of a polyline.
fn partial(points: &[(f32, f32)], frac: f32) -> Vec<(f32, f32)> {
    let total: f32 = points.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum();
    let mut want = total * clamp01(frac);
    let mut out = vec![points[0]];
    for w in points.windows(2) {
        let seg = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        if want >= seg {
            out.push(w[1]);
            want -= seg;
        } else {
            let u = want / seg.max(1e-4);
            out.push((lerp(w[0].0, w[1].0, u), lerp(w[0].1, w[1].1, u)));
            break;
        }
    }
    out
}

/// Shot E: the sea wall that mends itself, holding back the greedy river.
fn sea_wall(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let firm = a.timing.lines[4].cues.get(1).map_or(b4 + 4.5, |c| c.start);
    let clear = ramp(t, firm, 3.5);
    let zoom = 1.0 + 0.12 * ease_in_out(progress(t, b4 - 0.6, 3.0)) - 0.12 * ease_in_out(progress(t, firm - 0.3, 3.0));
    let cam = camera(zoom, 760.0, 420.0);
    let surface = |x: f32| 320.0 + 14.0 * (x * 0.018 - t * 2.1).sin() + 7.0 * (x * 0.047 + t * 1.4).sin();
    let mut water = format!("M-40 {}", n(surface(-40.0)));
    let mut x = -40.0;
    while x <= 704.0 {
        let _ = write!(water, " L{} {}", n(x), n(surface(x)));
        x += 16.0;
    }
    water.push_str(" L704 820 L-40 820 Z");
    let mut foam = String::new();
    let mut x = -40.0;
    while x < 700.0 {
        let y = surface(x);
        let _ = write!(foam, "M{} {} q8 -6 16 0 ", n(x), n(y));
        x += 46.0;
    }
    let ripples: String = (0..14)
        .map(|i| {
            let yy = 360.0 + i as f32 * 30.0;
            let off = (t * (12.0 + i as f32)).rem_euclid(80.0);
            (0..9).map(|k| format!("M{} {} h{} ", n(-40.0 + k as f32 * 80.0 + off), n(yy), n(30.0 + (k * 7 % 20) as f32))).collect::<String>()
        })
        .collect();
    // waves strike the wall every 3.2 s; harder once it stands firm
    let mut spray = String::new();
    let period = 3.2;
    let since = (t - b4 + 1.0).rem_euclid(period);
    let power = 1.0 + 0.8 * ramp(t, firm, 1.0);
    let mut rng = Rng::new(((t - b4 + 1.0) / period).floor().max(0.0) as u64 + 77);
    for _ in 0..26 {
        let vx = -rng.range(30.0, 220.0) * power;
        let vy = -rng.range(160.0, 420.0) * power;
        let x = 700.0 + vx * since;
        let y = 330.0 + vy * since + 400.0 * since * since;
        let r = rng.range(2.0, 6.0) * (1.0 - since / period);
        if r > 0.3 && y < 360.0 {
            let _ = write!(spray, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
        }
    }
    let cracks = [
        crack_points(3, 730.0, 300.0, 210.0),
        crack_points(4, 770.0, 420.0, 230.0),
        crack_points(5, 742.0, 560.0, 200.0),
    ];
    let mut crack_svg = Vec::new();
    for (i, c) in cracks.iter().enumerate() {
        let heal_start = b4 + 2.3 + i as f32 * 0.5;
        let healed = ease_in_out(progress(t, heal_start, 2.0));
        let open = partial(c, 1.0 - healed);
        let alive = window(t, b4 + 0.9 + i as f32 * 0.2, heal_start + 2.4, 0.5);
        let mut sparks = String::new();
        let mut rng = Rng::new(i as u64 + 40);
        for _ in 0..10 {
            let k = (rng.f() * (c.len() - 1) as f32) as usize;
            let (px, py) = c[k];
            let jitter = (t * 6.0 + rng.f() * 9.0).sin() * 3.0;
            let _ = write!(sparks, "M{} {} m-2 0 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 ", n(px + jitter), n(py + rng.range(-8.0, 8.0)));
        }
        let leak = (1.0 - healed) * (1.0 - ramp(t, heal_start, 1.0)).max(0.0);
        let ly = c[c.len() - 1].1;
        let open_line = if healed < 0.99 && open.len() > 1 {
            svgr!(<path d={polyline(&open)} stroke={INK} stroke-width="2.6" fill="none" />)
        } else {
            Svgr::default()
        };
        crack_svg.push(svgr!(<g>
            <path d={polyline(c)} stroke="#f2f0e4" stroke-width="3.2" fill="none" opacity={0.65 * healed} />
            {open_line}
            <path d={sparks} fill={THALLIUM} opacity={0.8 * alive} />
            <path d={format!("M836 {} q14 30 6 70", n(ly))} stroke={WATER} stroke-width="3" fill="none" opacity={leak * 0.8} />
        </g>));
    }
    let blocks: String = (0..10)
        .map(|i| {
            let yy = 300.0 + i as f32 * 56.0;
            let off = if i % 2 == 0 { 0.0 } else { 26.0 };
            format!("M700 {} H836 M{} {} V{} M{} {} V{} ", n(yy), n(732.0 + off), n(yy - 56.0), n(yy), n(784.0 + off), n(yy - 56.0), n(yy))
        })
        .collect();
    svgr!(<g>
        {sky("sky-smog", 0.3)}
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#sky-day)" opacity={clear * 0.8} />
        <g transform={cam}>
            {cloud(300.0 - t * 3.0, 140.0, 1.6, "#6e6a62", 0.9 * (1.0 - clear))}
            {cloud(1200.0 - t * 2.0, 110.0, 1.3, "#6e6a62", 0.85 * (1.0 - clear))}
            <circle cx="1250" cy="240" r="420" fill="url(#glow-gold)" opacity={0.45 * clear} />
            {skyline(21, 860.0, 1700.0, 600.0, 230.0, Era::Mended, "#7b8088", LAMP, 0.25, t)}
            <rect x="836" y="598" width="900" height="230" fill="#5f6b45" stroke={INK} stroke-width="2" />
            <rect x="836" y="598" width="900" height="230" fill="url(#hatch-1)" opacity="0.35" />
            <path d="M880 600 a30 34 0 1 1 60 0 Z M1060 600 a36 40 0 1 1 72 0 Z M1320 600 a28 32 0 1 1 56 0 Z M1500 600 a34 38 0 1 1 68 0 Z" fill={LEAF} stroke={INK} stroke-width="1.5" />
            {Figure::new(Kind::Bonnet, 1000.0, 640.0, 1.1).time(t).draw()}
            {Figure::new(Kind::Bowler, 1030.0, 640.0, 1.15).time(t).seed(3).draw()}
            {Figure::new(Kind::Boy, 1210.0, 640.0, 1.0).time(t).arm(0.7).seed(5).draw()}
            <path d={water} fill="url(#water-day)" stroke={INK} stroke-width="2" />
            <path d={ripples} stroke="#a9d1e3" stroke-width="1.2" opacity="0.5" />
            <path d={foam} stroke="#f4fbff" stroke-width="3" fill="none" stroke-linecap="round" />
            <path d={spray} fill="#f4fbff" opacity="0.9" />
            <path d="M700 830 V300 C700 268 690 250 660 240 L660 226 H836 V830 Z" fill="#cfc4ae" stroke={INK} stroke-width="2.6" />
            <path d="M700 830 V300 C700 268 690 250 660 240 L660 226 H836 V830 Z" fill="url(#hatch-1)" opacity="0.3" />
            <path d={blocks} stroke={INK} stroke-width="1" opacity="0.45" />
            <path d="M672 226 V196 M712 226 V196 M752 226 V196 M792 226 V196 M832 226 V196 M668 198 H836" stroke={INK} stroke-width="3" fill="none" />
            {crack_svg}
        </g>
    </g>)
}

/// Shot F: the weighing at the bench; the beam settles and the sample is found true.
fn bench(t: f32, a: &Art) -> Svgr<'static> {
    let b5 = a.beat(5);
    // "Each of them passed across our little bench," then "and was weighed," (+2.7 s)
    // and "and was found true." (+3.9 s)
    let settle = t - (b5 + 2.4);
    let angle = if settle < 0.0 { 9.0 } else { 9.0 * (-settle / 1.2).exp() * (settle * 3.4).cos() };
    let (sa, ca) = angle.to_radians().sin_cos();
    let (px, py, half) = (810.0, 300.0, 230.0);
    let left = (px - half * ca, py + half * sa);
    let right = (px + half * ca, py - half * sa);
    let pan = |end: (f32, f32), load: Svgr<'static>| {
        let (x, y) = end;
        svgr!(<g>
            <path d={format!("M{} {} L{} {} M{} {} L{} {} M{} {} L{} {}", n(x), n(y), n(x - 70.0), n(y + 150.0), n(x), n(y), n(x + 70.0), n(y + 150.0), n(x), n(y), n(x), n(y + 150.0))} stroke={INK} stroke-width="1.4" />
            <path d={format!("M{} {} Q{} {} {} {} Z", n(x - 80.0), n(y + 150.0), n(x), n(y + 185.0), n(x + 80.0), n(y + 150.0))} fill={GOLD} stroke={INK} stroke-width="2" />
            <g transform={format!("translate({} {})", n(x), n(y + 150.0))}>{load}</g>
        </g>)
    };
    let sample = svgr!(<g>
        <circle cx="0" cy="-16" r="46" fill="url(#glow-blue)" opacity="0.7" />
        <path d="M-16 0 L-20 -16 L-8 -34 L10 -34 L20 -16 L14 0 Z" fill="#7fc8f0" stroke={INK} stroke-width="1.6" />
        <path d="M-8 -34 L-2 -14 L14 0 M-2 -14 L-20 -16" stroke={INK} stroke-width="0.9" fill="none" />
    </g>);
    let weights = svgr!(<g fill={GOLD} stroke={INK} stroke-width="1.5">
        <rect x="-34" y="-26" width="26" height="26" rx="3" />
        <rect x="-2" y="-20" width="20" height="20" rx="3" />
        <rect x="22" y="-14" width="14" height="14" rx="2" />
    </g>);
    let check = ease_out(progress(t, b5 + 3.9, 0.7));
    let check_glow = ramp(t, b5 + 3.9, 0.6);
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 3);
    let jar_colors = ["#5aa9e6", "#6fcf6a", "#e0a040", "#8a6fd1", "#e07a8a", "#4fc7b8", "#d8d06a", "#7a9be0"];
    let mut jars = Vec::new();
    for shelf in 0..2 {
        for i in 0..8 {
            let x = 160.0 + i as f32 * 150.0 + if shelf == 1 { 70.0 } else { 0.0 };
            if shelf == 1 && (480.0..1130.0).contains(&x) {
                continue;
            }
            if x > 1300.0 {
                continue;
            }
            let y = if shelf == 0 { 196.0 } else { 330.0 };
            let c = jar_colors[(i + shelf * 3) % jar_colors.len()];
            jars.push(svgr!(<g>
                <rect x={x} y={y - 70.0} width="54" height="70" rx="8" fill="#d9e4e8" opacity="0.4" stroke={INK} stroke-width="1.6" />
                <path d={format!("M{} {} l10 -22 l10 12 l8 -18 l12 28 Z", n(x + 8.0), n(y - 4.0))} fill={c} stroke={INK} stroke-width="1" />
                <rect x={x + 6.0} y={y - 82.0} width="42" height="12" fill="#6b4a2e" stroke={INK} stroke-width="1.2" />
                <rect x={x + 10.0} y={y - 46.0} width="34" height="14" fill="#efe3c8" stroke={INK} stroke-width="0.8" />
            </g>));
        }
    }
    // samples passing along the bench, left to right
    let mut passing = Vec::new();
    for i in 0..5 {
        let x = -120.0 + (t - b5 + 1.2) * 150.0 - i as f32 * 260.0;
        if !(-80.0..1700.0).contains(&x) || (700.0..920.0).contains(&x) {
            continue;
        }
        let c = jar_colors[(i * 3 + 1) % jar_colors.len()];
        passing.push(svgr!(<g transform={format!("translate({} 600)", n(x))}>
            <rect x="-22" y="-12" width="44" height="12" fill="#efe3c8" stroke={INK} stroke-width="1.2" />
            <path d="M-12 -12 l6 -16 l7 9 l6 -13 l7 20 Z" fill={c} stroke={INK} stroke-width="1" />
        </g>));
    }
    let arm = 0.2 + 0.25 * window(t, b5 + 1.6, b5 + 3.0, 0.4);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#5d4532" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.35" />
        <rect x="1410" y="110" width="170" height="250" fill="#6d88b8" stroke={INK} stroke-width="3" />
        <path d="M1410 300 L1450 272 L1500 300 L1540 282 L1580 300 V360 H1410 Z" fill="#2b2e86" stroke={INK} stroke-width="1.5" />
        <path d="M1495 110 V360 M1410 236 H1580" stroke={INK} stroke-width="4" />
        <circle cx="810" cy="90" r="620" fill="url(#glow-lamp)" opacity={0.6 * lamp} />
        <path d="M130 196 H1340 M130 330 H470 M1150 330 H1340" stroke="#6b4a2e" stroke-width="10" />
        {jars}
        <path d="M810 -10 V60" stroke={INK} stroke-width="2" />
        <path d="M770 60 H850 L834 92 H786 Z" fill={GOLD_DEEP} stroke={INK} stroke-width="2" />
        <circle cx="810" cy="100" r="12" fill="#fff2c4" />
        <circle cx="440" cy="420" r="230" fill="url(#glow-lamp)" opacity="0.35" />
        <circle cx="1200" cy="420" r="230" fill="url(#glow-lamp)" opacity="0.35" />
        {Figure::new(Kind::OldMan, 430.0, 790.0, 4.3).time(t).arm(0.35).draw()}
        {Figure::new(Kind::Youth, 1210.0, 800.0, 4.1).time(t).arm(arm).flip(true).seed(4).draw()}
        <path d="M780 600 L800 300 H820 L840 600 Z" fill={GOLD_DEEP} stroke={INK} stroke-width="2" />
        <path d="M740 600 H880 L860 572 H760 Z" fill={GOLD} stroke={INK} stroke-width="2" />
        <path d={format!("M{} {} L{} {}", n(left.0), n(left.1), n(right.0), n(right.1))} stroke={GOLD_DEEP} stroke-width="10" stroke-linecap="round" />
        <path d={format!("M{} {} L{} {}", n(left.0), n(left.1), n(right.0), n(right.1))} stroke={INK} stroke-width="1.5" fill="none" />
        <path d={format!("M810 300 L{} {}", n(810.0 + 120.0 * sa), n(300.0 + 120.0 * ca))} stroke={INK} stroke-width="3" />
        <circle cx="810" cy="300" r="9" fill={GOLD} stroke={INK} stroke-width="2" />
        {pan(left, sample)}
        {pan(right, weights)}
        <rect x="-10" y="600" width="1640" height="212" fill="#6b4a2e" stroke={INK} stroke-width="2.4" />
        <rect x="-10" y="600" width="1640" height="212" fill="url(#hatch-2)" opacity="0.45" />
        <path d="M-10 622 H1640" stroke={INK} stroke-width="1.5" opacity="0.6" />
        {passing}
        <circle cx="810" cy="200" r="110" fill="url(#glow-green)" opacity={0.6 * check_glow} />
        <path d={format!("M760 196 L{} {} L{} {}", n(760.0 + 30.0 * clamp01(check * 2.0)), n(196.0 + 32.0 * clamp01(check * 2.0)), n(790.0 + 70.0 * clamp01(check * 2.0 - 1.0)), n(228.0 - 92.0 * clamp01(check * 2.0 - 1.0)))} stroke="#1f7a12" stroke-width="12" stroke-linecap="round" stroke-linejoin="round" fill="none" opacity={check_glow} />
    </g>)
}
