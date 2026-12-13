//! Chapter the Ninth: Ten Thousand Honest Failures.
//! The Oracle sold for scrap; a city of lamplit windows; ten thousand tally marks until
//! a crystal shows through them; a pellet floating in an ordinary room; wires that sing;
//! a train above its rails by a clean river; and a forest on the Heap.
use super::ch08::cue;
use super::cut;
use crate::figures::{Figure, Kind};
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 6] = [
        (0.0, oracle),
        (cue(a, 0, 1) - 0.2, tallies),
        (a.beat(1) - 0.3, levitation),
        (cue(a, 1, 1) - 0.2, wires),
        (a.beat(2) - 0.3, river),
        (a.beat(3) - 0.3, forest),
    ];
    cut(a.t, &shots, 1.1, a)
}

fn oracle(t: f32, _a: &Art) -> Svgr<'static> {
    let push = 1.0 + 0.1 * ease_in_out(progress(t, 5.5, 7.0));
    let mut rng = Rng::new(909);
    let mut motes = String::new();
    for i in 0..60 {
        let x0 = rng.range(560.0, 1060.0);
        let y0 = rng.range(80.0, 700.0);
        let x = x0 + noise(t * 0.3 + i as f32, 3) * 26.0;
        let y = (y0 - t * rng.range(3.0, 9.0)).rem_euclid(640.0) + 80.0;
        let r = rng.range(0.8, 2.2);
        let _ = write!(motes, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
    }
    // the great eye, cracked
    let cracks = "M790 300 L760 262 L742 250 M790 300 L836 270 L852 236 M790 300 L812 352 L806 380 M790 300 L742 322 L716 318 M790 300 L800 254";
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2119" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.55" />
        <rect x="-10" y="640" width="1640" height="170" fill="#33281d" />
        <path d="M-10 668 H1640 M-10 706 H1640 M-10 752 H1640" stroke={INK} stroke-width="1.5" opacity="0.6" />
        <g transform={camera(push, 800.0, 400.0)}>
            <rect x="1080" y="60" width="120" height="90" fill="#cdd6d9" stroke={INK} stroke-width="3" />
            <path d="M1140 60 V150 M1080 105 H1200" stroke={INK} stroke-width="3" />
            <path d="M1080 150 L560 700 L900 700 L1200 150 Z" fill="#f4e7c4" opacity="0.13" />
            <path d="M600 700 L620 470 L680 450 L720 700 Z" fill="#3b2a1b" stroke={INK} stroke-width="2" />
            <path d="M1060 700 C1080 560 1160 520 1240 540 C1300 560 1320 640 1300 700 Z" fill="#cfc4ac" stroke={INK} stroke-width="2" opacity="0.92" />
            <path d="M1060 700 C1080 560 1160 520 1240 540 C1300 560 1320 640 1300 700 Z" fill="url(#hatch-1)" opacity="0.4" />
            <path d="M640 690 L640 210 C640 120 940 120 940 210 L940 690 Z" fill="#6b5127" stroke={INK} stroke-width="3" />
            <path d="M640 690 L640 210 C640 120 940 120 940 210 L940 690 Z" fill="url(#hatch-2)" opacity="0.45" />
            <path d="M660 210 C660 150 920 150 920 210" stroke="#a5843f" stroke-width="3" fill="none" />
            <circle cx="790" cy="300" r="96" fill="#1c2226" stroke="#a5843f" stroke-width="10" />
            <circle cx="790" cy="300" r="96" fill="none" stroke={INK} stroke-width="2" />
            <circle cx="790" cy="300" r="62" fill="#262d31" />
            <circle cx="770" cy="276" r="18" fill="#ffffff" opacity="0.08" />
            <path d={cracks} stroke="#c9d0d4" stroke-width="1.6" fill="none" opacity="0.7" />
            <rect x="690" y="430" width="200" height="40" fill="#4d3a1c" stroke={INK} stroke-width="2" />
            <text x="790" y="457" text-anchor="middle" font-family={SERIF_SC} font-size="20" letter-spacing="3" fill="#a5843f">"The Oracle"</text>
            <circle cx="720" cy="540" r="18" fill="#3b2c15" stroke={INK} stroke-width="2" />
            <circle cx="790" cy="540" r="18" fill="#3b2c15" stroke={INK} stroke-width="2" />
            <circle cx="860" cy="540" r="18" fill="#3b2c15" stroke={INK} stroke-width="2" />
            <path d="M640 160 L560 120 M600 140 L590 200 M560 120 L620 230 M600 175 L640 196" stroke="#d8d2c6" stroke-width="1" opacity="0.5" />
            <path d="M940 200 L1000 120 L1010 220 M970 160 L940 250" stroke="#d8d2c6" stroke-width="1" opacity="0.4" />
            <path d="M904 520 L1004 560" stroke="#8a7a5a" stroke-width="2" />
            <g transform="translate(1004 560) rotate(14)">
                <rect x="0" y="-22" width="120" height="58" fill="#e9dfc6" stroke={INK} stroke-width="2" />
                <circle cx="12" cy="-6" r="4" fill="none" stroke={INK} stroke-width="1.5" />
                <text x="64" y="0" text-anchor="middle" font-family={SERIF_SC} font-size="16" fill={INK}>"Lot 41"</text>
                <text x="64" y="24" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="15" fill={RED_INK}>"no reserve"</text>
            </g>
        </g>
        <path d={motes} fill="#f6ecd0" opacity="0.6" />
    </g>)
}

/// The lattice the tally marks reveal: an isometric cube of 3 x 3 x 3 atoms.
fn lattice_points() -> (Vec<(f32, f32)>, Vec<((f32, f32), (f32, f32))>) {
    let s = 168.0;
    let ex = (0.866 * s, 0.5 * s);
    let ez = (-0.866 * s, 0.5 * s);
    let at = |i: i32, j: i32, k: i32| {
        (810.0 + i as f32 * ex.0 + k as f32 * ez.0, 400.0 + i as f32 * ex.1 + k as f32 * ez.1 - j as f32 * s)
    };
    let mut nodes = Vec::new();
    let mut bonds = Vec::new();
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                nodes.push(at(i, j, k));
                if i < 1 {
                    bonds.push((at(i, j, k), at(i + 1, j, k)));
                }
                if j < 1 {
                    bonds.push((at(i, j, k), at(i, j + 1, k)));
                }
                if k < 1 {
                    bonds.push((at(i, j, k), at(i, j, k + 1)));
                }
            }
        }
    }
    (nodes, bonds)
}

fn segment_distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let u = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    let (qx, qy) = (a.0 + u * dx - p.0, a.1 + u * dy - p.1);
    (qx * qx + qy * qy).sqrt()
}

fn tallies(t: f32, a: &Art) -> Svgr<'static> {
    let c1 = cue(a, 0, 1);
    let c2 = cue(a, 0, 2);
    let windows_on = progress(t, c1 - 0.4, 2.6);
    let city = 1.0 - ramp(t, c1 + 2.4, 2.4);
    let marks_p = progress(t, c1 + 1.2, c2 - c1 + 0.2);
    let pattern = ramp(t, c2 - 0.2, 1.8);
    // a city of lamplit windows, lighting one by one
    let mut lit = String::new();
    let mut dark = String::new();
    let mut heads = String::new();
    let mut masses = String::new();
    let mut rng = Rng::new(61);
    let mut x = 10.0;
    let mut b = 0;
    while x < 1630.0 {
        let cols = 2 + (b % 3 == 1) as usize;
        let w = cols as f32 * 30.0 + 14.0;
        let top = 120.0 + (noise(b as f32 * 0.9, 2) * 0.5 + 0.5) * 260.0;
        let _ = write!(masses, "M{} 800 V{} H{} V800 Z ", n(x), n(top), n(x + w));
        if b % 4 == 0 {
            let _ = write!(masses, "M{} {} v-24 h3 v24 Z ", n(x + w / 2.0), n(top));
        }
        for c in 0..cols {
            let wx = x + 10.0 + c as f32 * 30.0;
            let mut y = top + 16.0;
            while y < 770.0 {
                let on = rng.f() < windows_on * 0.95;
                let target = if on { &mut lit } else { &mut dark };
                let _ = write!(target, "M{} {} h16 v22 h-16 Z ", n(wx), n(y));
                if on && rng.f() > 0.7 {
                    let _ = write!(heads, "M{} {} m-3.2 0 a3.2 3.2 0 1 0 6.4 0 a3.2 3.2 0 1 0 -6.4 0 M{} {} h11 v5 h-11 Z ", n(wx + 8.0), n(y + 12.0), n(wx + 2.5), n(y + 16.5));
                }
                y += 34.0;
            }
        }
        x += w + 8.0;
        b += 1;
    }
    // ten thousand tally marks in groups of five, the lattice showing through
    let (nodes, bonds) = lattice_points();
    let mut faint = String::new();
    let mut strong = String::new();
    let cols = 62;
    let rows = 33;
    let total = cols * rows;
    let shown = (total as f32 * marks_p.powf(1.3)) as usize;
    let mut order = Rng::new(10_000);
    let mut ranks: Vec<(u64, usize)> = (0..total).map(|i| (order.next_u64(), i)).collect();
    ranks.sort_unstable();
    let mut visible = vec![false; total];
    for (_, i) in ranks.iter().take(shown) {
        visible[*i] = true;
    }
    let mut jitter = Rng::new(5);
    for i in 0..total {
        let (jx, jy, ja) = (jitter.range(-2.0, 2.0), jitter.range(-2.0, 2.0), jitter.range(-0.08, 0.08));
        if !visible[i] {
            continue;
        }
        let gx = 8.0 + (i % cols) as f32 * 26.0 + jx;
        let gy = 10.0 + (i / cols) as f32 * 24.0 + jy;
        let center = (gx + 8.0, gy + 8.0);
        let node = nodes.iter().map(|p| ((p.0 - center.0).powi(2) + (p.1 - center.1).powi(2)).sqrt()).fold(f32::MAX, f32::min);
        let bond = bonds.iter().map(|(p, q)| segment_distance(center, *p, *q)).fold(f32::MAX, f32::min);
        let dense = node < 34.0 || bond < 11.0;
        let target = if dense { &mut strong } else { &mut faint };
        let (s, c) = ja.sin_cos();
        let mut stroke = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let _ = write!(target, "M{} {} L{} {} ", n(gx + x0 * c - y0 * s), n(gy + x0 * s + y0 * c), n(gx + x1 * c - y1 * s), n(gy + x1 * s + y1 * c));
        };
        for k in 0..4 {
            let x = k as f32 * 4.0;
            stroke(x, 0.0, x + 0.6, 15.0);
        }
        stroke(-2.0, 12.0, 15.0, 2.0);
    }
    let mut glow = Vec::new();
    if pattern > 0.01 {
        let mut d = String::new();
        for (p, q) in &bonds {
            let _ = write!(d, "M{} {} L{} {} ", n(p.0), n(p.1), n(q.0), n(q.1));
        }
        glow.push(svgr!(<path d={d} stroke={CRYSTAL_DEEP} stroke-width="3" fill="none" opacity={0.55 * pattern} />));
        for (k, p) in nodes.iter().enumerate() {
            let pulse = 0.8 + 0.2 * (t * 2.0 + k as f32).sin();
            glow.push(svgr!(<circle cx={p.0} cy={p.1} r={54.0 * pattern * pulse} fill="url(#glow-blue)" opacity={0.85 * pattern} />));
        }
    }
    let city_svg = if city > 0.01 {
        svgr!(<g opacity={city}>
            <rect x="-10" y="-10" width="1640" height="812" fill="#121821" />
            {stars(19, 50, t, (0.0, 0.0, 1620.0, 200.0), "#dfe6ee")}
            <path d={masses} fill="#1b2430" stroke={INK} stroke-width="1.5" />
            <path d={dark} fill="#273244" />
            <path d={lit} fill={LAMP} />
            <path d={heads} fill="#3a2a18" />
        </g>)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#efe5cc" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#stipple)" opacity="0.06" />
        {city_svg}
        <path d={faint} stroke={mix(INK_SOFT, "#8f8473", pattern)} stroke-width="1.1" fill="none" opacity={0.75 - 0.35 * pattern} />
        <path d={strong} stroke={mix(INK, "#14304a", pattern)} stroke-width={1.3 + 0.9 * pattern} fill="none" />
        {glow}
    </g>)
}

fn levitation(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let push = 1.0 + 0.08 * ease_in_out(progress(t, b1 - 0.5, 6.5));
    let rise = ease_out(progress(t, b1 - 0.6, 1.6));
    let float_y = lerp(500.0, 360.0, rise) + (t * 1.4).sin() * 3.0;
    let card = ramp(t, b1 + 2.5, 0.8);
    let mut field = String::new();
    for k in 0..6 {
        let kf = k as f32;
        for side in [-1.0_f32, 1.0] {
            let x0 = 810.0 + side * (34.0 + kf * 16.0);
            let x1 = 810.0 + side * (150.0 + kf * 34.0);
            let top = float_y - 30.0 - kf * 18.0;
            let _ = write!(
                field,
                "M{} 530 C{} {} {} {} {} {} C{} {} {} {} {} 548 ",
                n(x0),
                n(x0 + side * 10.0),
                n(float_y + 60.0),
                n(810.0 + side * (64.0 + kf * 22.0)),
                n(float_y + 24.0),
                n(810.0 + side * (78.0 + kf * 26.0)),
                n(top + 30.0),
                n(810.0 + side * (110.0 + kf * 34.0)),
                n(top - 40.0),
                n(x1 + side * 40.0),
                n(top + 40.0),
                n(x1)
            );
        }
    }
    let steam: Vec<Svgr> = (0..3)
        .map(|i| {
            let fi = i as f32;
            let pts: Vec<(f32, f32)> = (0..10)
                .map(|k| {
                    let kf = k as f32;
                    (1222.0 + fi * 12.0 + (kf * 0.7 + t * 2.0 + fi).sin() * 6.0, 486.0 - kf * 9.0)
                })
                .collect();
            svgr!(<path d={curve(&pts)} stroke="#ffffff" stroke-width="3" fill="none" opacity="0.45" />)
        })
        .collect();
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#d8cbac" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#stipple)" opacity="0.16" />
        <g transform={camera(push, 810.0, 420.0)}>
            <clipPath id="ch09-day"><rect x="90" y="80" width="300" height="380" /></clipPath>
            <g clip-path="url(#ch09-day)">
                {sky("sky-day", 0.0)}
                {cloud(240.0 + t * 4.0, 170.0, 0.8, "#ffffff", 0.9)}
                {skyline(23, 60.0, 420.0, 470.0, 150.0, Era::Mended, "#8fa3a8", "#f6e7b0", 0.1, t)}
            </g>
            <path d="M240 80 V460 M90 270 H390" stroke="#6b5127" stroke-width="8" />
            <rect x="84" y="74" width="312" height="392" fill="none" stroke="#6b5127" stroke-width="12" />
            <path d="M70 60 C120 200 90 360 120 480 L60 480 L60 60 Z" fill="#9b4a3a" stroke={INK} stroke-width="2" />
            <path d="M410 60 C360 200 390 360 360 480 L420 480 L420 60 Z" fill="#9b4a3a" stroke={INK} stroke-width="2" />
            <rect x="1250" y="120" width="170" height="210" fill="#f1eadb" stroke={INK} stroke-width="2" />
            <text x="1335" y="168" text-anchor="middle" font-family={SERIF_SC} font-size="24" letter-spacing="3" fill={INK}>"June"</text>
            <text x="1335" y="248" text-anchor="middle" font-family={CANON} font-size="66" fill={RED_INK}>"2061"</text>
            <path d="M1270 270 H1400 M1270 292 H1400" stroke="#93a5ad" stroke-width="1" />
            <rect x="1080" y="150" width="34" height="230" rx="17" fill="#f1eadb" stroke={INK} stroke-width="2" />
            <circle cx="1097" cy="356" r="16" fill={RED_INK} stroke={INK} stroke-width="1.5" />
            <rect x="1092" y="250" width="10" height="100" fill={RED_INK} />
            <path d="M1114 180 h8 M1114 210 h8 M1114 240 h8 M1114 270 h8 M1114 300 h8" stroke={INK} stroke-width="1.5" />
            <text x="1128" y="256" font-family={SERIF} font-style="italic" font-size="26" fill={INK}>"21°"</text>
            <rect x="-10" y="560" width="1640" height="260" fill="#6e4a2b" stroke={INK} stroke-width="2" />
            <rect x="-10" y="560" width="1640" height="260" fill="url(#hatch-2)" opacity="0.4" />
            <rect x="-10" y="560" width="1640" height="18" fill="#8a603a" stroke={INK} stroke-width="1.5" />
            <path d="M700 560 L720 520 L900 520 L920 560 Z" fill="#4a3a26" stroke={INK} stroke-width="2" />
            <ellipse cx="810" cy="530" rx="150" ry="36" fill="#6f7882" stroke={INK} stroke-width="2.5" />
            <ellipse cx="810" cy="524" rx="150" ry="36" fill="#9aa3ad" stroke={INK} stroke-width="2.5" />
            <ellipse cx="810" cy="524" rx="74" ry="17" fill="#4a5058" stroke={INK} stroke-width="2" />
            <path d="M676 510 C720 500 900 500 944 510" stroke="#ffffff" stroke-width="3" opacity="0.35" fill="none" />
            <path d={field} stroke={CRYSTAL_DEEP} stroke-width="1.8" fill="none" stroke-dasharray="7 9" stroke-dashoffset={-t * 28.0} opacity="0.75" />
            <circle cx="810" cy={float_y} r="170" fill="url(#glow-blue)" opacity="0.6" />
            <ellipse cx="810" cy={float_y + 9.0} rx="58" ry="15" fill="#20262c" stroke={INK} stroke-width="2" />
            <ellipse cx="810" cy={float_y} rx="58" ry="15" fill="#3c4550" stroke={CRYSTAL} stroke-width="2.5" />
            <ellipse cx="796" cy={float_y - 4.0} rx="20" ry="4" fill="#ffffff" opacity="0.35" />
            <ellipse cx="810" cy="560" rx={60.0 - 20.0 * rise} ry="6" fill="#000000" opacity="0.22" />
            <path d="M1180 560 L1186 500 L1266 500 L1272 560 Z" fill="#f4efe4" stroke={INK} stroke-width="2" />
            <path d="M1272 512 C1300 512 1300 544 1270 546" stroke={INK} stroke-width="4" fill="none" />
            <ellipse cx="1226" cy="562" rx="70" ry="8" fill="#e8e0cc" stroke={INK} stroke-width="1.5" />
            {steam}
            <g opacity={card} transform="translate(470 480) rotate(-6)">
                <rect x="0" y="0" width="190" height="82" fill="#f3ecda" stroke={INK} stroke-width="2" />
                <text x="95" y="32" text-anchor="middle" font-family={SCRIPT} font-size="24" fill={INK}>"Assay No. 61,014"</text>
                <text x="95" y="66" text-anchor="middle" font-family={SCRIPT} font-size="34" fill="#2f7a2a">"true"</text>
            </g>
        </g>
    </g>)
}

/// One pylon of the grid, its foot at (x, y), `s` its perspective scale.
fn pylon(x: f32, y: f32, s: f32) -> Svgr<'static> {
    let h = 420.0 * s;
    let w = 70.0 * s;
    let top = y - h;
    let mut d = format!(
        "M{} {} L{} {} L{} {} M{} {} L{} {} L{} {} ",
        n(x - w / 2.0), n(y), n(x - w * 0.12), n(top), n(x - w * 0.12), n(top),
        n(x + w / 2.0), n(y), n(x + w * 0.12), n(top), n(x + w * 0.12), n(top)
    );
    for k in 0..8 {
        let f0 = k as f32 / 8.0;
        let f1 = (k + 1) as f32 / 8.0;
        let half = |f: f32| lerp(w / 2.0, w * 0.12, f);
        let y0 = y - h * f0;
        let y1 = y - h * f1;
        let _ = write!(d, "M{} {} L{} {} M{} {} L{} {} ", n(x - half(f0)), n(y0), n(x + half(f1)), n(y1), n(x + half(f0)), n(y0), n(x - half(f1)), n(y1));
    }
    let arm = 120.0 * s;
    let _ = write!(d, "M{} {} H{} M{} {} H{} ", n(x - arm), n(top + 26.0 * s), n(x + arm), n(x - arm * 0.8), n(top + 74.0 * s), n(x + arm * 0.8));
    svgr!(<path d={d} stroke={INK} stroke-width={(1.2 + 2.2 * s).min(3.2)} fill="none" stroke-linecap="round" />)
}

fn wires(t: f32, _a: &Art) -> Svgr<'static> {
    // pylons recede toward a vanishing point on the horizon, left
    let (vp, horizon) = (40.0, 392.0);
    let feet: Vec<(f32, f32, f32)> = (0..7)
        .map(|k| {
            let s = 1.0 / (1.0 + k as f32 * 0.72);
            (vp + (1260.0 - vp) * s, horizon + (800.0 - horizon) * s, s)
        })
        .collect();
    let wire_at = |k: usize, j: usize| -> (f32, f32) {
        let (x, y, s) = feet[k];
        (x + 120.0 * s, y - 520.0 * s + (30.0 + j as f32 * 26.0) * s)
    };
    let mut lines = String::new();
    let mut spans: Vec<(usize, [(f32, f32); 3])> = Vec::new();
    for j in 0..5 {
        // out of the plate to the right, then pylon to pylon into the distance
        let a0 = wire_at(0, j);
        let _ = write!(lines, "M1700 {} Q{} {} {} {} ", n(a0.1 + 30.0), n(1450.0), n(a0.1 + 70.0), n(a0.0), n(a0.1));
        for k in 0..feet.len() - 1 {
            let (a, b) = (wire_at(k, j), wire_at(k + 1, j));
            let sag = 46.0 * feet[k].2;
            let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0 + sag);
            let _ = write!(lines, "Q{} {} {} {} ", n(mid.0), n(mid.1), n(b.0), n(b.1));
            spans.push((k, [a, mid, b]));
        }
    }
    let at = |span: &[(f32, f32); 3], u: f32| {
        (
            (1.0 - u).powi(2) * span[0].0 + 2.0 * u * (1.0 - u) * span[1].0 + u * u * span[2].0,
            (1.0 - u).powi(2) * span[0].1 + 2.0 * u * (1.0 - u) * span[1].1 + u * u * span[2].1,
        )
    };
    // notes of light gliding along the stave into the distance
    let mut notes = Vec::new();
    for (i, (k, span)) in spans.iter().enumerate() {
        if (i * 7 + k) % 3 != 0 {
            continue;
        }
        let u = (t * 0.32 + i as f32 * 0.29).rem_euclid(1.0);
        let p = at(span, u);
        let s = lerp(feet[*k].2, feet[*k + 1].2, u);
        let glow = (std::f32::consts::PI * u).sin();
        notes.push(svgr!(<g opacity={glow}>
            <circle cx={p.0} cy={p.1} r={46.0 * s} fill="url(#glow-blue)" />
            <ellipse cx={p.0} cy={p.1} rx={11.0 * s + 1.5} ry={7.5 * s + 1.0} fill="#f4fbff" stroke={CRYSTAL_DEEP} stroke-width="1.2" transform={format!("rotate(-20 {} {})", n(p.0), n(p.1))} />
        </g>));
    }
    // birds sitting on the nearest span, like notes on a stave
    let perch: [(usize, f32); 6] = [(0, 0.18), (2, 0.27), (1, 0.42), (3, 0.5), (0, 0.63), (2, 0.74)];
    let mut birds = String::new();
    for (i, (j, u)) in perch.iter().enumerate() {
        let span = &spans[*j * (feet.len() - 1)].1;
        let p = at(span, *u);
        let hop = ((t * 1.7 + i as f32 * 2.1).sin() * 0.5 + 0.5).powf(30.0) * 6.0;
        let _ = write!(birds, "M{} {} c-4 -10 6 -16 12 -10 l6 -3 l-3 6 c2 8 -4 12 -12 10 Z M{} {} l-7 4 l2 -6 Z ", n(p.0 - 6.0), n(p.1 - 3.0 - hop), n(p.0 - 6.0), n(p.1 - 6.0 - hop));
    }
    let pylons: Vec<Svgr> = feet.iter().rev().map(|(x, y, s)| pylon(*x, *y, *s)).collect();
    svgr!(<g>
        {sky("sky-day", 0.0)}
        {cloud(400.0 + t * 6.0, 120.0, 1.1, "#ffffff", 0.95)}
        {cloud(1100.0 + t * 4.0, 80.0, 0.8, "#ffffff", 0.9)}
        <path d="M-10 404 C300 370 600 396 900 380 C1200 366 1450 386 1640 374 L1640 812 L-10 812 Z" fill="#7fa86a" />
        <path d="M-10 480 C260 440 520 480 820 460 C1100 440 1380 480 1640 450 L1640 812 L-10 812 Z" fill={LEAF_LIGHT} stroke={INK} stroke-width="1.5" />
        <path d="M-10 480 C260 440 520 480 820 460 C1100 440 1380 480 1640 450 L1640 812 L-10 812 Z" fill="url(#hatch-1)" opacity="0.18" />
        <path d="M-10 640 C300 590 700 650 1000 620 C1250 596 1450 630 1640 610 L1640 812 L-10 812 Z" fill={LEAF} stroke={INK} stroke-width="1.5" />
        <path d="M-10 640 C300 590 700 650 1000 620 C1250 596 1450 630 1640 610 L1640 812 L-10 812 Z" fill="url(#hatch-1)" opacity="0.22" />
        <path d="M-10 530 C300 510 600 540 900 522 M200 690 C500 670 800 700 1200 680" stroke="#2f5a22" stroke-width="5" fill="none" stroke-dasharray="3 6" opacity="0.6" />
        <path d="M480 386 L486 344 L492 386 Z M480 386 h12 v20 h-12 Z" fill="#6a7a70" stroke={INK} stroke-width="1" />
        {pylons}
        <path d={lines} stroke={INK} stroke-width="1.5" fill="none" />
        <path d={birds} fill={INK} />
        {notes}
    </g>)
}

/// The maglev, its nose at (x, y) on the guideway top; floats `lift` above it.
fn train(x: f32, y: f32, lift: f32) -> Svgr<'static> {
    let mut cars = Vec::new();
    for c in 0..3 {
        let x1 = x - c as f32 * 360.0;
        let x0 = x1 - 350.0;
        let nose = if c == 0 {
            format!("M{} {} L{} {} C{} {} {} {} {} {} L{} {} Z", n(x0), n(y - lift), n(x0), n(y - lift - 74.0), n(x1 - 60.0), n(y - lift - 76.0), n(x1 + 10.0), n(y - lift - 40.0), n(x1 + 30.0), n(y - lift - 6.0), n(x1 + 30.0), n(y - lift))
        } else {
            format!("M{} {} L{} {} L{} {} L{} {} Z", n(x0), n(y - lift), n(x0), n(y - lift - 74.0), n(x1), n(y - lift - 74.0), n(x1), n(y - lift))
        };
        let win_y = y - lift - 58.0;
        cars.push(svgr!(<g>
            <path d={nose.clone()} fill="#efe9dc" stroke={INK} stroke-width="2" />
            <rect x={x0 + 18.0} y={win_y} width={if c == 0 { 280.0 } else { 314.0 }} height="22" rx="8" fill="#2c3e50" />
            <rect x={x0 + 18.0} y={win_y + 2.0} width={if c == 0 { 280.0 } else { 314.0 }} height="5" rx="2" fill="#ffffff" opacity="0.25" />
            <rect x={x0} y={y - lift - 22.0} width={if c == 0 { 374.0 } else { 350.0 }} height="8" fill={CRYSTAL_DEEP} />
        </g>));
    }
    let glow_x0 = x - 3.0 * 360.0 + 10.0;
    svgr!(<g>
        <rect x={glow_x0} y={y - lift - 12.0} width={x - glow_x0 + 20.0} height={lift + 24.0} fill="#46c8ff" opacity="0.25" />
        <rect x={glow_x0} y={y - lift - 2.0} width={x - glow_x0 + 20.0} height={lift + 2.0} fill="#46c8ff" opacity="0.85" />
        <rect x={glow_x0} y={y - lift / 2.0 - 1.5} width={x - glow_x0 + 20.0} height="3" fill="#ffffff" opacity="0.9" />
        {cars}
    </g>)
}

fn river(t: f32, a: &Art) -> Svgr<'static> {
    let b2 = a.beat(2);
    let nose = 360.0 + (t - (b2 - 1.2)) * 330.0;
    let deck = 430.0;
    let fish_p = progress(t, b2 + 1.9, 0.9);
    let fish = if fish_p > 0.0 && fish_p < 1.0 {
        let fx = lerp(1060.0, 1180.0, fish_p);
        let fy = 640.0 - 120.0 * 4.0 * fish_p * (1.0 - fish_p);
        let ang = lerp(-50.0, 50.0, fish_p);
        svgr!(<g transform={format!("translate({} {}) rotate({})", n(fx), n(fy), n(ang))}>
            <path d="M-22 0 C-10 -10 12 -10 22 0 C12 10 -10 10 -22 0 Z M-22 0 L-34 -9 L-34 9 Z" fill="#c9d3d8" stroke={INK} stroke-width="1.5" />
            <circle cx="14" cy="-2" r="1.8" fill={INK} />
        </g>)
    } else {
        Svgr::default()
    };
    let splash = ramp(t, b2 + 2.75, 0.1) * (1.0 - ramp(t, b2 + 2.9, 0.8));
    let boat_x = 420.0 + t * 8.0;
    let bob = (t * 1.6).sin() * 3.0;
    let gulls: String = (0..4)
        .map(|i| {
            let fi = i as f32;
            let x = 300.0 + fi * 230.0 + (t * 20.0 + fi * 50.0).rem_euclid(300.0);
            let y = 120.0 + (t * 1.2 + fi).sin() * 18.0 + fi * 22.0;
            let f = (t * 6.0 + fi).sin() * 5.0;
            format!("M{} {} q9 {} 18 0 q9 {} 18 0 ", n(x), n(y), n(-8.0 - f), n(-8.0 - f))
        })
        .collect();
    svgr!(<g>
        {sky("sky-day", 0.0)}
        {cloud(300.0 + t * 5.0, 110.0, 1.0, "#ffffff", 0.95)}
        {cloud(1100.0 + t * 3.0, 160.0, 1.3, "#ffffff", 0.9)}
        {skyline(73, -40.0, 1680.0, 380.0, 190.0, Era::Mended, "#9eb1ae", "#f6e7b0", 0.05, t)}
        <path d="M-10 372 C200 360 500 380 800 366 C1100 354 1400 372 1640 364 L1640 400 L-10 400 Z" fill="#5f8f52" stroke={INK} stroke-width="1.5" />
        <path d="M120 380 C130 340 170 336 186 370 M400 376 C412 330 452 328 466 368 M1300 372 C1314 326 1356 330 1366 366" fill="#3f6f3a" stroke={INK} stroke-width="1.5" />
        <rect x="-10" y={deck} width="1640" height="26" fill="#a89e88" stroke={INK} stroke-width="2" />
        <path d={(0..10).map(|i| format!("M{} {} h22 v124 h-22 Z ", 50 + i * 170, deck as i32 + 26)).collect::<String>()} fill="#b5ab95" stroke={INK} stroke-width="1.5" />
        {train(nose, deck, 20.0 + (t * 3.0).sin() * 1.5)}
        <path d="M-10 560 C400 550 900 566 1640 552 L1640 812 L-10 812 Z" fill={LEAF} />
        {water(570.0, t, "water-day", "#e6f3f8", &[(300.0, "#ffffff"), (1250.0, "#ffffff")])}
        <g transform={format!("translate({} {})", n(boat_x), n(660.0 + bob))}>
            <path d="M-60 0 L60 0 L44 22 L-44 22 Z" fill="#8a5a3a" stroke={INK} stroke-width="2" />
            <path d="M0 0 V-130" stroke={INK} stroke-width="3" />
            <path d="M4 -126 L4 -6 L84 -6 Z" fill="#f4efe4" stroke={INK} stroke-width="2" />
            <path d="M-4 -110 L-4 -10 L-56 -10 Z" fill="#d9a38a" stroke={INK} stroke-width="2" />
        </g>
        {fish}
        <path d="M1170 640 l-14 -20 M1180 636 l0 -24 M1190 640 l14 -20" stroke="#ffffff" stroke-width="3" opacity={splash} />
        <path d={gulls} stroke={INK} stroke-width="2" fill="none" />
    </g>)
}

/// The ridge of `scenery::heap` with these parameters, as a function of x.
fn ridge_points(peak: (f32, f32), width: f32, base: f32) -> Vec<(f32, f32)> {
    let (px, py) = peak;
    let left = px - width * 0.55;
    let right = px + width * 0.45;
    vec![
        (left - 60.0, base + 4.0),
        (left + width * 0.12, base - (base - py) * 0.28),
        (px - width * 0.18, py + (base - py) * 0.22),
        (px - 18.0, py + 6.0),
        (px + 10.0, py),
        (px + width * 0.16, py + (base - py) * 0.3),
        (right - width * 0.08, base - (base - py) * 0.2),
        (right + 60.0, base + 4.0),
    ]
}

fn ridge_y(points: &[(f32, f32)], x: f32) -> f32 {
    for w in points.windows(2) {
        if x >= w[0].0 && x <= w[1].0 {
            let u = (x - w[0].0) / (w[1].0 - w[0].0);
            return lerp(w[0].1, w[1].1, smooth(u));
        }
    }
    points.last().map_or(0.0, |p| p.1)
}

/// A broadleaf tree, its foot at (x, y), grown by `g` (0..1).
pub(crate) fn tree(x: f32, y: f32, size: f32, g: f32, t: f32, seed: u64) -> Svgr<'static> {
    if g <= 0.01 {
        return Svgr::default();
    }
    let mut rng = Rng::new(seed);
    let h = size * 1.6 * ease_out(g);
    let canopy = ease_out(progress(g, 0.25, 0.75)) * (1.0 + 0.12 * (1.0 - progress(g, 0.7, 0.3)));
    let sway = noise(t * 0.6, seed as u32) * 2.0;
    let mut blobs = Vec::new();
    for k in 0..5 {
        let ox = rng.range(-0.55, 0.55) * size;
        let oy = rng.range(-0.35, 0.2) * size;
        let r = rng.range(0.35, 0.55) * size * canopy;
        let fill = if k % 2 == 0 { LEAF } else { LEAF_LIGHT };
        if r > 0.5 {
            blobs.push(svgr!(<circle cx={x + ox + sway} cy={y - h + oy} r={r} fill={fill} stroke={INK} stroke-width="1.3" />));
        }
    }
    svgr!(<g>
        <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(x - size * 0.07), n(y), n(x - size * 0.03 + sway), n(y - h), n(x + size * 0.03 + sway), n(y - h), n(x + size * 0.07), n(y))} fill="#5a3f28" stroke={INK} stroke-width="1.2" />
        {blobs}
    </g>)
}

fn forest(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let peak = (820.0, 250.0);
    let (width, base) = (1150.0, 640.0);
    let green = ease_in_out(progress(t, b3 - 0.6, 3.4));
    let ridge = ridge_points(peak, width, base);
    let mut rng = Rng::new(2061);
    let mut specs: Vec<(f32, f32, f32, f32)> = (0..30)
        .map(|i| {
            let x = rng.range(peak.0 - width * 0.5, peak.0 + width * 0.42);
            let y = ridge_y(&ridge, x) + rng.range(14.0, 160.0);
            let size = rng.range(46.0, 78.0);
            let start = b3 + 0.1 + i as f32 * 0.16 + rng.f() * 0.3;
            (x, y.min(base + 10.0), size, start)
        })
        .collect();
    specs.sort_by(|p, q| p.1.partial_cmp(&q.1).unwrap_or(std::cmp::Ordering::Equal));
    let trees: Vec<Svgr> = specs
        .iter()
        .enumerate()
        .map(|(i, (x, y, size, start))| tree(*x, *y, *size, progress(t, *start, 2.2), t, 40 + i as u64))
        .collect();
    let birds: String = (0..8)
        .map(|i| {
            let fi = i as f32;
            let ang = t * 0.5 + fi * 0.8;
            let x = 820.0 + ang.cos() * (300.0 + fi * 12.0);
            let y = 150.0 + ang.sin() * 60.0 + fi * 6.0;
            let f = (t * 7.0 + fi).sin() * 4.0;
            format!("M{} {} q6 {} 12 0 q6 {} 12 0 ", n(x), n(y), n(-6.0 - f), n(-6.0 - f))
        })
        .collect();
    let kids_x = 1180.0;
    let kids_y = ridge_y(&ridge, kids_x) + 70.0;
    let kite = (1400.0 + noise(t * 0.7, 5) * 30.0, 170.0 + noise(t * 0.9, 6) * 20.0);
    let hand = (kids_x + 13.0 * 1.6, kids_y - 50.0 * 1.6);
    let tail = curve(&[
        (kite.0, kite.1 + 40.0),
        (kite.0 - 10.0 + (t * 3.0).sin() * 8.0, kite.1 + 80.0),
        (kite.0 + (t * 3.0 + 1.0).sin() * 10.0, kite.1 + 120.0),
        (kite.0 - 8.0 + (t * 3.0 + 2.0).sin() * 10.0, kite.1 + 160.0),
    ]);
    let kite_on = ramp(t, b3 + 1.0, 1.0);
    svgr!(<g>
        {sky("sky-gold", 0.0)}
        <circle cx="1380" cy="330" r="70" fill="#fff1c9" opacity="0.9" />
        <circle cx="1380" cy="330" r="260" fill="url(#glow-gold)" opacity="0.6" />
        {cloud(400.0 + t * 4.0, 140.0, 1.1, "#f7e4c2", 0.85)}
        {skyline(31, -40.0, 1680.0, 560.0, 120.0, Era::Mended, "#8d8f7e", "#f6e7b0", 0.05, t)}
        {heap(peak, width, base, t, 0.15 * (1.0 - green), green)}
        {trees}
        <g opacity={kite_on}>
            <path d={format!("M{} {} Q{} {} {} {}", n(hand.0), n(hand.1), n((hand.0 + kite.0) / 2.0), n((hand.1 + kite.1) / 2.0 + 40.0), n(kite.0), n(kite.1 + 40.0))} stroke={INK} stroke-width="1.2" fill="none" />
            <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(kite.0), n(kite.1 - 40.0), n(kite.0 + 28.0), n(kite.1), n(kite.0), n(kite.1 + 40.0), n(kite.0 - 28.0), n(kite.1))} fill="#c94a32" stroke={INK} stroke-width="2" />
            <path d={format!("M{} {} V{} M{} {} H{}", n(kite.0), n(kite.1 - 40.0), n(kite.1 + 40.0), n(kite.0 - 28.0), n(kite.1), n(kite.0 + 28.0))} stroke="#f2d36b" stroke-width="2" />
            <path d={tail} stroke="#f2d36b" stroke-width="2.5" fill="none" />
            {Figure::new(Kind::Girl, kids_x, kids_y, 1.6).time(t).arm(0.75).draw()}
            {Figure::new(Kind::Boy, kids_x - 50.0, kids_y + 6.0, 1.6).time(t).walk(t * 6.0).draw()}
        </g>
        <path d="M-10 650 C300 640 700 660 1100 646 C1300 640 1500 652 1640 648 L1640 812 L-10 812 Z" fill="#5f7f4a" stroke={INK} stroke-width="1.5" />
        {water(700.0, t, "water-day", "#e6f3f8", &[(1380.0, "#fff1c9")])}
        {reeds(12, -40.0, 1680.0, 704.0, t, 120, 60.0, "#3f5a2a")}
        <path d={birds} stroke={INK} stroke-width="2" fill="none" />
    </g>)
}
