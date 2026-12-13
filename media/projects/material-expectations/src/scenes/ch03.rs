//! Chapter the Third: The Assayer.
//! Lime Street Wharf and Mr. Thrum's sign; the night the machines begin to dream;
//! Mr. Thrum polishing his spectacles.
use super::cut;
use crate::figures::{Figure, Kind, lantern};
use crate::lattice::{Lattice, Structure};
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;
use std::sync::LazyLock;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 3] = [
        (0.0, wharf),
        (a.beat(2) - 0.2, dreaming),
        (a.beat(4) - 0.2, bench),
    ];
    cut(a.t, &shots, 1.1, a)
}

static ROCK_SALT: LazyLock<Lattice> = LazyLock::new(|| Lattice::new(Structure::RockSalt, 2));
static PEROVSKITE: LazyLock<Lattice> = LazyLock::new(|| Lattice::new(Structure::Perovskite, 1));
static BCC: LazyLock<Lattice> = LazyLock::new(|| Lattice::new(Structure::Bcc, 2));

/// Appends a tiny lattice glyph (a cube in perspective) to `d`.
fn glyph_into(d: &mut String, x: f32, y: f32, s: f32, angle: f32) {
    let (sa, ca) = angle.sin_cos();
    let rot = |px: f32, py: f32| (x + (px * ca - py * sa) * s, y + (px * sa + py * ca) * s);
    let p = [rot(-1.0, -0.6), rot(0.0, -1.1), rot(1.0, -0.6), rot(1.0, 0.6), rot(0.0, 1.1), rot(-1.0, 0.6)];
    let o = rot(0.0, 0.0);
    let _ = write!(
        d,
        "M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z M{} {} L{} {} M{} {} L{} {} M{} {} L{} {} ",
        n(p[0].0), n(p[0].1), n(p[1].0), n(p[1].1), n(p[2].0), n(p[2].1), n(p[3].0), n(p[3].1), n(p[4].0), n(p[4].1), n(p[5].0), n(p[5].1),
        n(o.0), n(o.1), n(p[0].0), n(p[0].1), n(o.0), n(o.1), n(p[2].0), n(p[2].1), n(o.0), n(o.1), n(p[4].0), n(p[4].1)
    );
}

/// The sky of dreamed crystals: `shown` of the glyphs (0..1), twinkling, in `area`.
fn dream_field(t: f32, shown: f32, area: (f32, f32, f32, f32), count: usize, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut buckets = [String::new(), String::new(), String::new(), String::new()];
    let mut warm = String::new();
    for i in 0..count {
        let x = area.0 + rng.f() * area.2;
        let y = area.1 + rng.f().powf(1.3) * area.3;
        let size = rng.range(3.0, 7.5);
        let spin = rng.range(-0.4, 0.4);
        let birth = rng.f().powf(1.6);
        let is_warm = rng.f() > 0.88;
        if birth > shown {
            continue;
        }
        let age = clamp01((shown - birth) * 12.0);
        let tw = 0.5 + 0.5 * noise(t * (0.7 + (i % 7) as f32 * 0.15), i as u32 + 101);
        let level = ((tw * age) * 3.99) as usize;
        let target = if is_warm { &mut warm } else { &mut buckets[level.min(3)] };
        glyph_into(target, x, y, size * (0.6 + 0.4 * age), t * spin + i as f32);
    }
    svgr!(<g fill="none" stroke-width="1.1">
        <path d={buckets[0].clone()} stroke={CRYSTAL} opacity="0.25" />
        <path d={buckets[1].clone()} stroke={CRYSTAL} opacity="0.45" />
        <path d={buckets[2].clone()} stroke={CRYSTAL} opacity="0.7" />
        <path d={buckets[3].clone()} stroke="#e8fbff" opacity="0.95" />
        <path d={warm} stroke={LAMP} opacity="0.7" />
    </g>)
}

/// A moored barge with a cabin and a furled sail; (x, y) is the bow at the waterline.
fn barge(x: f32, y: f32, t: f32) -> Svgr<'static> {
    let bob = (t * 0.9).sin() * 2.0;
    let roll = (t * 0.7).sin() * 0.6;
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y + bob), n(roll))}>
        <path d="M0 0 L380 0 L400 -34 L-14 -30 Z" fill="#2a2018" stroke={INK} stroke-width="2" />
        <path d="M0 0 L380 0 L400 -34 L-14 -30 Z" fill="url(#hatch-2)" opacity="0.5" />
        <path d="M-10 -24 H392" stroke="#6b5338" stroke-width="2" />
        <rect x="250" y="-74" width="110" height="42" fill="#3a2b1e" stroke={INK} stroke-width="2" />
        <rect x="266" y="-64" width="22" height="16" fill={LAMP} opacity="0.85" />
        <rect x="300" y="-64" width="22" height="16" fill="#1a1410" />
        <path d="M150 -30 V-250 M150 -236 L60 -40 M150 -236 L330 -40" stroke={INK} stroke-width="3" />
        <path d="M150 -200 C138 -160 136 -100 150 -60 C162 -100 164 -160 150 -200 Z" fill="#7a5a3c" stroke={INK} stroke-width="1.5" />
        {lantern(380.0, -98.0, 0.9, 0.5 + 0.5 * noise(t * 5.0, 12))}
    </g>)
}

fn wharf(t: f32, a: &Art) -> Svgr<'static> {
    let walk_end = a.beat(0) + 7.5;
    let walking = t < walk_end;
    let w = ease_in_out(progress(t, 4.0, walk_end - 4.0));
    let lead_x = lerp(-60.0, 540.0, w);
    let push = 1.0 + 0.4 * ease_in_out(progress(t, a.beat(1) - 0.3, 6.2));
    let cam = camera(push, 700.0, 430.0);
    let sway = (t * 0.8).sin() * 1.4;
    let flicker = 0.5 + 0.5 * noise(t * 6.0, 2);
    let mut guide = Figure::new(Kind::Bowler, lead_x, 700.0, 2.3).time(t).seed(7).arm(0.1);
    let mut boy = Figure::new(Kind::Boy, lead_x - 96.0, 704.0, 2.25).time(t).seed(8).arm(0.25);
    if walking {
        guide = guide.walk(t * 5.2);
        boy = boy.walk(t * 5.6 + 1.0);
    }
    // a small bundle in Tally's hand
    let bundle_x = lead_x - 96.0 + 9.5 * 2.25 + 8.0;
    let crooked = |dx: f32, y: f32| dx + (600.0 - y) * 0.022;
    let shop = format!(
        "M{} 600 L{} 600 L{} 168 L{} 92 L{} 168 Z",
        n(crooked(760.0, 600.0)),
        n(crooked(1092.0, 600.0)),
        n(crooked(1092.0, 168.0)),
        n(crooked(926.0, 92.0)),
        n(crooked(760.0, 168.0))
    );
    let mut panes = String::new();
    for i in 0..7 {
        let x = 786.0 + i as f32 * 21.0;
        let _ = write!(panes, "M{} 446 V586 ", n(x));
    }
    for j in 0..5 {
        let y = 452.0 + j as f32 * 30.0;
        let _ = write!(panes, "M776 {} H930 ", n(y));
    }
    let jars: Vec<Svgr> = [(790.0, "#7aa6b8"), (820.0, "#b38a4e"), (850.0, "#8aa86a"), (880.0, "#9b7fb0"), (906.0, "#c9c2b4")]
        .iter()
        .enumerate()
        .map(|(i, (x, c))| {
            let h = 30.0 + (i % 3) as f32 * 9.0;
            svgr!(<g>
                <rect x={*x} y={566.0 - h} width="18" height={h} rx="3" fill={(*c).to_owned()} stroke={INK} stroke-width="1" opacity="0.9" />
                <rect x={x + 3.0} y={566.0 - h - 6.0} width="12" height="7" fill="#5a4330" stroke={INK} stroke-width="0.8" />
                <rect x={x + 3.0} y={566.0 - h * 0.6} width="12" height="9" fill={PAPER} opacity="0.85" />
            </g>)
        })
        .collect();
    let mut cobbles = String::new();
    let mut rng = Rng::new(303);
    for row in 0..9 {
        let y = 616.0 + row as f32 * 20.0 + row as f32 * row as f32 * 0.6;
        let mut x = -30.0 + rng.f() * 20.0;
        while x < 1660.0 {
            let w = 26.0 + rng.f() * 18.0 + row as f32 * 2.0;
            let _ = write!(cobbles, "M{} {} a{} {} 0 1 0 {} 0 a{} {} 0 1 0 -{} 0 ", n(x), n(y), n(w / 2.0), n(5.0 + row as f32 * 0.4), n(w), n(w / 2.0), n(5.0 + row as f32 * 0.4), n(w));
            x += w + 5.0;
        }
    }
    svgr!(<g>
        {sky("sky-dusk", 0.24)}
        <g transform={cam}>
            {stars(33, 26, t, (0.0, 0.0, 1620.0, 160.0), "#f3ead2")}
            {skyline(71, -60.0, 560.0, 432.0, 120.0, Era::Old, "#3b3544", LAMP, 0.3, t)}
            {water(430.0, t, "water-night", "#6d6f7e", &[(140.0, LAMP), (420.0, "#c9a86a")])}
            {barge(40.0, 548.0, t)}
            <path d="M-40 596 H1700 V612 H-40 Z" fill="#6a6157" stroke={INK} stroke-width="2" />
            <path d="M-40 612 H1700 V860 H-40 Z" fill="#4d443a" />
            <path d={cobbles} fill="#5d5347" stroke={INK} stroke-width="0.9" />
            <path d="M-40 612 H1700 V860 H-40 Z" fill="url(#hatch-1)" opacity="0.3" />
            <rect x="520" y="80" width="244" height="520" fill="#4a3124" stroke={INK} stroke-width="2" />
            <rect x="520" y="80" width="244" height="520" fill="url(#bricks)" opacity="0.3" />
            <rect x="520" y="80" width="244" height="520" fill="url(#hatch-2)" opacity="0.45" />
            <rect x="568" y="150" width="150" height="100" fill="#1a1512" stroke={INK} stroke-width="2" />
            <path d="M643 150 V250" stroke={INK} stroke-width="2" />
            <rect x="568" y="480" width="150" height="120" fill="#2a1f17" stroke={INK} stroke-width="2" />
            <path d="M520 84 H470 M480 84 V120" stroke={INK} stroke-width="5" />
            <path d={format!("M480 120 L{} 180", n(480.0 + sway * 3.0))} stroke={INK} stroke-width="1.5" />
            <path d={format!("M{} 180 q-6 8 0 12", n(480.0 + sway * 3.0))} stroke={INK} stroke-width="2" fill="none" />
            <path d={shop.clone()} fill="#3a2a20" stroke={INK} stroke-width="2.5" />
            <path d={shop} fill="url(#hatch-1)" opacity="0.45" />
            <rect x={crooked(890.0, 120.0)} y="70" width="34" height="70" fill="#2e221a" stroke={INK} stroke-width="2" />
            {smoke(crooked(906.0, 70.0), 68.0, t, 5, 0.7, "#6b6470", 0.35)}
            <rect x={crooked(880.0, 220.0)} y="196" width="70" height="66" fill="#1a1512" stroke={INK} stroke-width="2" />
            <rect x={crooked(790.0, 330.0)} y="300" width="92" height="88" fill={LAMP} opacity={0.6 + 0.15 * flicker} stroke={INK} stroke-width="2" />
            <circle cx={crooked(836.0, 344.0)} cy="344" r="90" fill="url(#glow-lamp)" opacity="0.4" />
            <rect x={crooked(960.0, 330.0)} y="300" width="92" height="88" fill="#1a1512" stroke={INK} stroke-width="2" />
            <rect x="764" y="398" width="330" height="34" fill="#1f2a22" stroke={INK} stroke-width="2" />
            <rect x="770" y="403" width="318" height="24" fill="none" stroke={GOLD_DEEP} stroke-width="0.8" opacity="0.5" />
            <text x="929" y="421" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="18" fill={GOLD} opacity="0.66">"We Weigh What the Machines Dream"</text>
            <path d="M770 444 Q853 426 936 444 V590 H770 Z" fill={LAMP} opacity={0.82 + 0.1 * flicker} />
            {jars}
            <path d={panes} stroke={INK} stroke-width="1.6" />
            <path d="M770 444 Q853 426 936 444 V590 H770 Z" fill="none" stroke={INK} stroke-width="3" />
            <path d="M762 590 H944 V600 H762 Z" fill="#2a1f17" stroke={INK} stroke-width="1.5" />
            <path d="M962 600 V470 A43 43 0 0 1 1048 470 V600 Z" fill="#203a2c" stroke={INK} stroke-width="2.5" />
            <path d="M962 470 A43 43 0 0 1 1048 470 Z" fill={LAMP} opacity="0.85" />
            <path d="M1005 470 L1005 428 M1005 470 L975 440 M1005 470 L1035 440" stroke={INK} stroke-width="1.5" />
            <circle cx="1036" cy="540" r="3.5" fill={GOLD} />
            <path d="M1050 452 H1072 V462" stroke={INK} stroke-width="3" fill="none" />
            {lantern(1072.0, 476.0, 0.85, flicker)}
            {Figure::new(Kind::OldMan, 1018.0, 602.0, 1.78).flip(true).time(t).seed(3).arm(0.22 * ramp(t, a.beat(0) + 6.5, 1.2)).draw()}
            <rect x="1092" y="60" width="340" height="540" fill="#40291d" stroke={INK} stroke-width="2" />
            <rect x="1092" y="60" width="340" height="540" fill="url(#bricks)" opacity="0.3" />
            <rect x="1092" y="60" width="340" height="540" fill="url(#hatch-2)" opacity="0.5" />
            <rect x="1150" y="120" width="90" height="90" fill="#1a1512" stroke={INK} stroke-width="2" />
            <rect x="1290" y="120" width="90" height="90" fill="#1a1512" stroke={INK} stroke-width="2" />
            <rect x="1150" y="300" width="90" height="90" fill="#1a1512" stroke={INK} stroke-width="2" />
            <rect x="1290" y="300" width="90" height="90" fill={LAMP} opacity="0.5" stroke={INK} stroke-width="2" />
            <rect x="1170" y="460" width="190" height="140" fill="#2a1f17" stroke={INK} stroke-width="2" />
            <text x="1262" y="100" text-anchor="middle" font-family={SERIF_SC} font-size="18" letter-spacing="3" fill="#c9b892" opacity="0.6">"Bonded Stores"</text>
            <rect x="1432" y="210" width="260" height="390" fill="#3a2a22" stroke={INK} stroke-width="2" />
            <rect x="1432" y="210" width="260" height="390" fill="url(#hatch-2)" opacity="0.5" />
            <path d="M1186 600 V470" stroke={INK} stroke-width="5" />
            <circle cx="1186" cy="462" r="50" fill="url(#glow-white)" opacity={0.3 + 0.1 * flicker} />
            <rect x="1176" y="450" width="20" height="16" fill="#e9f4ff" stroke={INK} stroke-width="2" />
            <g transform={format!("rotate({} 650 300)", n(sway))}>
                <path d="M800 300 H500 M520 300 C510 290 512 280 522 282" stroke={INK} stroke-width="5" fill="none" />
                <path d="M540 300 L544 318 M760 300 L756 318" stroke={INK} stroke-width="2" />
                <rect x="520" y="318" width="260" height="84" fill="#1f2a22" stroke={GOLD_DEEP} stroke-width="3" />
                <rect x="528" y="326" width="244" height="68" fill="none" stroke={GOLD_DEEP} stroke-width="1" opacity="0.7" />
                <text x="650" y="360" text-anchor="middle" font-family={DISPLAY_SC} font-size="34" letter-spacing="4" fill="#e6c574">"A. Thrum"</text>
                <text x="650" y="384" text-anchor="middle" font-family={SERIF_SC} font-size="13.5" letter-spacing="2.2" fill="#d8b866">"Assayer of Predicted Matter"</text>
            </g>
            <path d="M590 596 h24 v-30 a12 6 0 0 0 -24 0 Z" fill="#2a2420" stroke={INK} stroke-width="2" />
            <path d="M602 572 C560 590 520 600 440 566" stroke="#5a4a35" stroke-width="2" fill="none" />
            <ellipse cx="1120" cy="640" rx="26" ry="36" fill="#5a4330" stroke={INK} stroke-width="2" />
            <path d="M1094 628 H1146 M1094 652 H1146" stroke={INK} stroke-width="1.5" />
            {boy.draw()}
            <path d={blob(&[(bundle_x - 8.0, 648.0), (bundle_x + 4.0, 640.0), (bundle_x + 12.0, 650.0), (bundle_x + 6.0, 662.0), (bundle_x - 6.0, 660.0)])} fill="#d8ccb0" stroke={INK} stroke-width="1.2" />
            {guide.draw()}
        </g>
    </g>)
}

/// Long low halls on the horizon, light running along their sides.
fn data_halls(t: f32, y: f32) -> Svgr<'static> {
    let halls: [(f32, f32); 4] = [(40.0, 300.0), (420.0, 360.0), (860.0, 280.0), (1210.0, 380.0)];
    let mut bodies = String::new();
    let mut rails = String::new();
    let mut pulses = String::new();
    for (i, (x, w)) in halls.iter().enumerate() {
        let _ = write!(bodies, "M{} {} h{} v-38 h-{} Z ", n(*x), n(y), n(*w), n(*w));
        let mut vx = x + 24.0;
        while vx < x + w - 30.0 {
            let _ = write!(bodies, "M{} {} h14 v-10 h-14 Z ", n(vx), n(y - 38.0));
            vx += 58.0;
        }
        for row in 0..3 {
            let ry = y - 9.0 - row as f32 * 9.0;
            let _ = write!(rails, "M{} {} h{} ", n(x + 6.0), n(ry), n(w - 12.0));
            let speed = 70.0 + row as f32 * 25.0 + i as f32 * 10.0;
            let px = x + 6.0 + (t * speed + i as f32 * 90.0 + row as f32 * 40.0).rem_euclid(w - 40.0);
            let _ = write!(pulses, "M{} {} h28 ", n(px), n(ry));
        }
    }
    svgr!(<g>
        <path d={bodies} fill="#101820" stroke="#05080b" stroke-width="1.5" />
        <path d={rails} stroke="#2f6f8a" stroke-width="2" opacity="0.8" />
        <path d={pulses} stroke="#bff0ff" stroke-width="3" stroke-linecap="round" />
    </g>)
}

/// Glyphs rising from the halls like sparks from a chimney.
fn sparks(t: f32, strength: f32, y0: f32) -> Svgr<'static> {
    let mut d = String::new();
    let mut rng = Rng::new(909);
    for i in 0..46 {
        let x0 = rng.range(60.0, 1560.0);
        let period = rng.range(5.0, 9.0);
        let phase = rng.f() * period;
        let age = (t + phase).rem_euclid(period) / period;
        if (i as f32) / 46.0 > strength {
            continue;
        }
        let x = x0 + (age * 4.0 + i as f32).sin() * 18.0 + age * 40.0;
        let y = y0 - age * 340.0;
        let s = 3.5 + 3.0 * (1.0 - age);
        if age < 0.95 {
            glyph_into(&mut d, x, y, s, t * 1.5 + i as f32);
        }
    }
    svgr!(<path d={d} stroke="#d4f6ff" stroke-width="1.2" fill="none" opacity="0.85" />)
}

fn dreaming(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(2) - 1.3;
    let b3 = a.beat(3);
    let shown = 0.06 + 0.3 * ease_in_out(progress(t, start + 1.0, b3 - start - 1.0)) + 0.64 * ease_in(progress(t, b3, a.beat_end(3) - b3 + 1.0));
    let tilt = 50.0 * ease_in_out(progress(t, start, a.beat(4) - start));
    let big = |k: usize| ramp(t, b3 + 1.0 + k as f32 * 2.4, 2.0);
    svgr!(<g>
        {sky("sky-night", 0.25)}
        <g transform={format!("translate(0 {})", n(tilt))}>
            {stars(44, 60, t, (0.0, -60.0, 1620.0, 420.0), "#cfd8e6")}
            {dream_field(t, shown, (20.0, -60.0, 1580.0, 470.0), 430, 2061)}
            <g opacity={big(0)}>{ROCK_SALT.draw(300.0, 150.0, 34.0, t * 0.22, 0.5 + 0.1 * (t * 0.3).sin(), &[CRYSTAL, "#f3ead2"], "#9fd7f0", 0.45, 1.0)}</g>
            <g opacity={big(1)}>{PEROVSKITE.draw(1270.0, 120.0, 70.0, -t * 0.18 + 1.0, 0.4, &[CRYSTAL, LAMP, "#f3ead2"], "#9fd7f0", 0.45, 1.0)}</g>
            <g opacity={big(2)}>{BCC.draw(820.0, 60.0, 30.0, t * 0.15 + 2.0, 0.65, &["#f3ead2", CRYSTAL], "#9fd7f0", 0.4, 1.0)}</g>
        </g>
        {sparks(t, ramp(t, start, 4.0) * 0.4 + 0.6 * ramp(t, b3, 6.0), 548.0)}
        <ellipse cx="810" cy="560" rx="900" ry="70" fill="url(#glow-blue)" opacity={0.25 + 0.2 * ramp(t, b3, 6.0)} />
        <path d="M-20 560 C300 552 600 556 900 554 C1200 552 1450 558 1640 556 L1640 606 L-20 606 Z" fill="#0b1016" />
        {data_halls(t, 566.0)}
        {water(600.0, t, "water-night", "#3b4c5e", &[(190.0, "#7fd8ff"), (1400.0, "#7fd8ff")])}
        {skyline(84, -60.0, 1700.0, 800.0, 230.0, Era::Old, "#0e1218", LAMP, 0.35, t)}
        {smoke(330.0, 600.0, t, 11, 0.8, "#2b3340", 0.4)}
        {smoke(1290.0, 620.0, t + 3.0, 12, 0.7, "#2b3340", 0.35)}
    </g>)
}

/// Mr. Thrum at his bench, seen close, polishing his spectacles. Faces left; (x, y) is
/// where his coat meets the bench.
fn thrum_bust(x: f32, y: f32, s: f32, t: f32) -> Svgr<'static> {
    let polish = t * 4.2;
    let (cx, cy) = (-104.0 + polish.cos() * 7.0, -44.0 + polish.sin() * 4.0);
    let nod = noise(t * 0.4, 5) * 2.0;
    svgr!(<g transform={place(x, y, s)}>
        <path d={blob(&[(-58.0, 6.0), (-58.0, -52.0), (-42.0, -94.0), (-14.0, -114.0), (22.0, -110.0), (48.0, -82.0), (56.0, -30.0), (54.0, 6.0)])} fill={INK} />
        <path d={blob(&[(-46.0, -94.0), (-70.0, -70.0), (-96.0, -48.0), (-104.0, -36.0), (-92.0, -30.0), (-66.0, -46.0), (-40.0, -70.0)])} fill={INK} />
        <path d={blob(&[(22.0, -96.0), (-10.0, -70.0), (-60.0, -44.0), (-92.0, -34.0), (-86.0, -24.0), (-44.0, -30.0), (2.0, -54.0)])} fill={INK} />
        <path d="M-36 -112 L-24 -96 L-14 -112 Z" fill="#d9d2c3" />
        <path d="M-12 -98 C-4 -88 2 -76 6 -66" stroke={GOLD} stroke-width="1.6" fill="none" />
        <g transform={format!("rotate({} -30 -118)", n(nod))}>
            <path d="M-30 -116 L-16 -116 L-14 -128 L-34 -128 Z" fill={INK} />
            <circle cx="-30" cy="-146" r="23" fill={INK} />
            <path d="M-52 -152 C-59 -150 -60 -143 -54 -139 Z" fill={INK} />
            <path d="M-50 -132 C-48 -122 -40 -116 -30 -118 L-34 -130 Z" fill={INK} />
            <path d="M-52 -134 C-48 -120 -36 -114 -26 -118 C-36 -122 -44 -128 -46 -136 Z" fill="#d9d2c3" opacity="0.85" />
            <path d="M-10 -150 C-6 -147 -5 -142 -7 -138 M-12 -156 C-7 -158 -3 -156 -1 -152 M-9 -144 C-5 -142 -3 -138 -4 -134" stroke="#d9d2c3" stroke-width="2" fill="none" stroke-linecap="round" />
            <path d="M-49 -156 C-46 -159 -42 -160 -38 -159" stroke="#d9d2c3" stroke-width="2.2" fill="none" />
        </g>
        <g transform="translate(-112 -40)">
            <circle cx="-10" cy="0" r="9" fill="#cfe3ea" fill-opacity="0.25" stroke={GOLD} stroke-width="2.2" />
            <circle cx="12" cy="0" r="9" fill="#cfe3ea" fill-opacity="0.25" stroke={GOLD} stroke-width="2.2" />
            <path d="M-1 -1 Q1 -4 3 -1 M-19 0 L-30 -6 M21 0 L32 -6" stroke={GOLD} stroke-width="1.6" fill="none" />
            <path d="M-14 -4 L-8 -6" stroke="#ffffff" stroke-width="1.4" opacity="0.8" />
        </g>
        <path d={blob(&[(cx - 6.0, cy - 16.0), (cx + 8.0, cy - 12.0), (cx + 12.0, cy + 2.0), (cx + 4.0, cy + 12.0), (cx - 9.0, cy + 8.0), (cx - 11.0, cy - 4.0)])} fill="#e6dcc6" stroke={INK} stroke-width="1" />
        <path d={format!("M{} {} q6 4 10 12 M{} {} q4 -2 8 2", n(cx - 4.0), n(cy - 8.0), n(cx - 6.0), n(cy + 4.0))} stroke="#8c816c" stroke-width="1" fill="none" />
    </g>)
}

fn bench(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(4) - 1.3;
    let flicker = 0.85 + 0.15 * noise(t * 5.0, 7);
    let push = 1.0 + 0.06 * ease_in_out(progress(t, start, 12.0));
    let cam = camera(push, 1060.0, 420.0);
    let jar_colors = ["#7aa6b8", "#b38a4e", "#8aa86a", "#9b7fb0", "#c9c2b4", "#a65d4e"];
    let mut jars = Vec::new();
    let mut rng = Rng::new(17);
    for shelf in 0..3 {
        let y = 196.0 + shelf as f32 * 130.0;
        let mut x = 70.0;
        while x < 560.0 {
            let w = rng.range(26.0, 44.0);
            let h = rng.range(48.0, 96.0);
            let c = *rng.pick(&jar_colors);
            let flask = rng.f() > 0.7;
            jars.push(if flask {
                svgr!(<g>
                    <path d={format!("M{} {} v-{} h-{} v{} l-{} {} h{} Z", n(x + w * 0.62), n(y), n(h * 0.2), n(w * 0.24), n(h * 0.2), n(w * 0.38), n(-h * 0.01), n(w))} fill={c.to_owned()} stroke={INK} stroke-width="1.3" opacity="0.92" />
                    <path d={format!("M{} {} q{} -{} 0 -{} h{} q-{} {} 0 {} Z", n(x), n(y), n(-w * 0.1), n(h * 0.3), n(h * 0.55), n(w), n(w * 0.1), n(h * 0.25), n(h * 0.55))} fill={c.to_owned()} stroke={INK} stroke-width="1.3" opacity="0.92" />
                </g>)
            } else {
                svgr!(<g>
                    <rect x={x} y={y - h} width={w} height={h} rx="4" fill={c.to_owned()} stroke={INK} stroke-width="1.3" opacity="0.92" />
                    <rect x={x + w * 0.15} y={y - h - 9.0} width={w * 0.7} height="10" fill="#4a3526" stroke={INK} stroke-width="1" />
                    <rect x={x + w * 0.15} y={y - h * 0.62} width={w * 0.7} height="16" fill={PAPER} opacity="0.85" />
                    <path d={format!("M{} {} v{}", n(x + w * 0.22), n(y - h + 6.0), n(h - 14.0))} stroke="#ffffff" stroke-width="2" opacity="0.35" />
                </g>)
            });
            x += w + rng.range(6.0, 18.0);
        }
    }
    let motes: Vec<Svgr> = (0..22)
        .map(|i| {
            let mut r = Rng::new(500 + i as u64);
            let x = 860.0 + r.range(-160.0, 240.0) + (t * 0.3 + i as f32).sin() * 20.0;
            let y = 160.0 + (r.range(0.0, 360.0) - t * r.range(4.0, 10.0)).rem_euclid(360.0);
            svgr!(<circle cx={x} cy={y} r={r.range(1.0, 2.4)} fill="#ffe8b8" opacity={0.35 + 0.35 * noise(t + i as f32, 3).abs()} />)
        })
        .collect();
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2c2118" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.45" />
        <g transform={cam}>
            <path d="M-10 120 H1640 M-10 520 H1640" stroke="#1a130d" stroke-width="3" />
            <rect x="1110" y="80" width="420" height="380" fill="#0f141b" />
            {dream_field(t + 40.0, 1.0, (1110.0, 80.0, 420.0, 300.0), 90, 77)}
            {stars(46, 24, t, (1110.0, 80.0, 420.0, 300.0), "#cfd8e6")}
            {skyline(85, 1100.0, 1540.0, 462.0, 90.0, Era::Old, "#0a0d12", LAMP, 0.3, t)}
            <path d="M1110 80 H1530 V460 H1110 Z M1320 80 V460 M1110 270 H1530" fill="none" stroke="#1a130d" stroke-width="10" />
            <rect x="1096" y="456" width="448" height="18" fill="#3a2a1d" stroke={INK} stroke-width="2" />
            <circle cx="1010" cy="300" r={420.0 * flicker} fill="url(#glow-lamp)" opacity="0.62" />
            <circle cx="300" cy="360" r="330" fill="url(#glow-lamp)" opacity="0.28" />
            <path d="M60 200 H570 M60 330 H570 M60 460 H570" stroke="#4a3526" stroke-width="9" />
            {jars}
            {thrum_bust(1150.0, 600.0, 2.05, t)}
            <path d="M600 600 H1640 V640 H600 Z" fill="#5a4330" stroke={INK} stroke-width="2.5" />
            <path d="M600 600 H1640 V640 H600 Z" fill="url(#hatch-1)" opacity="0.4" />
            <path d="M620 640 H1620 V820 H620 Z" fill="#3b2a1c" />
            <path d="M620 640 H1620 V820 H620 Z" fill="url(#hatch-3)" opacity="0.4" />
            <g transform="translate(720 600)">
                <path d="M0 0 H80 M40 0 V-96 M-14 -86 H94" stroke="#b08d3c" stroke-width="4" fill="none" />
                <path d="M-14 -86 L-24 -50 M-14 -86 L-4 -50 M94 -86 L84 -50 M94 -86 L104 -50" stroke="#b08d3c" stroke-width="1.4" />
                <path d="M-30 -50 Q-14 -40 2 -50 Z M78 -50 Q94 -40 110 -50 Z" fill="#c99d44" stroke={INK} stroke-width="1.2" />
                <circle cx="40" cy="-98" r="5" fill="#c99d44" stroke={INK} stroke-width="1" />
            </g>
            <g transform="translate(850 600)">
                <rect x="0" y="-46" width="150" height="46" rx="4" fill="#5b2b22" stroke={INK} stroke-width="2" />
                <path d="M6 -40 H144 M6 -6 H144" stroke="#e7dcc0" stroke-width="2" opacity="0.6" />
                <text x="75" y="-18" text-anchor="middle" font-family={SERIF_SC} font-size="12" letter-spacing="2" fill="#e6c574">"The Ledger"</text>
            </g>
            <g transform="translate(1440 600)">
                <rect x="-18" y="-16" width="36" height="16" fill="#8a6a3a" stroke={INK} stroke-width="1.5" />
                <path d="M-12 -16 C-14 -40 -10 -56 -8 -64 H8 C10 -56 14 -40 12 -16 Z" fill="#fff1c9" fill-opacity="0.55" stroke={INK} stroke-width="1.5" />
                <path d={format!("M0 -26 q-5 -10 0 -{} q5 10 0 {}", n(22.0 + 4.0 * flicker), n(22.0 + 4.0 * flicker))} fill={LAMP} />
                <circle cx="0" cy="-36" r="70" fill="url(#glow-lamp)" opacity={0.7 * flicker} />
            </g>
            {motes}
            <circle cx="380" cy="520" r="260" fill="url(#glow-lamp)" opacity="0.25" />
            {Figure::new(Kind::Boy, 400.0, 790.0, 3.3).time(t).seed(6).arm(0.05).draw()}
        </g>
    </g>)
}
