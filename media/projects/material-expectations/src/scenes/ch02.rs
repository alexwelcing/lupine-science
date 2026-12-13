//! Chapter the Second: The Heap.
//! The black and glittering alp at Erith; the cell-larks on its slope; soup at its foot;
//! Selenium singing to the dead cells under a rising moon.
use super::cut;
use crate::figures::{Figure, Kind};
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 4] = [
        (0.0, heap_wide),
        (a.beat(2) - 0.2, slope),
        (a.beat(4) - 0.2, soup),
        (a.beat(5) - 0.2, moonrise),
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

/// Gulls wheeling over an area, wings beating.
fn gulls(t: f32, seed: u64, count: usize, cx: f32, cy: f32, spread: f32, color: &str) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut d = String::new();
    for i in 0..count {
        let r = spread * rng.range(0.35, 1.0);
        let speed = rng.range(0.12, 0.25) * if rng.f() > 0.5 { 1.0 } else { -1.0 };
        let phase = rng.f() * 6.28;
        let ang = phase + t * speed;
        let x = cx + ang.cos() * r;
        let y = cy + ang.sin() * r * 0.35 + noise(t * 0.4, i as u32) * 10.0;
        let s = rng.range(4.0, 7.0);
        let flap = (t * rng.range(5.0, 7.0) + phase).sin() * s * 0.7;
        let _ = write!(
            d,
            "M{} {} Q{} {} {} {} Q{} {} {} {} ",
            n(x - s * 1.6),
            n(y),
            n(x - s * 0.8),
            n(y - flap),
            n(x),
            n(y + 0.8),
            n(x + s * 0.8),
            n(y - flap),
            n(x + s * 1.6),
            n(y)
        );
    }
    svgr!(<path d={d} stroke={color.to_owned()} stroke-width="1.7" fill="none" stroke-linecap="round" />)
}

/// A pile of close-up battery cells below the line through `top` (a function of x).
fn cells_close(seed: u64, count: usize, x0: f32, x1: f32, top: fn(f32) -> f32, depth: f32, scale: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut bodies = String::new();
    let mut caps = String::new();
    let mut wraps = [String::new(), String::new(), String::new()];
    for _ in 0..count {
        let x = rng.range(x0, x1);
        let y = top(x) + 6.0 + rng.f().powf(0.8) * depth;
        let a = rng.range(-80.0_f32, 80.0).to_radians();
        let len = rng.range(26.0, 54.0) * scale;
        let w = len * rng.range(0.3, 0.42);
        let (s, c) = a.sin_cos();
        let corner = |dx: f32, dy: f32| (x + dx * c - dy * s, y + dx * s + dy * c);
        let p = [corner(-len / 2.0, -w / 2.0), corner(len / 2.0, -w / 2.0), corner(len / 2.0, w / 2.0), corner(-len / 2.0, w / 2.0)];
        let _ = write!(bodies, "M{} {} L{} {} L{} {} L{} {} Z ", n(p[0].0), n(p[0].1), n(p[1].0), n(p[1].1), n(p[2].0), n(p[2].1), n(p[3].0), n(p[3].1));
        // a faded wrapper band on some cells
        if rng.f() > 0.45 {
            let k = (rng.next_u64() % 3) as usize;
            let q = [corner(-len * 0.1, -w / 2.0), corner(len * 0.22, -w / 2.0), corner(len * 0.22, w / 2.0), corner(-len * 0.1, w / 2.0)];
            let _ = write!(wraps[k], "M{} {} L{} {} L{} {} L{} {} Z ", n(q[0].0), n(q[0].1), n(q[1].0), n(q[1].1), n(q[2].0), n(q[2].1), n(q[3].0), n(q[3].1));
        }
        let cap = corner(len / 2.0, 0.0);
        let r = w * 0.22;
        let _ = write!(caps, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(cap.0), n(cap.1), r * 2.0, r * 2.0);
    }
    svgr!(<g>
        <path d={bodies} fill="#3d372d" stroke="#0d0b08" stroke-width="1.1" />
        <path d={wraps[0].clone()} fill="#6e3b2c" opacity="0.85" />
        <path d={wraps[1].clone()} fill="#3e5363" opacity="0.85" />
        <path d={wraps[2].clone()} fill="#6b6440" opacity="0.85" />
        <path d={caps} fill="#9c9483" />
    </g>)
}

/// A sack slung on a picker's back; (x, y) is the figure's feet, facing right.
fn sack(x: f32, y: f32, s: f32, t: f32, seed: u32) -> Svgr<'static> {
    let sway = noise(t * 0.8, seed) * 1.5;
    let d = blob(&[(-18.0, -44.0), (-8.0, -52.0), (-2.0, -40.0), (-3.0, -22.0), (-14.0, -16.0), (-22.0, -26.0)]);
    svgr!(<g transform={format!("translate({} {}) scale({}) rotate({})", n(x), n(y), s, n(sway))}>
        <path d={d.clone()} fill="#6d5f49" stroke={INK} stroke-width="1" />
        <path d={d} fill="url(#hatch-1)" opacity="0.5" />
        <path d="M-6 -50 C0 -50 4 -46 6 -42" stroke={INK} stroke-width="1.2" fill="none" />
    </g>)
}

fn heap_wide(t: f32, a: &Art) -> Svgr<'static> {
    let push = 1.0 + 0.14 * ease_in_out(progress(t, 3.0, a.beat(2) - 3.0));
    let focus_x = lerp(760.0, 980.0, progress(t, 3.0, a.beat(2) - 3.0));
    let cam = camera(push, focus_x, 330.0);
    let alp = cue(a, 1, 3);
    let glints = 0.3 + 0.7 * ramp(t, alp - 0.4, 2.6);
    // cells riding the conveyor up the heap's right flank
    let mut belt_cells = String::new();
    for i in 0..14 {
        let u = ((t * 0.045 + i as f32 / 14.0) % 1.0).abs();
        let x = lerp(1660.0, 1150.0, u);
        let y = lerp(470.0, 248.0, u);
        let _ = write!(belt_cells, "M{} {} h12 v-6 h-12 Z ", n(x - 6.0), n(y - 5.0));
    }
    let mut trestle = String::new();
    for i in 0..8 {
        let u = i as f32 / 7.0;
        let x = lerp(1640.0, 1190.0, u);
        let y = lerp(476.0, 262.0, u);
        let _ = write!(trestle, "M{} {} L{} 610 M{} {} L{} 610 ", n(x), n(y), n(x - 14.0), n(x), n(y), n(x + 14.0));
    }
    let fires: [(f32, f32, u32); 4] = [(640.0, 418.0, 1), (1046.0, 322.0, 2), (770.0, 520.0, 3), (1260.0, 470.0, 4)];
    let fire_svg: Vec<Svgr> = fires
        .iter()
        .map(|(x, y, s)| {
            let f = 0.7 + 0.3 * noise(t * 7.0, *s);
            svgr!(<g>
                {smoke(*x, *y, t + *s as f32 * 2.3, *s, 0.85, "#8d8475", 0.36)}
                <circle cx={*x} cy={*y} r={26.0 * f} fill="url(#glow-lamp)" opacity="0.9" />
                <path d={format!("M{} {} q4 -14 8 0 q-4 -6 -8 0 Z", n(x - 4.0), n(*y))} fill={LAMP_DEEP} />
            </g>)
        })
        .collect();
    let pickers: Vec<Svgr> = [(400.0, 432.0, Kind::Boy), (560.0, 314.0, Kind::Girl), (760.0, 196.0, Kind::Boy), (1000.0, 224.0, Kind::Girl), (1200.0, 386.0, Kind::Boy)]
        .iter()
        .enumerate()
        .map(|(i, (x, y, k))| {
            let bob = (t * 1.3 + i as f32).sin() * 0.6;
            svgr!(<g>
                {sack(*x, y + bob, 0.5, t, i as u32)}
                {Figure::new(*k, *x, y + bob, 0.5).time(t).seed(i as u32 + 3).arm(0.3 + 0.3 * (t * 1.7 + i as f32).sin().max(0.0)).draw()}
            </g>)
        })
        .collect();
    svgr!(<g>
        {sky("sky-smog", 0.3)}
        <g transform={cam}>
            <circle cx="1260" cy="168" r="170" fill="url(#glow-white)" opacity="0.32" />
            <circle cx="1260" cy="168" r="40" fill="#f1e8cb" opacity="0.6" />
            {cloud(240.0 + t * 2.0, 140.0, 1.6, "#9d937d", 0.55)}
            {cloud(1360.0 + t * 1.4, 250.0, 1.3, "#a59b84", 0.45)}
            {skyline(12, -60.0, 520.0, 528.0, 150.0, Era::Drowned, "#8d8572", "#000000", 0.0, t)}
            {skyline(13, 1330.0, 1700.0, 528.0, 120.0, Era::Old, "#867e6b", "#000000", 0.0, t)}
            {turbine(110.0, 372.0, 0.62, t, 0.2, "#918975")}
            {turbine(1560.0, 356.0, 0.72, t + 2.0, 0.17, "#918975")}
            {heap((880.0, 140.0), 1260.0, 600.0, t, glints, 0.0)}
            {fire_svg}
            {pickers}
            <path d={trestle} stroke={INK} stroke-width="2" fill="none" />
            <path d="M1660 470 L1150 246" stroke={INK} stroke-width="7" />
            <path d="M1660 470 L1150 246" stroke="#5c5244" stroke-width="3" />
            <path d={belt_cells} fill="#2e2923" stroke={INK} stroke-width="0.8" />
            {gulls(t, 5, 9, 900.0, 120.0, 330.0, "#2b261f")}
            <path d="M-60 596 C300 584 700 606 1000 600 C1300 594 1500 604 1700 598 L1700 860 L-60 860 Z" fill="#5d5444" />
            <path d="M-60 596 C300 584 700 606 1000 600 C1300 594 1500 604 1700 598 L1700 860 L-60 860 Z" fill="url(#hatch-2)" opacity="0.45" />
            <ellipse cx="320" cy="680" rx="170" ry="16" fill="#b6ab92" opacity="0.8" />
            <ellipse cx="1240" cy="720" rx="210" ry="18" fill="#b6ab92" opacity="0.75" />
            <path d="M200 680 h70 M330 684 h90 M1130 720 h100 M1280 724 h80" stroke="#6f6656" stroke-width="1.4" />
            {reeds(21, -40.0, 1700.0, 792.0, t, 160, 90.0, "#2a251d")}
        </g>
    </g>)
}

/// The surface line of the slope in the close shots.
fn slope_top(x: f32) -> f32 {
    640.0 - 0.36 * x
}

fn slope(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(2) - 1.3;
    let drift = progress(t, start, 10.0);
    let cam = format!("translate({} {}) scale(1.06)", n(-20.0 - 40.0 * drift), n(-24.0 + 18.0 * drift));
    let climbers: [(f32, Kind, f32); 4] = [(330.0, Kind::Boy, 2.5), (640.0, Kind::Girl, 2.4), (930.0, Kind::Boy, 2.3), (1230.0, Kind::Girl, 2.2)];
    let kids: Vec<Svgr> = climbers
        .iter()
        .enumerate()
        .map(|(i, (x0, kind, s))| {
            let x = x0 + 22.0 * drift + (t * 0.9 + i as f32).sin() * 3.0;
            let y = slope_top(x) + 4.0;
            let pick = (t * 1.6 + i as f32 * 1.3).sin();
            svgr!(<g>
                {sack(x, y, *s, t, i as u32 + 1)}
                {Figure::new(*kind, x, y, *s).time(t).seed(i as u32 + 11).arm(0.15 + 0.35 * pick.max(0.0)).draw()}
            </g>)
        })
        .collect();
    let board_y = slope_top(840.0) + 170.0;
    svgr!(<g>
        {sky("sky-smog", 0.22)}
        <g transform={cam}>
            {cloud(1180.0 + t * 3.0, 120.0, 1.5, "#988f7a", 0.5)}
            {skyline(31, 1200.0, 1720.0, 300.0, 120.0, Era::Old, "#958c77", "#000000", 0.0, t)}
            {smoke(1500.0, 260.0, t, 9, 1.2, "#5a5246", 0.4)}
            <path d="M-80 669 L1700 28 L1700 900 L-80 900 Z" fill="#1f1b16" />
            <path d="M-80 669 L1700 28 L1700 900 L-80 900 Z" fill="url(#hatch-3)" opacity="0.55" />
            {cells_close(41, 230, -60.0, 1700.0, slope_top, 300.0, 1.0)}
            <path d="M-80 669 L1700 28" stroke={INK} stroke-width="3" />
            <g transform={format!("translate(700 {}) rotate(-2)", n(board_y + 40.0))}>
                <path d="M30 40 V190 M250 40 V190" stroke="#3a2c1c" stroke-width="9" />
                <rect x="0" y="0" width="280" height="96" fill="#d9cba8" stroke={INK} stroke-width="3" />
                <rect x="0" y="0" width="280" height="96" fill="url(#hatch-1)" opacity="0.25" />
                <text x="140" y="32" text-anchor="middle" font-family={SERIF_SC} font-size="21" letter-spacing="2" fill={INK}>"Erith Reclamation Co."</text>
                <path d="M30 44 H250" stroke={INK} stroke-width="1" />
                <text x="140" y="70" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="22" fill={RED_INK}>"Cell-larks wanted"</text>
                <text x="140" y="88" text-anchor="middle" font-family={SERIF_SC} font-size="13" letter-spacing="2" fill={INK}>"paid in kind"</text>
            </g>
            {kids}
            <ellipse cx="190" cy="640" rx="250" ry="230" fill="url(#glow-white)" opacity="0.55" />
            {smoke(120.0, 760.0, t * 0.6, 6, 1.6, "#a49a85", 0.35)}
            {Figure::new(Kind::Bowler, 160.0, 760.0, 3.0).time(t).arm(0.5).seed(5).draw()}
            <g transform="translate(160 760) scale(3)">
                <path d="M31 -69 L88 -64" stroke="#2e2418" stroke-width="2" stroke-linecap="round" />
            </g>
            {smoke(380.0, 560.0, t * 0.7, 4, 1.4, "#6a6355", 0.25)}
        </g>
    </g>)
}

/// A steaming iron cauldron on three legs over a fire; (x, y) is the fire's base.
fn cauldron(x: f32, y: f32, t: f32) -> Svgr<'static> {
    let f = noise(t * 8.0, 7);
    let flames = format!(
        "M{} {} q11 -{} 22 0 q9 -{} 20 0 q10 -{} 22 0 Z",
        n(x - 32.0),
        n(y),
        n(62.0 + 14.0 * f),
        n(44.0 - 10.0 * f),
        n(56.0 + 10.0 * noise(t * 9.0, 3))
    );
    svgr!(<g>
        <circle cx={x} cy={y - 20.0} r={150.0 + 20.0 * f} fill="url(#glow-lamp)" opacity="0.65" />
        {smoke(x - 20.0, y - 150.0, t, 3, 1.0, "#ece6d8", 0.3)}
        {smoke(x + 30.0, y - 150.0, t + 4.0, 8, 0.8, "#ece6d8", 0.24)}
        <path d={flames} fill={LAMP_DEEP} />
        <path d={format!("M{} {} q9 -{} 18 0 Z", n(x - 9.0), n(y), n(34.0 + 8.0 * f))} fill={LAMP} />
        <path d={format!("M{} {} L{} {} M{} {} L{} {} M{} {} L{} {}", n(x - 70.0), n(y + 6.0), n(x - 50.0), n(y - 60.0), n(x + 70.0), n(y + 6.0), n(x + 50.0), n(y - 60.0), n(x), n(y + 10.0), n(x), n(y - 50.0))} stroke={INK} stroke-width="5" />
        <path d={format!("M{} {} C{} {} {} {} {} {} Z", n(x - 92.0), n(y - 150.0), n(x - 96.0), n(y - 40.0), n(x + 96.0), n(y - 40.0), n(x + 92.0), n(y - 150.0))} fill="#26221d" stroke={INK} stroke-width="2.5" />
        <path d={format!("M{} {} C{} {} {} {} {} {} Z", n(x - 92.0), n(y - 150.0), n(x - 96.0), n(y - 40.0), n(x + 96.0), n(y - 40.0), n(x + 92.0), n(y - 150.0))} fill="url(#hatch-3)" opacity="0.5" />
        <ellipse cx={x} cy={y - 150.0} rx="96" ry="14" fill="#3a332a" stroke={INK} stroke-width="2.5" />
        <ellipse cx={x} cy={y - 150.0} rx="84" ry="9" fill="#8a7a58" />
        <path d={format!("M{} {} q30 -8 52 4", n(x - 50.0), n(y - 152.0))} stroke="#b7a57e" stroke-width="2" fill="none" />
    </g>)
}

fn soup(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(4) - 1.3;
    let shuffle = 50.0 * ease_in_out(progress(t, start, 7.0));
    let cough_at = a.beat(4) + 2.6;
    let queue: Vec<Svgr> = (0..6)
        .map(|i| {
            let kind = if i % 2 == 0 { Kind::Boy } else { Kind::Girl };
            let x = 860.0 - i as f32 * 120.0 + shuffle - (i as f32 * 0.7 + t * 0.6).sin() * 4.0;
            let walking = i > 0 && (t - start) < 7.0;
            let scale = [2.3, 2.15, 2.4, 2.05, 2.35, 2.2][i];
            let mut fig = Figure::new(kind, x, 690.0, scale).time(t).seed(i as u32 + 21).arm(0.32);
            if walking {
                fig = fig.walk(t * 3.0 + i as f32);
            }
            // a bowl held out in front
            let bowl = format!("M{} {} a10 7 0 0 0 20 0 Z", n(x + 18.0 * scale), n(690.0 - 37.5 * scale));
            svgr!(<g>
                {fig.draw()}
                <path d={bowl} fill="#c9bea4" stroke={INK} stroke-width="1.2" />
            </g>)
        })
        .collect();
    // the coughing child, third in line
    let cough_x = 860.0 - 2.0 * 120.0 + shuffle + 30.0;
    let puffs: Vec<Svgr> = (0..3)
        .map(|k| {
            let age = t - cough_at - k as f32 * 0.35;
            if !(0.0..1.6).contains(&age) {
                return Svgr::default();
            }
            let o = (1.0 - age / 1.6) * 0.75;
            svgr!(<circle cx={cough_x + age * 40.0} cy={690.0 - 140.0 - age * 22.0} r={6.0 + age * 14.0} fill="#ebe5d6" opacity={o} />)
        })
        .collect();
    svgr!(<g>
        {sky("sky-smog", 0.25)}
        {cloud(300.0 + t * 2.0, 110.0, 1.4, "#9d937d", 0.5)}
        <path d="M1180 760 C1290 600 1420 300 1640 90 L1700 90 L1700 860 Z" fill="#1d1914" />
        <path d="M1180 760 C1290 600 1420 300 1640 90 L1700 90 L1700 860 Z" fill="url(#hatch-3)" opacity="0.5" />
        {cells_close(77, 70, 1240.0, 1700.0, |x| 2489.0 - 1.457 * x, 240.0, 0.8)}
        <path d="M-40 640 C400 628 800 650 1700 640 L1700 860 L-40 860 Z" fill="#5a5142" />
        <path d="M-40 640 C400 628 800 650 1700 640 L1700 860 L-40 860 Z" fill="url(#hatch-2)" opacity="0.45" />
        {Figure::new(Kind::Bonnet, 1068.0, 676.0, 2.7).flip(true).time(t).arm(0.5 + 0.15 * (t * 2.2).sin()).seed(4).draw()}
        <g transform="translate(1068 676) scale(-2.7 2.7)">
            <path d={format!("M{} {} L{} {}", 20.0, -55.0 - 6.0 * (t * 2.2).sin(), 34.0, -18.0)} stroke="#2a241c" stroke-width="2.2" stroke-linecap="round" />
        </g>
        {cauldron(1020.0, 700.0, t)}
        {queue}
        {puffs}
        <path d="M-40 760 Q400 748 900 768 T1700 760" stroke="#3b3329" stroke-width="2" fill="none" opacity="0.6" />
    </g>)
}

/// Selenium, sitting with her knees drawn up, head lifted to sing. Faces right.
fn seated_girl(x: f32, y: f32, s: f32, t: f32) -> Svgr<'static> {
    let lift = -8.0 + noise(t * 0.7, 3) * 3.0;
    let breath = 1.0 + 0.012 * (t * 2.2).sin();
    svgr!(<g transform={format!("translate({} {}) scale({} {})", n(x), n(y), s, s * breath)} fill={INK}>
        <path d={blob(&[(-15.0, 0.0), (-13.0, -13.0), (-2.0, -20.0), (14.0, -21.0), (25.0, -14.0), (27.0, -3.0), (20.0, 1.0)])} />
        <ellipse cx="25" cy="-1" rx="4.5" ry="2" />
        <path d={blob(&[(-8.0, -15.0), (-7.0, -35.0), (1.0, -40.0), (8.0, -35.0), (9.0, -19.0)])} />
        <path d={blob(&[(4.0, -35.0), (12.0, -29.0), (17.0, -22.0), (14.0, -19.0), (8.0, -25.0)])} />
        <g transform={format!("rotate({} 2 -38)", n(lift - 6.0))}>
            <path d={blob(&[(-7.0, -34.0), (0.0, -38.0), (8.0, -35.0), (10.0, -30.0), (-9.0, -29.0)])} />
            <circle cx="3" cy="-45" r="6" />
            <path d="M8 -47.5 L11.2 -45 L8.4 -44 Z" />
            <path d="M8.6 -42.6 L10.6 -41.6 L8.2 -40.6 Z" />
            <path d="M5 -39.5 C7 -38.5 8 -39.5 9 -40.5 L8 -42 Z" />
            <path d={blob(&[(-1.5, -53.0), (5.5, -52.0), (7.5, -47.0), (4.0, -45.0), (1.0, -40.0), (-2.0, -35.0), (-9.5, -33.0), (-8.0, -46.0)])} />
            <path d="M-9 -34 C-12 -30 -13 -26 -11 -22" stroke={INK} stroke-width="2.4" fill="none" />
        </g>
    </g>)
}

/// Tally, hugging his knees, looking up at her. Faces right.
fn seated_boy(x: f32, y: f32, s: f32, t: f32) -> Svgr<'static> {
    let look = -14.0 + noise(t * 0.5, 9) * 3.0;
    svgr!(<g transform={place(x, y, s)} fill={INK}>
        <path d="M-6 0 L12 -17 L17 -15 L21 -1 L16 0 L13 -11 L2 0 Z" />
        <ellipse cx="20" cy="-1" rx="4.5" ry="2" />
        <path d={blob(&[(-9.0, -1.0), (-10.0, -24.0), (-5.0, -34.0), (4.0, -34.0), (8.0, -22.0), (6.0, -4.0)])} />
        <path d={blob(&[(2.0, -31.0), (11.0, -22.0), (15.0, -16.0), (12.0, -13.0), (5.0, -21.0)])} />
        <g transform={format!("rotate({} 0 -34)", n(look))}>
            <rect x="-2" y="-38" width="4.5" height="5" />
            <circle cx="1" cy="-43" r="7" />
            <path d="M-6.5 -44 C-7 -52 5.5 -55 9 -47.5 L15 -45.5 C12 -43.5 5.5 -44 -6.5 -43 Z" />
        </g>
    </g>)
}

/// An eighth note, drawn at (x, y), `s` scale.
fn note(x: f32, y: f32, s: f32, angle: f32, opacity: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) scale({}) rotate({})", n(x), n(y), s, n(angle))} opacity={opacity}>
        <ellipse cx="0" cy="0" rx="5.4" ry="3.8" transform="rotate(-22)" fill="#f3e6c6" stroke={INK} stroke-width="1.1" />
        <path d="M4.6 -1 V-26 C11 -22 14 -17 10.5 -9" stroke={INK} stroke-width="4" fill="none" stroke-linecap="round" />
        <path d="M4.6 -1 V-26 C11 -22 14 -17 10.5 -9" stroke="#f3e6c6" stroke-width="2" fill="none" stroke-linecap="round" />
    </g>)
}

const RIDGE: [(f32, f32); 9] = [(-80.0, 680.0), (200.0, 640.0), (480.0, 590.0), (700.0, 520.0), (840.0, 492.0), (1000.0, 520.0), (1200.0, 590.0), (1450.0, 640.0), (1700.0, 660.0)];

/// Height of the moonlit ridge at `x` (straight lines between its control points).
fn ridge_y(x: f32) -> f32 {
    for w in RIDGE.windows(2) {
        if x <= w[1].0 {
            return lerp(w[0].1, w[1].1, clamp01((x - w[0].0) / (w[1].0 - w[0].0)));
        }
    }
    RIDGE[RIDGE.len() - 1].1
}

fn moonrise(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(5) - 1.3;
    let rise = ease_out(progress(t, start, 13.5));
    let moon_y = lerp(640.0, 300.0, rise);
    let wake = ramp(t, cue(a, 5, 1) + 1.0, 3.0);
    let push = 1.0 + 0.1 * ease_in_out(progress(t, start, 14.0));
    let cam = camera(push, 840.0, 470.0);
    let dark = ramp(t, start, 10.0);
    // notes rising from her as she sings
    let notes: Vec<Svgr> = (0..7)
        .map(|i| {
            let life = 4.2;
            let age = (t - start - 1.0 + i as f32 * life / 7.0).rem_euclid(life);
            if t < start + 1.0 {
                return Svgr::default();
            }
            let u = age / life;
            let x = 862.0 + u * 160.0 + (age * 1.8 + i as f32).sin() * 14.0;
            let y = 340.0 - u * 230.0;
            let o = smooth(u * 5.0) * (1.0 - smooth((u - 0.6) * 2.5));
            note(x, y, 1.1 + 0.4 * (i % 3) as f32 * 0.3, (age * 1.5 + i as f32).sin() * 12.0, o)
        })
        .collect();
    // dead cells near her, flickering faintly as though waking
    let sleepers: Vec<Svgr> = [(760.0, 496.0, -20.0), (920.0, 500.0, 15.0), (700.0, 520.0, 35.0), (985.0, 520.0, -10.0), (880.0, 520.0, 70.0)]
        .iter()
        .enumerate()
        .map(|(i, (x, y, ang))| {
            let flick = (noise(t * 3.0 + i as f32 * 2.0, 17 + i as u32) * 0.5 + 0.5).powf(2.0);
            let glow = wake * flick;
            svgr!(<g transform={format!("translate({} {}) rotate({})", n(*x), n(*y), n(*ang))}>
                <circle cx="13" cy="0" r={44.0 * glow + 1.0} fill="url(#glow-blue)" opacity={glow} />
                <rect x="-14" y="-5.5" width="28" height="11" rx="2" fill="#3a342b" stroke={INK} stroke-width="1" />
                <rect x="14" y="-2.5" width="3.5" height="5" fill="#8c8576" />
                <circle cx="15.5" cy="0" r="1.6" fill="#e8fbff" opacity={glow} />
            </g>)
        })
        .collect();
    let ridge = curve(&RIDGE);
    let mound = format!("{ridge} L1700 900 L-80 900 Z");
    let mut nubs = String::new();
    let mut rng = Rng::new(88);
    for _ in 0..70 {
        let x = rng.range(-60.0, 1680.0);
        let y = ridge_y(x);
        let ang = rng.range(-50.0_f32, 50.0).to_radians();
        let len = rng.range(13.0, 22.0);
        let w = len * 0.42;
        let (sa, ca) = ang.sin_cos();
        let pts = [(x - ca * len / 2.0, y + 3.0 - sa * len / 2.0), (x + ca * len / 2.0, y + 3.0 + sa * len / 2.0)];
        let nx = -sa * w;
        let ny = ca * w;
        let _ = write!(nubs, "M{} {} L{} {} L{} {} L{} {} Z ", n(pts[0].0), n(pts[0].1), n(pts[1].0), n(pts[1].1), n(pts[1].0 - nx), n(pts[1].1 - ny), n(pts[0].0 - nx), n(pts[0].1 - ny));
    }
    svgr!(<g>
        {sky("sky-dusk", 0.22)}
        <g transform={cam}>
            <g opacity={dark}>{stars(52, 70, t, (0.0, 0.0, 1620.0, 300.0), "#f3ead2")}</g>
            {moon(858.0, moon_y, 138.0, 0.9)}
            {skyline(61, -60.0, 420.0, 640.0, 110.0, Era::Drowned, "#2a2530", LAMP, 0.5 * dark, t)}
            {skyline(62, 1250.0, 1700.0, 650.0, 100.0, Era::Old, "#2a2530", LAMP, 0.5 * dark, t)}
            <path d={mound.clone()} fill="#15120f" />
            <path d={mound} fill="url(#hatch-3)" opacity="0.4" />
            <path d={nubs} fill="#15120f" stroke="#0a0806" stroke-width="1" />
            {sleepers}
            {seated_girl(846.0, 496.0, 3.0, t)}
            {seated_boy(560.0, 568.0, 2.6, t)}
            {notes}
        </g>
    </g>)
}
