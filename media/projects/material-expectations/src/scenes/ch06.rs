//! Chapter the Sixth: Mr. Glister.
//! The gilder at work; Mr. Glister's theatre, his Oracle and his floating pellet; the
//! city buying shares; and his shadow over the Assayer's seal. Everything is gold, purple
//! and crimson: glitter, not light.
use super::cut;
use crate::figures::{Figure, Kind};
use crate::narration::CH06;
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

/// Mr. Glister's coat, "the colour of ambition".
const AMBITION: &str = "#b38a24";
const PLUM: &str = "#3b1f4a";
const CRIMSON: &str = "#8e1f2f";
const VELVET: &str = "#5a2368";

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 4] = [
        (0.0, gilding),
        (a.beat(1) - 0.2, stage),
        (a.beat(3) - 0.2, shares),
        (a.beat(4) - 0.2, shadow),
    ];
    cut(a.t, &shots, 1.0, a)
}

/// The plate border turns to gold as the chapter's first line is read, and stays gold.
pub fn gilt(t: f32) -> f32 {
    ramp(t, CH06.lines[0].start - 0.3, 2.6)
}

/// Mr. Glister in his ambitious coat, outlined in ink.
fn glister(x: f32, y: f32, scale: f32, t: f32, arm: f32, walk: Option<f32>, flip: bool) -> Svgr<'static> {
    let mut f = Figure::new(Kind::Gent, x, y, scale).fill(AMBITION).time(t).arm(arm).flip(flip).seed(7);
    if let Some(phase) = walk {
        f = f.walk(phase);
    }
    svgr!(<g stroke={INK} stroke-width={0.9 / scale.max(0.5) * 1.6}>{f.draw()}</g>)
}

/// Shot A: a little grey pellet on a velvet cushion, gilded by a gilder's brush.
fn gilding(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    // "there will always be a gilder" begins 2.4 s into the line
    let sweep = ease_in_out(progress(t, b0 + 2.3, 1.9));
    let brush_in = ramp(t, b0 + 1.6, 0.6) * (1.0 - ramp(t, b0 + 4.4, 0.6));
    let brush_x = lerp(720.0, 900.0, sweep);
    let zoom = 1.0 + 0.1 * progress(t, 5.0, 7.0);
    let cam = camera(zoom, 810.0, 520.0);
    let sparkle_on = ramp(t, b0 + 3.0, 1.0);
    let mut sparkles = String::new();
    let mut rng = Rng::new(611);
    for i in 0..18 {
        let x = rng.range(720.0, 900.0);
        let y = rng.range(440.0, 540.0);
        let tw = ((t * (1.4 + (i % 4) as f32 * 0.5) + i as f32 * 1.9).sin() * 0.5 + 0.5).powf(10.0);
        let r = 2.0 + 10.0 * tw;
        if tw > 0.15 {
            let _ = write!(sparkles, "M{} {} l{r:.1} {r:.1} l-{r:.1} {r:.1} l-{r:.1} -{r:.1} Z ", n(x), n(y - r));
        }
    }
    // flakes of gold leaf drifting down
    let mut flakes = String::new();
    let mut rng = Rng::new(612);
    for _ in 0..22 {
        let x0 = rng.range(560.0, 1080.0);
        let speed = rng.range(14.0, 30.0);
        let y = (rng.f() * 500.0 + (t - b0) * speed).rem_euclid(520.0) + 120.0;
        let x = x0 + (t * 1.3 + x0).sin() * 18.0;
        let w = 7.0 * (t * 2.0 + x0).cos().abs() + 1.0;
        let _ = write!(flakes, "M{} {} h{} l2 7 h-{} Z ", n(x), n(y), n(w), n(w));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={PLUM} />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.35" />
        <circle cx="810" cy="380" r="620" fill="url(#glow-gold)" opacity="0.5" />
        <g transform={cam}>
            <path d="M600 600 H1020 L1000 640 H620 Z" fill={GOLD} stroke={INK} stroke-width="2.2" />
            <path d="M630 640 H990 V740 H630 Z" fill="#4a2a18" stroke={INK} stroke-width="2.4" />
            <path d="M630 640 H990 V740 H630 Z" fill="url(#hatch-2)" opacity="0.4" />
            <path d="M610 740 H1010 V770 H610 Z" fill={GOLD_DEEP} stroke={INK} stroke-width="2.2" />
            <path d="M650 660 H970 M650 720 H970" stroke={GOLD} stroke-width="3" />
            <path d={blob(&[(610.0, 600.0), (660.0, 540.0), (810.0, 526.0), (960.0, 540.0), (1010.0, 600.0), (810.0, 612.0)])} fill={VELVET} stroke={INK} stroke-width="2.4" />
            <path d={blob(&[(610.0, 600.0), (660.0, 540.0), (810.0, 526.0), (960.0, 540.0), (1010.0, 600.0), (810.0, 612.0)])} fill="url(#hatch-1)" opacity="0.4" />
            <circle cx="616" cy="596" r="10" fill={GOLD} stroke={INK} stroke-width="1.5" />
            <circle cx="1004" cy="596" r="10" fill={GOLD} stroke={INK} stroke-width="1.5" />
            <path d="M752 536 L752 512 A58 17 0 0 1 868 512 L868 536 A58 17 0 0 1 752 536 Z" fill="#8c8a86" stroke={INK} stroke-width="2.2" />
            <ellipse cx="810" cy="512" rx="58" ry="17" fill="#a7a5a0" stroke={INK} stroke-width="2.2" />
            <clipPath id="ch06-gilt"><rect x="740" y="470" width={(140.0 * sweep).max(0.1)} height="90" /></clipPath>
            <g clip-path="url(#ch06-gilt)">
                <path d="M752 536 L752 512 A58 17 0 0 1 868 512 L868 536 A58 17 0 0 1 752 536 Z" fill={GOLD_DEEP} stroke={INK} stroke-width="2.2" />
                <ellipse cx="810" cy="512" rx="58" ry="17" fill={GOLD} stroke={INK} stroke-width="2.2" />
                <ellipse cx="792" cy="508" rx="26" ry="5" fill="#fff2c4" opacity="0.7" />
            </g>
            <g transform={format!("translate({} 486) rotate(-24) scale(0.8)", n(brush_x))} opacity={brush_in}>
                <path d="M-46 -10 H46 L40 14 H-40 Z" fill={GOLD} stroke={INK} stroke-width="1.6" />
                <path d="M-40 -10 L-36 -60 H36 L40 -10 Z" fill="#c9b48a" stroke={INK} stroke-width="1.6" />
                <path d="M-36 -60 V-150 H36 V-60" fill="#4a2a18" stroke={INK} stroke-width="1.6" />
                <path d="M-30 -14 V12 M-16 -14 V12 M-2 -14 V12 M12 -14 V12 M26 -14 V12" stroke="#7a5a1a" stroke-width="1" />
            </g>
            <path d={flakes} fill={GOLD} stroke={GOLD_DEEP} stroke-width="0.6" opacity="0.85" />
            <path d={sparkles} fill="#fffbe8" opacity={sparkle_on} />
        </g>
    </g>)
}

/// A brass gear with `teeth` teeth, centred on (x, y), turned by `angle` degrees.
fn gear(x: f32, y: f32, r: f32, teeth: usize, angle: f32) -> Svgr<'static> {
    let mut d = String::new();
    for i in 0..teeth * 2 {
        let a0 = std::f32::consts::TAU * i as f32 / (teeth * 2) as f32;
        let a1 = std::f32::consts::TAU * (i as f32 + 1.0) / (teeth * 2) as f32;
        let rr = if i % 2 == 0 { r } else { r * 0.8 };
        let _ = write!(d, "{}{} {} L{} {} ", if i == 0 { "M" } else { "L" }, n(rr * a0.cos()), n(rr * a0.sin()), n(rr * a1.cos()), n(rr * a1.sin()));
    }
    d.push('Z');
    svgr!(<g transform={format!("translate({} {}) rotate({:.1})", n(x), n(y), angle)}>
        <path d={d} fill={GOLD_DEEP} stroke={INK} stroke-width="1.6" />
        <circle r={r * 0.45} fill={GOLD} stroke={INK} stroke-width="1.4" />
        <circle r={r * 0.12} fill={INK} />
    </g>)
}

/// Interpolates camera keyframes (time, zoom, fx, fy), easing between them.
fn camera_keys(t: f32, keys: &[(f32, f32, f32, f32)]) -> String {
    let mut k = (keys[0].1, keys[0].2, keys[0].3);
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if t >= a.0 {
            let u = ease_in_out(progress(t, a.0, b.0 - a.0));
            k = (lerp(a.1, b.1, u), lerp(a.2, b.2, u), lerp(a.3, b.3, u));
        }
    }
    camera(k.0, k.1, k.2)
}

/// A jagged electric arc from `p` to `q`, different on every other frame.
fn arc(p: (f32, f32), q: (f32, f32), seed: u64) -> String {
    let mut rng = Rng::new(seed);
    let steps = 12;
    let mut d = format!("M{} {}", n(p.0), n(p.1));
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (nx, ny) = (-dy / len, dx / len);
    for i in 1..steps {
        let u = i as f32 / steps as f32;
        let off = rng.range(-26.0, 26.0) * (1.0 - (2.0 * u - 1.0).abs());
        let _ = write!(d, " L{} {}", n(p.0 + dx * u + nx * off), n(p.1 + dy * u + ny * off));
    }
    let _ = write!(d, " L{} {}", n(q.0), n(q.1));
    d
}

/// Shot B: the theatre: Mr. Glister, his Oracle, and the pellet that floats too well.
fn stage(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let b2 = a.beat(2);
    // phrase starts inside line 1: "in a coat the colour of ambition" +4.5 s,
    // "with a machine he called the Oracle" +7.1 s, "and a little grey pellet" +9.4 s
    let coat = b1 + 4.5;
    let oracle = b1 + 7.1;
    let pellet = b1 + 9.4;
    let rich = b2 + 6.9;
    let walk = progress(t, b1 - 0.4, 3.4);
    let gx = lerp(-60.0, 470.0, ease_out(walk));
    let walking = if walk < 1.0 { Some(t * 7.5) } else { None };
    let tip = window(t, b1 + 3.4, b1 + 5.2, 0.4);
    let point = window(t, oracle - 0.2, pellet + 1.0, 0.5).max(ramp(t, b2, 0.6) * 0.8);
    let cam = camera_keys(
        t,
        &[
            (b1 - 1.0, 1.0, 810.0, 400.0),
            (coat - 0.4, 1.0, 810.0, 400.0),
            (coat + 0.8, 1.28, 470.0, 470.0),
            (oracle - 0.2, 1.28, 470.0, 470.0),
            (oracle + 0.9, 1.25, 1300.0, 420.0),
            (pellet - 0.3, 1.25, 1300.0, 420.0),
            (pellet + 0.9, 1.4, 830.0, 480.0),
            (b2 - 0.2, 1.4, 830.0, 480.0),
            (b2 + 1.2, 1.0, 810.0, 400.0),
        ],
    );
    let eye_open = ramp(t, oracle, 0.8) * (1.0 - 0.9 * window((t * 0.37).fract(), 0.0, 0.08, 0.02));
    let look = (noise(t * 0.7, 21) * 26.0, noise(t * 0.6, 22) * 14.0);
    let spot_oracle = ramp(t, oracle - 0.3, 0.8);
    let spot_pellet = ramp(t, pellet - 0.3, 0.8);
    let bob = (t * 2.2).sin() * 6.0;
    let pellet_y = 470.0 + bob - 30.0 * (1.0 - ramp(t, pellet - 0.4, 1.0));
    let arcs_on = ramp(t, b2 + 0.2, 0.4);
    let banner = ease_in_out(progress(t, b2 + 0.6, 1.6));
    let shower = ramp(t, rich - 0.2, 0.8);
    let footlight = 0.75 + 0.25 * noise(t * 5.0, 5) + 0.3 * shower;
    let lamps: Vec<Svgr> = (0..9)
        .map(|i| {
            let x = 170.0 + i as f32 * 160.0;
            svgr!(<g>
                <circle cx={x} cy="650" r="70" fill="url(#glow-lamp)" opacity={0.7 * footlight} />
                <path d={format!("M{} 662 h44 l-6 -14 h-32 Z", n(x - 22.0))} fill={GOLD_DEEP} stroke={INK} stroke-width="1.4" />
            </g>)
        })
        .collect();
    let mut planks = String::new();
    for i in 0..17 {
        let x = -400.0 + i as f32 * 150.0;
        let _ = write!(planks, "M{} 812 L{} 640 ", n(x), n(810.0 + (x - 810.0) * 0.45));
    }
    let rays: String = (0..16)
        .map(|i| {
            let a0 = std::f32::consts::PI * (i as f32 / 16.0) + t * 0.02;
            let a1 = a0 + 0.08;
            format!(
                "M810 600 L{} {} L{} {} Z ",
                n(810.0 + 900.0 * a0.cos()),
                n(600.0 - 900.0 * a0.sin()),
                n(810.0 + 900.0 * a1.cos()),
                n(600.0 - 900.0 * a1.sin())
            )
        })
        .collect();
    let arcs = if arcs_on > 0.0 {
        let seed = (t * 12.0) as u64;
        let a1 = arc((1300.0, 236.0), (830.0, pellet_y - 8.0), seed);
        let a2 = arc((1300.0, 236.0), (830.0, pellet_y - 8.0), seed + 999);
        svgr!(<g opacity={arcs_on}>
            <path d={a1.clone()} stroke="#c9b8ff" stroke-width="10" fill="none" opacity="0.3" />
            <path d={a1} stroke="#ffffff" stroke-width="2.4" fill="none" />
            <path d={a2} stroke="#e3d9ff" stroke-width="1.4" fill="none" opacity="0.8" />
            <circle cx="830" cy={pellet_y - 8.0} r="60" fill="url(#glow-white)" opacity="0.6" />
        </g>)
    } else {
        Svgr::default()
    };
    let mut coins = String::new();
    let mut rng = Rng::new(613);
    for _ in 0..40 {
        let x = rng.range(-20.0, 1640.0);
        let y = (rng.f() * 900.0 + (t - rich) * rng.range(180.0, 300.0)).rem_euclid(900.0) - 60.0;
        let rx = 7.0 * ((t * 4.0 + x).sin()).abs() + 1.0;
        let _ = write!(coins, "M{} {} m-{rx:.1} 0 a{rx:.1} 7 0 1 0 {:.1} 0 a{rx:.1} 7 0 1 0 -{:.1} 0 ", n(x), n(y), rx * 2.0, rx * 2.0);
    }
    let audience: String = (0..13)
        .map(|i| {
            let x = 40.0 + i as f32 * 128.0 + (i % 2) as f32 * 20.0;
            let h = 40.0 + (i * 37 % 30) as f32;
            let bob = (t * 1.3 + i as f32).sin() * 3.0;
            if i % 3 == 0 {
                format!("M{} 812 V{} a46 46 0 0 1 92 0 V812 Z M{} {} h44 v-46 h-44 Z M{} {} h70 v6 h-70 Z ", n(x), n(800.0 - h + bob), n(x + 24.0), n(760.0 - h + bob), n(x + 11.0), n(760.0 - h + bob))
            } else {
                format!("M{} 812 V{} a46 46 0 0 1 92 0 V812 Z M{} {} a24 24 0 1 1 48 0 Z ", n(x), n(800.0 - h + bob), n(x + 22.0), n(760.0 - h + bob))
            }
        })
        .collect();
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={PLUM} />
        <path d={rays} fill={GOLD} opacity="0.18" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-1)" opacity="0.3" />
        <g transform={cam}>
            <path d="M-200 640 H1820 L1820 900 H-200 Z" fill="#5b3a22" stroke={INK} stroke-width="2" />
            <path d={planks} stroke={INK} stroke-width="1.2" opacity="0.6" />
            <path d="M-200 640 H1820 L1820 900 H-200 Z" fill="url(#hatch-2)" opacity="0.35" />
            <path d="M120 -40 L420 700 L620 700 L260 -40 Z" fill="#ffe6a0" opacity={0.16 * (1.0 + ramp(t, coat - 0.3, 0.8))} />
            <ellipse cx={gx + 10.0} cy="702" rx="120" ry="18" fill="#ffe6a0" opacity="0.35" />
            <g opacity={0.35 + 0.65 * spot_oracle}>
                <circle cx="1300" cy="420" r="300" fill="url(#glow-gold)" opacity="0.5" />
                {gear(1188.0, 560.0, 46.0, 12, t * 40.0)}
                {gear(1420.0, 600.0, 38.0, 10, -t * 52.0)}
                <path d="M1190 700 L1210 420 H1390 L1410 700 Z" fill="#9a7432" stroke={INK} stroke-width="2.6" />
                <path d="M1190 700 L1210 420 H1390 L1410 700 Z" fill="url(#hatch-1)" opacity="0.35" />
                <path d="M1200 640 H1400 M1206 520 H1394" stroke={GOLD} stroke-width="4" />
                <rect x="1236" y="600" width="128" height="30" fill={GOLD} stroke={INK} stroke-width="1.6" />
                <text x="1300" y="622" text-anchor="middle" font-family={DISPLAY_SC} font-size="20" letter-spacing="3" fill={INK}>"The Oracle"</text>
                <path d="M1200 422 C1200 300 1400 300 1400 422 Z" fill="#b08a3a" stroke={INK} stroke-width="2.6" />
                <path d="M1300 300 V236" stroke={INK} stroke-width="4" />
                <circle cx="1300" cy="232" r="12" fill={GOLD} stroke={INK} stroke-width="2" />
                <circle cx="1300" cy="380" r="74" fill="#2a1830" stroke={GOLD} stroke-width="6" />
                <ellipse cx="1300" cy="380" rx="66" ry={(66.0 * eye_open).max(0.1)} fill="#f8f1df" />
                <circle cx={1300.0 + look.0} cy={380.0 + look.1} r={(30.0 * eye_open).max(0.1)} fill="#6b3fa0" />
                <circle cx={1300.0 + look.0} cy={380.0 + look.1} r={(13.0 * eye_open).max(0.1)} fill={INK} />
                <circle cx={1290.0 + look.0} cy={370.0 + look.1} r={(6.0 * eye_open).max(0.1)} fill="#ffffff" />
                <circle cx="1300" cy="380" r="140" fill="url(#glow-gold)" opacity={0.35 * eye_open} />
                {smoke(1232.0, 330.0, t, 31, 0.5, "#e8e0d0", 0.4)}
            </g>
            <g opacity={0.35 + 0.65 * spot_pellet}>
                <path d="M780 700 L790 560 H870 L880 700 Z" fill={GOLD} stroke={INK} stroke-width="2.4" />
                <path d="M780 700 L790 560 H870 L880 700 Z" fill="url(#hatch-1)" opacity="0.3" />
                <text x="830" y="640" text-anchor="middle" font-family={DISPLAY_SC} font-size="15" letter-spacing="2" fill={INK}>"Glisterium"</text>
                <path d="M790 560 V510 A40 40 0 0 0 870 510 V560 H850 V512 A20 20 0 0 1 810 512 V560 Z" fill={RED_INK} stroke={INK} stroke-width="2" />
                <rect x="790" y="540" width="20" height="20" fill="#c9c9c9" stroke={INK} stroke-width="1.5" />
                <rect x="850" y="540" width="20" height="20" fill="#c9c9c9" stroke={INK} stroke-width="1.5" />
                <circle cx="830" cy={pellet_y} r="70" fill="url(#glow-white)" opacity={0.4 * spot_pellet} />
                <path d={format!("M806 {} v8 a24 8 0 0 0 48 0 v-8 Z", n(pellet_y))} fill="#7d7b78" stroke={INK} stroke-width="1.6" />
                <ellipse cx="830" cy={pellet_y} rx="24" ry="8" fill="#9c9a96" stroke={INK} stroke-width="1.6" />
            </g>
            {arcs}
            {lamps}
            {glister(gx, 702.0, 3.3, t, (0.18 + 0.55 * tip + 0.45 * point).min(0.9), walking, false)}
            <g>
                <clipPath id="ch06-curtains"><path d="M-60 -40 C80 100 60 420 140 812 L-60 812 Z M1680 -40 C1540 100 1560 420 1480 812 L1680 812 Z" /></clipPath>
                <path d="M-60 -40 C80 100 60 420 140 812 L-60 812 Z" fill={CRIMSON} stroke={INK} stroke-width="2.4" />
                <path d="M1680 -40 C1540 100 1560 420 1480 812 L1680 812 Z" fill={CRIMSON} stroke={INK} stroke-width="2.4" />
                <path d="M-20 -40 C70 200 40 500 90 812 M30 -40 C110 200 90 500 120 812 M1640 -40 C1550 200 1580 500 1530 812 M1590 -40 C1510 200 1530 500 1500 812" stroke="#5a1220" stroke-width="5" fill="none" clip-path="url(#ch06-curtains)" />
                <circle cx="96" cy="430" r="14" fill={GOLD} stroke={INK} stroke-width="1.6" />
                <circle cx="1524" cy="430" r="14" fill={GOLD} stroke={INK} stroke-width="1.6" />
            </g>
        </g>
        <path d="M-10 -10 H1630 V60 Q1530 100 1430 60 Q1330 100 1230 60 Q1130 100 1030 60 Q930 100 830 60 Q730 100 630 60 Q530 100 430 60 Q330 100 230 60 Q130 100 30 60 L-10 60 Z" fill={CRIMSON} stroke={INK} stroke-width="2.4" />
        <path d="M-10 60 Q130 100 230 60 Q330 100 430 60 Q530 100 630 60 Q730 100 830 60 Q930 100 1030 60 Q1130 100 1230 60 Q1330 100 1430 60 Q1530 100 1630 60" stroke={GOLD} stroke-width="5" fill="none" stroke-dasharray="3 5" />
        <g opacity={ramp(banner, 0.0, 0.05)}>
            <clipPath id="ch06-banner"><rect x={810.0 - 560.0 * banner} y="90" width={(1120.0 * banner).max(0.1)} height="120" /></clipPath>
            <g clip-path="url(#ch06-banner)">
                <path d="M260 118 H1360 L1400 150 L1360 182 H260 L220 150 Z" fill="#f3e3b0" stroke={GOLD_DEEP} stroke-width="4" />
                <text x="810" y="164" text-anchor="middle" font-family={DISPLAY_SC} font-size="38" letter-spacing="4" fill={CRIMSON}>"Glisterium · Lossless at Room Temperature"</text>
            </g>
        </g>
        <path d={coins} fill={GOLD} stroke={GOLD_DEEP} stroke-width="0.8" opacity={shower} />
        <path d={audience} fill="#120c10" />
    </g>)
}

/// Shot C: half the city buys shares; Selenium pays in every penny she saved.
fn shares(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let cue2 = a.timing.lines[3].cues.get(1).map_or(b3 + 5.2, |c| c.start);
    // "Selenium among them" starts 3.8 s into the line; "with every penny" at the second cue
    let selenium = ramp(t, b3 + 3.6, 0.8);
    let mut crowd = Vec::new();
    let mut papers = Vec::new();
    let mut rng = Rng::new(614);
    let kinds = [Kind::Bowler, Kind::Bonnet, Kind::Man, Kind::Bowler, Kind::Woman, Kind::Bonnet, Kind::Youth];
    for row in 0..3 {
        let base = 600.0 + row as f32 * 70.0;
        let scale = 2.2 + row as f32 * 0.45;
        let count = 9 - row;
        for i in 0..count {
            let x = 40.0 + i as f32 * (880.0 / count as f32) + rng.range(-20.0, 20.0) + row as f32 * 30.0;
            let kind = kinds[(rng.next_u64() % kinds.len() as u64) as usize];
            let wave = 0.55 + 0.4 * (t * 3.0 + i as f32 * 1.3 + row as f32).sin().abs();
            let seed = (row * 10 + i) as u32;
            crowd.push(Figure::new(kind, x, base, scale).time(t).arm(wave).seed(seed).flip(i % 3 == 0).draw());
            let head_y = base - 95.0 * scale;
            let px = x + if i % 3 == 0 { -14.0 } else { 14.0 } * scale;
            let py = head_y - 30.0 * scale * wave + (t * 6.0 + i as f32).sin() * 6.0;
            let rot = (t * 5.0 + i as f32 * 2.0).sin() * 14.0;
            papers.push(svgr!(<g transform={format!("translate({} {}) rotate({:.1})", n(px), n(py), rot)}>
                <rect x="-16" y="-11" width="32" height="22" fill="#f6ecd2" stroke={INK} stroke-width="1.2" />
                <rect x="-12" y="-7" width="24" height="14" fill="none" stroke={GOLD_DEEP} stroke-width="1" />
            </g>));
        }
    }
    let mut confetti = Vec::new();
    let mut rng = Rng::new(615);
    for _ in 0..26 {
        let x0 = rng.range(-20.0, 1640.0);
        let speed = rng.range(50.0, 110.0);
        let y = (rng.f() * 850.0 + t * speed).rem_euclid(850.0) - 40.0;
        let x = x0 + (t * 1.7 + x0).sin() * 40.0;
        let rot = t * rng.range(-120.0, 120.0) + x0;
        let sx = (t * 3.0 + x0).cos();
        confetti.push(svgr!(<g transform={format!("translate({} {}) rotate({:.1}) scale({:.2} 1)", n(x), n(y), rot, sx)}>
            <rect x="-15" y="-10" width="30" height="20" fill="#f6ecd2" stroke={INK} stroke-width="1.1" />
            <path d="M-10 -4 H10 M-10 0 H6 M-10 4 H8" stroke={INK} stroke-width="0.7" />
        </g>));
    }
    // coins pass from Selenium's hand to the clerk's tray, one after another
    let coins: Vec<Svgr> = (0..7)
        .map(|i| {
            let start = cue2 + 0.15 + i as f32 * 0.24;
            let u = ease_in_out(progress(t, start, 0.45));
            let shown = t > start;
            let x = lerp(1112.0, 1218.0, u);
            let y = lerp(548.0, 556.0, u) - 34.0 * (std::f32::consts::PI * u).sin();
            let o = if shown { 1.0 } else { 0.0 };
            svgr!(<g opacity={o}>
                <ellipse cx={x} cy={y} rx="7" ry="4" fill={GOLD} stroke={INK} stroke-width="1" />
            </g>)
        })
        .collect();
    let tray = ((t - cue2 - 0.6) / 0.24).clamp(0.0, 7.0) as usize;
    let mut pile = String::new();
    for i in 0..tray {
        let _ = write!(pile, "M{} {} m-7 0 a7 4 0 1 0 14 0 a7 4 0 1 0 -14 0 ", n(1222.0 + (i % 3) as f32 * 9.0), n(560.0 - (i / 3) as f32 * 4.0));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#sky-dusk)" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.2" />
        {skyline(41, -60.0, 1700.0, 520.0, 300.0, Era::Old, "#3a2a3a", LAMP, 0.55, t)}
        <path d="M200 120 L520 250 M1400 140 L1100 260" stroke={INK} stroke-width="2" />
        <path d="M300 160 h120 v60 h-120 Z M1170 190 h140 v60 h-140 Z" fill={CRIMSON} stroke={GOLD} stroke-width="3" />
        <text x="360" y="198" text-anchor="middle" font-family={DISPLAY_SC} font-size="18" letter-spacing="2" fill={GOLD}>"Glisterium"</text>
        <text x="1240" y="228" text-anchor="middle" font-family={DISPLAY_SC} font-size="18" letter-spacing="2" fill={GOLD}>"Buy Now"</text>
        <rect x="-10" y="520" width="1640" height="292" fill="#4a3a32" stroke={INK} stroke-width="2" />
        <rect x="-10" y="520" width="1640" height="292" fill="url(#stipple)" opacity="0.5" />
        <circle cx="1080" cy="440" r="240" fill="url(#glow-white)" opacity={0.45 * selenium} />
        <path d="M1150 330 L1160 600 M1460 330 L1450 600" stroke="#4a2a18" stroke-width="8" />
        <path d="M1130 330 Q1170 360 1210 330 Q1250 360 1290 330 Q1330 360 1370 330 Q1410 360 1450 330 Q1470 345 1480 330 L1480 290 L1130 290 Z" fill={GOLD} stroke={INK} stroke-width="2" />
        <path d="M1180 290 V340 M1250 290 V350 M1320 290 V340 M1390 290 V350" stroke={VELVET} stroke-width="22" opacity="0.8" />
        <rect x="1150" y="240" width="310" height="52" fill={PLUM} stroke={GOLD} stroke-width="3" />
        <text x="1305" y="274" text-anchor="middle" font-family={DISPLAY_SC} font-size="22" letter-spacing="2" fill={GOLD}>"Glisterium Shares"</text>
        {Figure::new(Kind::Bowler, 1330.0, 640.0, 2.9).time(t).arm(0.3).flip(true).seed(9).draw()}
        <rect x="1160" y="560" width="300" height="120" fill="#6b4a2e" stroke={INK} stroke-width="2.4" />
        <rect x="1160" y="560" width="300" height="120" fill="url(#hatch-2)" opacity="0.4" />
        <text x="1310" y="620" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="22" fill={GOLD}>"One Guinea"</text>
        <path d="M1206 562 h50 l-6 -8 h-38 Z" fill="#9a9690" stroke={INK} stroke-width="1.2" />
        <path d={pile} fill={GOLD} stroke={INK} stroke-width="0.8" />
        {crowd}
        {papers}
        {Figure::new(Kind::Girl, 1080.0, 690.0, 3.0).fill("#2f3d5c").time(t).arm(0.42 * ramp(t, cue2 - 0.3, 0.5)).seed(11).draw()}
        {coins}
        {confetti}
    </g>)
}

/// Shot D: Mr. Glister before the Assayer's shop; his shadow climbs to the seal.
fn shadow(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    // "He wanted the Assayer's seal." begins 2.2 s into the line
    let reach = ease_in_out(progress(t, b4 - 0.6, 3.4));
    let seal = ramp(t, b4 + 2.2, 0.6);
    let pulse = 0.8 + 0.2 * (t * 4.0).sin();
    let shadow_scale = lerp(5.2, 7.0, reach);
    let sx = lerp(820.0, 980.0, reach);
    let sy = lerp(900.0, 820.0, reach);
    let zoom = 1.0 + 0.06 * progress(t, b4 - 1.0, 6.0);
    let cam = camera(zoom, 1180.0, 330.0);
    let jars: String = (0..5)
        .map(|i| format!("M{} 520 h26 v-40 h-26 Z ", 1040 + i * 46))
        .collect();
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#sky-gold)" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.15" />
        <circle cx="60" cy="380" r="520" fill="url(#glow-gold)" opacity="0.7" />
        <g transform={cam}>
            <rect x="620" y="150" width="380" height="520" fill="#5b4038" stroke={INK} stroke-width="2.4" />
            <rect x="620" y="150" width="380" height="520" fill="url(#bricks)" opacity="0.35" />
            <path d="M700 420 h180 v250 h-180 Z" fill="#3a2a22" stroke={INK} stroke-width="2" />
            <path d="M700 300 L790 250 L880 300" stroke={INK} stroke-width="3" fill="none" />
            <rect x="1340" y="170" width="300" height="500" fill="#5b4038" stroke={INK} stroke-width="2.4" />
            <rect x="1340" y="170" width="300" height="500" fill="url(#bricks)" opacity="0.35" />
            <path d="M1000 670 V110 L1170 40 L1340 110 V670 Z" fill="#7a5a44" stroke={INK} stroke-width="2.6" />
            <path d="M1000 670 V110 L1170 40 L1340 110 V670 Z" fill="url(#bricks)" opacity="0.3" />
            <path d="M1050 230 h60 v80 h-60 Z M1230 230 h60 v80 h-60 Z M1050 130 h60 v60 h-60 Z M1230 130 h60 v60 h-60 Z" fill="#2a2a34" stroke={INK} stroke-width="2" />
            <path d="M1020 540 V440 H1220 V540 Z" fill="#c8b98a" stroke={INK} stroke-width="2.4" />
            <path d={jars} fill="#7fc8f0" stroke={INK} stroke-width="1.2" opacity="0.8" />
            <path d="M1240 670 V450 H1320 V670 Z" fill="#3a2a1c" stroke={INK} stroke-width="2.4" />
            <circle cx="1306" cy="560" r="4" fill={GOLD} />
            <rect x="1010" y="340" width="320" height="80" fill="#2a1e14" stroke={GOLD_DEEP} stroke-width="3" />
            <text x="1150" y="370" text-anchor="middle" font-family={DISPLAY_SC} font-size="20" letter-spacing="2" fill={GOLD}>"A. Thrum · Assayer"</text>
            <text x="1150" y="402" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="19" fill={GOLD}>"We Weigh What the Machines Dream"</text>
            <circle cx="1300" cy="380" r={(90.0 * seal).max(0.1)} fill="url(#glow-red)" opacity={seal * pulse} />
            <path d={blob(&[(1300.0, 358.0), (1318.0, 364.0), (1324.0, 380.0), (1318.0, 397.0), (1300.0, 402.0), (1282.0, 396.0), (1276.0, 380.0), (1283.0, 363.0)])} fill={mix("#7a1a14", "#c0281c", seal)} stroke={INK} stroke-width="1.6" />
            <text x="1300" y="387" text-anchor="middle" font-family={CANON} font-size="17" fill="#f2c9b8">"A.T."</text>
            <clipPath id="ch06-wall"><rect x="1000" y="40" width="340" height="630" /></clipPath>
            <filter id="ch06-flat" x="0" y="0" width="1" height="1">
                <feFlood flood-color="#120a06" />
                <feComposite in2="SourceAlpha" operator="in" />
            </filter>
            <g clip-path="url(#ch06-wall)" opacity="0.6" filter="url(#ch06-flat)">
                {Figure::new(Kind::Gent, sx, sy, shadow_scale).fill("#120a06").arm(0.25 + 0.5 * reach).time(t).seed(7).draw()}
            </g>
            <path d="M-200 670 H1800 V900 H-200 Z" fill="#6b5a48" stroke={INK} stroke-width="2" />
            <path d="M-200 670 H1800 V900 H-200 Z" fill="url(#stipple)" opacity="0.55" />
            <path d={format!("M380 722 L{} 690 L{} 676 L392 712 Z", n(lerp(900.0, 1000.0, reach)), n(lerp(900.0, 1000.0, reach)))} fill="#120a06" opacity="0.4" />
            {glister(360.0, 720.0, 3.0, t, 0.15, None, false)}
        </g>
    </g>)
}
