//! Chapter the Last: The Green Line.
//! The repainted sign; apprentices who choose their own names; Selenium on a sea wall that
//! heals; the flame test and its single line of green; the scale that weighs the dreams;
//! and Tally at the door, under the green line.
use super::ch08::cue;
use super::cut;
use crate::book;
use crate::figures::{Figure, Kind};
use crate::lattice::{Lattice, Structure, glyph};
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 7] = [
        (0.0, shop),
        (a.beat(1) - 0.3, workshop),
        (a.beat(2) - 0.3, sea_wall),
        (a.beat(3) - 0.3, flame),
        (cue(a, 3, 1) - 0.2, spectroscope),
        (a.beat(4) - 0.3, scale),
        (a.beat(5) - 0.4, door),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// Window boxes of flowers, `w` wide, standing on (x, y).
fn window_box(x: f32, y: f32, w: f32, t: f32, seed: u64) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut leaves = String::new();
    let mut blooms: Vec<(f32, f32, &str)> = Vec::new();
    let mut i = 0.0;
    while i < w {
        let sway = (t * 1.5 + x * 0.01 + i * 0.1).sin() * 1.5;
        let _ = write!(leaves, "M{} {} q{} -14 {} -24 ", n(x + i + 4.0), n(y), n(sway), n(sway * 2.0));
        if rng.f() > 0.35 {
            blooms.push((x + i + 4.0 + sway * 2.0, y - 24.0 - rng.f() * 6.0, *rng.pick(&["#d8453a", "#f0b42e", "#e98aa8", "#f4efe4"])));
        }
        i += 7.0;
    }
    let flowers: Vec<Svgr> = blooms
        .iter()
        .map(|(bx, by, c)| svgr!(<circle cx={*bx} cy={*by} r="4.6" fill={(*c).to_owned()} stroke={INK} stroke-width="0.8" />))
        .collect();
    svgr!(<g>
        <path d={leaves} stroke={LEAF} stroke-width="2.4" fill="none" />
        {flowers}
        <rect x={x - 4.0} y={y - 4.0} width={w + 8.0} height="20" fill="#6b4a2e" stroke={INK} stroke-width="1.6" />
    </g>)
}

/// The shop on Lime Street Wharf, its sign repainted; `dusk` 0 is noon, 1 is evening.
fn shop_front(t: f32, dusk: f32) -> Svgr<'static> {
    let wall = mix("#b08a62", "#7a5a44", dusk);
    let lamp = 0.25 + 0.75 * dusk;
    let mut jars = Vec::new();
    let mut rng = Rng::new(88);
    for row in 0..2 {
        let y = 590.0 + row as f32 * 62.0;
        let mut x = 626.0;
        while x < 870.0 {
            let w = rng.range(22.0, 34.0);
            let h = rng.range(30.0, 48.0);
            let tint = *rng.pick(&[CRYSTAL, "#9be38a", "#f0c860", "#e98aa8", "#b9a4f0"]);
            jars.push(svgr!(<g>
                <rect x={x} y={y - h} width={w} height={h} rx="4" fill={tint.to_owned()} opacity="0.85" stroke={INK} stroke-width="1.4" />
                <rect x={x + 3.0} y={y - h - 6.0} width={w - 6.0} height="7" fill="#5a3f28" stroke={INK} stroke-width="1" />
                <rect x={x + 4.0} y={y - h + 6.0} width="3" height={h - 12.0} fill="#ffffff" opacity="0.5" />
            </g>));
            x += w + 9.0;
        }
    }
    let glint = (t * 0.22).rem_euclid(1.0);
    let glint_x = 740.0 + glint * 620.0;
    svgr!(<g>
        <rect x="140" y="140" width="420" height="700" fill="#8a5a44" stroke={INK} stroke-width="2" />
        <rect x="140" y="140" width="420" height="700" fill="url(#bricks)" opacity="0.3" />
        <rect x="1060" y="180" width="430" height="660" fill="#7d6a52" stroke={INK} stroke-width="2" />
        <rect x="1060" y="180" width="430" height="660" fill="url(#bricks)" opacity="0.3" />
        <path d="M190 220 h80 v110 h-80 Z M330 220 h80 v110 h-80 Z M190 400 h80 v110 h-80 Z M330 400 h80 v110 h-80 Z M1110 250 h80 v110 h-80 Z M1260 250 h80 v110 h-80 Z M1110 430 h80 v110 h-80 Z M1260 430 h80 v110 h-80 Z" fill={mix("#a9c4d0", "#e8b86a", dusk)} stroke={INK} stroke-width="2" />
        <path d="M560 840 V150 L810 60 L1060 150 V840 Z" fill={wall.clone()} stroke={INK} stroke-width="2.5" />
        <path d="M560 840 V150 L810 60 L1060 150 V840 Z" fill="url(#bricks)" opacity="0.22" />
        <rect x="900" y="40" width="34" height="70" fill="#6b4a32" stroke={INK} stroke-width="2" />
        {smoke(917.0, 38.0, t, 7, 0.4, "#9a9488", 0.25)}
        <path d="M620 170 h110 v120 h-110 Z M890 170 h110 v120 h-110 Z M620 320 h110 v40 h-110 Z" fill={mix("#a9c4d0", "#f2c77a", dusk)} stroke={INK} stroke-width="2.5" />
        <path d="M675 170 V290 M620 230 H730 M945 170 V290 M890 230 H1000" stroke={INK} stroke-width="2" />
        {window_box(620.0, 306.0, 110.0, t, 1)}
        {window_box(890.0, 306.0, 110.0, t, 2)}
        <rect x="586" y="392" width="448" height="70" rx="4" fill="#1f3a2c" stroke={INK} stroke-width="3" />
        <rect x="594" y="400" width="432" height="54" rx="2" fill="none" stroke="#b8913f" stroke-width="1.5" />
        <text x="810" y="438" text-anchor="middle" font-family={DISPLAY_SC} font-size="30" letter-spacing="3" fill="#b8913f">
            <tspan fill="#f6d06a">"Fenn & "</tspan>"Thrum · Assayers"
        </text>
        <clipPath id="ch10-sign"><rect x="586" y="392" width="448" height="70" rx="4" /></clipPath>
        <g clip-path="url(#ch10-sign)">
            <rect x={glint_x} y="380" width="40" height="100" fill="#ffffff" opacity="0.22" transform="skewX(-25)" />
        </g>
        <text x="810" y="482" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="20" fill="#d9b864">"We Weigh What the Machines Dream"</text>
        <rect x="600" y="500" width="290" height="200" fill="#1d2a2e" stroke={INK} stroke-width="3" />
        <rect x="600" y="500" width="290" height="200" fill={LAMP} opacity={0.1 + 0.35 * lamp} />
        {jars}
        <path d="M600 600 H890 M745 500 V700" stroke={INK} stroke-width="3" />
        <path d="M612 512 L660 690" stroke="#ffffff" stroke-width="10" opacity="0.12" />
        <rect x="912" y="500" width="116" height="214" fill="#ffd98a" stroke={INK} stroke-width="3" />
        <rect x="912" y="500" width="116" height="214" fill="url(#glow-lamp)" opacity={0.6 + 0.4 * lamp} />
        <path d="M912 500 L940 512 L940 704 L912 714 Z" fill="#2c4a36" stroke={INK} stroke-width="2" />
        <rect x="560" y="700" width="500" height="24" fill="#6a645d" stroke={INK} stroke-width="1.5" />
        <rect x="896" y="714" width="148" height="16" fill="#77706a" stroke={INK} stroke-width="1.5" />
        <rect x="-10" y="724" width="1640" height="90" fill="#8c8478" />
        <rect x="-10" y="724" width="1640" height="90" fill="url(#stipple)" opacity="0.6" />
        <path d="M-10 724 H1640" stroke={INK} stroke-width="2" />
    </g>)
}

fn shop(t: f32, _a: &Art) -> Svgr<'static> {
    let push = 1.0 + 0.1 * ease_in_out(progress(t, 4.5, 8.0));
    let walk = progress(t, 4.0, 9.0);
    let tail = (t * 1.3).sin() * 8.0;
    svgr!(<g>
        {sky("sky-day", 0.0)}
        <circle cx="1400" cy="110" r="190" fill="url(#glow-gold)" opacity="0.7" />
        <circle cx="1400" cy="110" r="46" fill="#fff6d6" />
        {cloud(300.0 + t * 5.0, 90.0, 1.0, "#ffffff", 0.9)}
        <g transform={camera(push, 810.0, 430.0)}>
            {shop_front(t, 0.0)}
            <g transform="translate(960 714)">
                <path d={format!("M-22 0 C-24 -14 -6 -20 10 -16 C20 -14 26 -6 24 0 Z M20 -14 L24 -24 L28 -14 Z M14 -15 L16 -24 L22 -16 Z M-22 -4 C-36 -4 -40 {} -34 {}", n(-10.0 + tail * 0.5), n(-16.0 + tail))} fill="#3a2a1c" stroke={INK} stroke-width="1" />
            </g>
            <g transform="translate(470 724)">
                <circle cx="-40" cy="-30" r="30" fill="none" stroke={INK} stroke-width="4" />
                <circle cx="44" cy="-30" r="30" fill="none" stroke={INK} stroke-width="4" />
                <path d="M-40 -30 L0 -30 L-12 -66 M0 -30 L30 -66 L44 -30 M-12 -66 L30 -66 M30 -66 L26 -80 L40 -80 M-12 -66 L-16 -74" stroke="#2c4a36" stroke-width="4" fill="none" />
            </g>
        </g>
        {Figure::new(Kind::Bonnet, lerp(-60.0, 520.0, walk), 760.0, 2.8).time(t).walk(t * 5.0).draw()}
        {Figure::new(Kind::Bowler, lerp(1700.0, 1180.0, walk), 762.0, 2.9).flip(true).time(t).walk(t * 5.0 + 1.0).draw()}
    </g>)
}

const NAMES: [(&str, f32, f32); 5] = [
    ("Ada", 1070.0, 250.0),
    ("Kit", 1250.0, 250.0),
    ("Moss", 1070.0, 320.0),
    ("Wren", 1250.0, 320.0),
    ("Juniper", 1140.0, 394.0),
];

fn workshop(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let mut names = Vec::new();
    let mut chalk_at = (1300.0, 220.0);
    for (i, (name, x, y)) in NAMES.iter().enumerate() {
        let start = b1 + 0.9 + i as f32 * 0.75;
        let r = ease_in_out(progress(t, start, 0.65));
        if r <= 0.0 {
            continue;
        }
        let width = name.len() as f32 * 22.0 + 20.0;
        if r < 1.0 {
            chalk_at = (x + width * r, y - 12.0);
        }
        let id = format!("ch10-name-{i}");
        names.push(svgr!(<g>
            <clipPath id={id.clone()}><rect x={x - 6.0} y={y - 50.0} width={(width + 12.0) * r} height="70" /></clipPath>
            <text x={*x} y={*y} font-family={SCRIPT} font-size="48" fill="#f2f0e6" clip-path={format!("url(#{id})")}>{name.to_string()}</text>
        </g>));
    }
    let hands = |i: usize| 0.55 + 0.45 * ((t * 2.2 + i as f32 * 1.3).sin() * 0.5 + 0.5) * ramp(t, b1 + 0.4 + i as f32 * 0.3, 0.5);
    let writing = progress(t, b1 + 0.9, 0.75 * 5.0 + 0.2);
    let tally_arm = if writing > 0.0 && writing < 1.0 { 0.62 + 0.04 * (t * 9.0).sin() } else { 0.3 };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#d9c49a" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#stipple)" opacity="0.15" />
        <clipPath id="ch10-win"><rect x="90" y="90" width="300" height="320" /></clipPath>
        <g clip-path="url(#ch10-win)">
            {sky("sky-day", 0.0)}
            {skyline(17, 60.0, 420.0, 420.0, 160.0, Era::Mended, "#9eb1ae", "#f6e7b0", 0.05, t)}
        </g>
        <path d="M240 90 V410 M90 250 H390" stroke="#6b5127" stroke-width="8" />
        <rect x="84" y="84" width="312" height="332" fill="none" stroke="#6b5127" stroke-width="12" />
        <path d="M400 90 L760 560 L180 560 L90 410 Z" fill="#fff4d6" opacity="0.18" />
        <rect x="1010" y="120" width="480" height="330" fill="#2a312c" stroke="#6b4a2e" stroke-width="14" />
        <rect x="1003" y="113" width="494" height="344" fill="none" stroke={INK} stroke-width="2" />
        <path d="M1020 140 C1200 150 1300 130 1480 146" stroke="#f2f0e6" stroke-width="1" opacity="0.08" fill="none" />
        <text x="1250" y="182" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="36" fill="#f2f0e6" opacity="0.92">"Choose your own name:"</text>
        {names}
        <circle cx={chalk_at.0} cy={chalk_at.1} r="4" fill="#f2f0e6" opacity={if writing > 0.0 && writing < 1.0 { 1.0 } else { 0.0 }} />
        <rect x="1010" y="452" width="480" height="12" fill="#6b4a2e" stroke={INK} stroke-width="1.5" />
        {Figure::new(Kind::Man, 1560.0, 790.0, 3.9).flip(true).time(t).arm(tally_arm).draw()}
        <rect x="90" y="600" width="400" height="24" fill="#7a5232" stroke={INK} stroke-width="2" />
        <rect x="104" y="624" width="372" height="190" fill="#5e3f26" stroke={INK} stroke-width="2" />
        <rect x="104" y="624" width="372" height="190" fill="url(#hatch-2)" opacity="0.4" />
        <g>
            <rect x="130" y="560" width="26" height="40" rx="4" fill={CRYSTAL} stroke={INK} stroke-width="1.4" />
            <rect x="180" y="566" width="22" height="34" rx="4" fill="#9be38a" stroke={INK} stroke-width="1.4" />
            <rect x="226" y="556" width="30" height="44" rx="4" fill="#f0c860" stroke={INK} stroke-width="1.4" />
            <rect x="276" y="562" width="24" height="38" rx="4" fill="#e98aa8" stroke={INK} stroke-width="1.4" />
            <path d="M400 600 V540 M360 548 H440 M360 548 L352 570 H368 Z M440 548 L432 570 H448 Z" stroke={INK} stroke-width="2.5" fill="#b8913f" />
        </g>
        {Figure::new(Kind::Boy, 600.0, 790.0, 3.4).time(t).arm(hands(0)).draw()}
        {Figure::new(Kind::Girl, 735.0, 790.0, 3.3).time(t).arm(hands(1)).seed(3).draw()}
        {Figure::new(Kind::Boy, 870.0, 790.0, 3.1).time(t).arm(hands(2)).seed(5).draw()}
        {Figure::new(Kind::Girl, 1000.0, 790.0, 3.4).time(t).arm(0.2).seed(7).draw()}
    </g>)
}

fn sea_wall(t: f32, a: &Art) -> Svgr<'static> {
    let heal_t = cue(a, 2, 1) - 0.2;
    // the cracks of the sea wall, mended by the living concrete
    let cracks: [[(f32, f32); 5]; 4] = [
        [(742.0, 520.0), (760.0, 548.0), (752.0, 580.0), (770.0, 612.0), (764.0, 646.0)],
        [(780.0, 456.0), (798.0, 470.0), (806.0, 500.0), (826.0, 512.0), (836.0, 540.0)],
        [(716.0, 640.0), (736.0, 668.0), (728.0, 700.0), (748.0, 730.0), (744.0, 770.0)],
        [(900.0, 560.0), (920.0, 590.0), (912.0, 620.0), (934.0, 650.0), (930.0, 690.0)],
    ];
    let mut crack_svg = Vec::new();
    for (i, c) in cracks.iter().enumerate() {
        let k = ease_in_out(progress(t, heal_t + i as f32 * 0.5, 1.6));
        let shown = super::ch08::partial(&c.to_vec(), 1.0 - k);
        let glow = (1.0 - (k - 0.5).abs() * 2.0).max(0.0);
        if shown.len() >= 2 {
            crack_svg.push(svgr!(<path d={polyline(&shown)} stroke={INK} stroke-width="3" fill="none" stroke-linejoin="round" />));
        }
        crack_svg.push(svgr!(<path d={polyline(c)} stroke="#c9e86a" stroke-width="6" fill="none" opacity={glow * 0.8} stroke-linejoin="round" />));
        crack_svg.push(svgr!(<path d={polyline(c)} stroke="#e9e2cc" stroke-width="2" fill="none" opacity={k * 0.7} />));
    }
    // waves breaking on the face
    let mut foam = Vec::new();
    for i in 0..3 {
        let phase = (t * 0.42 + i as f32 / 3.0).rem_euclid(1.0);
        let r = 30.0 + phase * 90.0;
        let o = (1.0 - phase) * smooth(phase * 5.0);
        foam.push(svgr!(<g opacity={o}>
            <circle cx={720.0 - phase * 30.0} cy={560.0 - phase * 80.0} r={r * 0.6} fill="#ffffff" />
            <circle cx={690.0 - phase * 50.0} cy={590.0 - phase * 50.0} r={r * 0.45} fill="#f2fbff" />
            <circle cx={740.0 - phase * 20.0} cy={520.0 - phase * 110.0} r={r * 0.35} fill="#ffffff" />
        </g>));
    }
    let gulls: String = (0..4)
        .map(|i| {
            let fi = i as f32;
            let x = 200.0 + fi * 160.0 + (t * 25.0 + fi * 90.0).rem_euclid(500.0);
            let y = 110.0 + (t * 1.4 + fi).sin() * 22.0 + fi * 26.0;
            let f = (t * 5.0 + fi).sin() * 5.0;
            format!("M{} {} q10 {} 20 0 q10 {} 20 0 ", n(x), n(y), n(-9.0 - f), n(-9.0 - f))
        })
        .collect();
    let wall = "M680 820 C690 700 720 600 760 520 C772 494 780 470 768 444 L770 430 L1160 430 L1320 560 L1640 560 L1640 820 Z";
    svgr!(<g>
        {sky("sky-day", 0.0)}
        <circle cx="300" cy="120" r="200" fill="url(#glow-gold)" opacity="0.6" />
        <circle cx="300" cy="120" r="44" fill="#fff6d6" />
        {cloud(900.0 + t * 6.0, 110.0, 1.2, "#ffffff", 0.95)}
        {water(520.0, t, "water-day", "#e6f3f8", &[(300.0, "#ffffff")])}
        {skyline(91, 1180.0, 1680.0, 560.0, 140.0, Era::Mended, "#8d9f92", "#f6e7b0", 0.05, t)}
        <path d="M1320 560 L1640 560 L1640 820 L1320 820 Z" fill={LEAF} />
        <path d={wall} fill="#cfc4ab" stroke={INK} stroke-width="2.5" />
        <path d={wall} fill="url(#stipple)" opacity="0.35" />
        <path d="M680 820 C690 700 720 600 760 520 C772 494 780 470 768 444 L800 444 C812 500 780 600 760 820 Z" fill="url(#hatch-2)" opacity="0.35" />
        <path d="M770 480 H1180 M760 540 H1250 M740 610 H1330 M720 690 H1640 M700 760 H1640" stroke={INK} stroke-width="1.2" opacity="0.35" />
        <g fill={LEAF_LIGHT} opacity="0.28">
            <ellipse cx="760" cy="600" rx="26" ry="14" />
            <ellipse cx="740" cy="700" rx="34" ry="16" />
            <ellipse cx="1010" cy="520" rx="40" ry="12" />
            <ellipse cx="1180" cy="640" rx="52" ry="16" />
            <ellipse cx="900" cy="740" rx="44" ry="14" />
        </g>
        {crack_svg}
        {foam}
        {Figure::new(Kind::Woman, 900.0, 432.0, 3.5).flip(true).time(t).arm(0.35).draw()}
        <path d={gulls} stroke={INK} stroke-width="2.2" fill="none" />
    </g>)
}

/// A Bunsen flame; `green` turns it from blue to thallium's green.
fn flame_svg(x: f32, y: f32, t: f32, green: f32) -> Svgr<'static> {
    let h = 160.0 + noise(t * 8.0, 4) * 10.0 + green * 30.0;
    let w = 30.0 + green * 10.0;
    let sway = noise(t * 3.0, 9) * 6.0;
    let outer = format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
        n(x - w), n(y), n(x - w * 1.2), n(y - h * 0.45), n(x + sway - 8.0), n(y - h * 0.8), n(x + sway), n(y - h),
        n(x + sway + 8.0), n(y - h * 0.8), n(x + w * 1.2), n(y - h * 0.45), n(x + w), n(y)
    );
    let ih = 60.0 + noise(t * 10.0, 5) * 4.0;
    let inner = format!("M{} {} Q{} {} {} {} Q{} {} {} {} Z", n(x - 12.0), n(y), n(x), n(y - ih * 2.0), n(x + 12.0), n(y), n(x), n(y + 4.0), n(x - 12.0), n(y));
    svgr!(<g>
        <circle cx={x} cy={y - h * 0.5} r={240.0 + 120.0 * green} fill="url(#glow-green)" opacity={green * 0.9} />
        <circle cx={x} cy={y - h * 0.4} r="170" fill="url(#glow-blue)" opacity={(1.0 - green) * 0.55} />
        <path d={outer} fill={mix("#5a8cff", THALLIUM, green)} opacity="0.6" />
        <path d={inner} fill={mix("#cfe6ff", "#e6ffd9", green)} opacity="0.9" />
    </g>)
}

fn flame(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let reach = ease_in_out(progress(t, b3 + 0.8, 1.6));
    let green = ease_out(progress(t, b3 + 2.4, 0.9));
    let tip = (lerp(1240.0, 828.0, reach), lerp(380.0, 420.0, reach));
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#14110d" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.5" />
        <g opacity="0.55">
            <rect x="120" y="180" width="300" height="10" fill="#2b2118" />
            <rect x="140" y="130" width="24" height="50" fill="#3d4a44" />
            <rect x="180" y="120" width="30" height="60" fill="#4a3d2c" />
            <rect x="230" y="140" width="22" height="40" fill="#3d4450" />
            <rect x="1220" y="220" width="300" height="10" fill="#2b2118" />
            <rect x="1250" y="160" width="28" height="60" fill="#3d4a44" />
            <rect x="1300" y="176" width="24" height="44" fill="#4a3d2c" />
        </g>
        <rect x="-10" y="640" width="1640" height="180" fill="#2b2118" stroke={INK} stroke-width="2" />
        <rect x="-10" y="640" width="1640" height="180" fill="url(#hatch-2)" opacity="0.4" />
        {flame_svg(810.0, 520.0, t, green)}
        <rect x="796" y="520" width="28" height="104" fill="#8a929c" stroke={INK} stroke-width="2" />
        <rect x="790" y="590" width="40" height="10" fill="#6f7882" stroke={INK} stroke-width="1.5" />
        <ellipse cx="810" cy="636" rx="70" ry="12" fill="#5a6068" stroke={INK} stroke-width="2" />
        <path d="M876 630 C920 640 980 660 1100 664" stroke="#5a3a2a" stroke-width="7" fill="none" />
        <path d={format!("M{} {} L{} {}", n(tip.0), n(tip.1), n(tip.0 + 300.0), n(tip.1 - 60.0))} stroke="#c9c2b4" stroke-width="2.5" />
        <circle cx={tip.0} cy={tip.1} r="7" fill="none" stroke="#e8e4dc" stroke-width="2" />
        <circle cx={tip.0} cy={tip.1 + 1.0} r="3" fill="#cfd6d0" />
        <g transform={format!("translate({} {})", n(tip.0 + 300.0), n(tip.1 - 60.0))}>
            <rect x="170" y="-26" width="400" height="80" fill="#3a2a1c" stroke={INK} stroke-width="2" />
            <rect x="140" y="-18" width="36" height="64" rx="4" fill="#e9e2d0" stroke={INK} stroke-width="2" />
            <path d="M0 0 C10 -16 40 -20 70 -12 L146 -12 L146 42 L70 40 C40 46 12 30 0 16 Z" fill="#c8a07a" stroke={INK} stroke-width="2" />
            <path d="M8 -4 C2 -14 6 -22 16 -20 L30 -12" fill="none" stroke="#c8a07a" stroke-width="8" stroke-linecap="round" />
            <path d="M40 0 C60 6 90 6 120 0 M44 18 C70 24 100 24 130 18" stroke={INK} stroke-width="1.4" fill="none" opacity="0.6" />
        </g>
    </g>)
}

fn spectroscope(t: f32, a: &Art) -> Svgr<'static> {
    let c = cue(a, 3, 1);
    let line = ease_out(progress(t, c - 0.1, 1.2));
    let sprout = ease_out(progress(t, c + 2.4, 1.8));
    let (cx, cy, r) = (810.0, 396.0, 330.0);
    let lx = cx - 300.0 + (535.0 - 400.0) / 300.0 * 600.0;
    let mut ticks = String::new();
    let mut labels = Vec::new();
    for k in 0..=6 {
        let nm = 400.0 + k as f32 * 50.0;
        let x = cx - 300.0 + k as f32 * 100.0;
        let _ = write!(ticks, "M{} 600 v-14 ", n(x));
        if k % 2 == 0 {
            labels.push(svgr!(<text x={x} y="630" text-anchor="middle" font-family={SERIF} font-size="20" fill="#c9c4b4">{format!("{nm:.0}")}</text>));
        }
        if k < 6 {
            let _ = write!(ticks, "M{} 600 v-7 ", n(x + 50.0));
        }
    }
    let top = cy - 170.0 * line;
    let leaf = |side: f32| {
        let s = sprout;
        let base = (lx, top);
        let tip = (lx + side * 54.0 * s, top - 26.0 * s);
        format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(base.0), n(base.1), n(base.0 + side * 22.0 * s), n(base.1 - 40.0 * s), n(tip.0), n(tip.1),
            n(base.0 + side * 34.0 * s), n(base.1 + 8.0 * s), n(base.0), n(base.1)
        )
    };
    let curl = format!("M{} {} q{} {} {} {}", n(lx), n(top), n(-14.0 * sprout), n(-20.0 * sprout), n(-4.0 * sprout), n(-40.0 * sprout));
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0b0a08" />
        <clipPath id="ch10-eye"><circle cx={cx} cy={cy} r={r} /></clipPath>
        <g clip-path="url(#ch10-eye)">
            <rect x={cx - r} y={cy - r} width={r * 2.0} height={r * 2.0} fill="#050505" />
            <rect x={cx - r} y={cy - 180.0} width={r * 2.0} height="360" fill="#0d0f12" />
            <path d={ticks} stroke="#c9c4b4" stroke-width="2" />
            {labels}
            <text x={cx} y="662" text-anchor="middle" font-family={SERIF_SC} font-size="18" letter-spacing="3" fill="#8f8a7d">"wavelength, nm"</text>
            {if line > 0.001 { book::green_line_vertical(lx, cy, 340.0 * line, line) } else { Svgr::default() }}
            <g opacity={sprout}>
                <circle cx={lx} cy={top} r={(90.0 * sprout).max(0.01)} fill="url(#glow-green)" opacity="0.8" />
                <path d={curl} stroke={THALLIUM} stroke-width="4" fill="none" />
                <path d={leaf(1.0)} fill={THALLIUM} stroke="#2f7a22" stroke-width="1.5" />
                <path d={leaf(-1.0)} fill={LEAF_LIGHT} stroke="#2f7a22" stroke-width="1.5" />
            </g>
        </g>
        <circle cx={cx} cy={cy} r={r + 10.0} fill="none" stroke="#6b5127" stroke-width="22" />
        <circle cx={cx} cy={cy} r={r + 22.0} fill="none" stroke={INK} stroke-width="3" />
        <circle cx={cx} cy={cy} r={r} fill="none" stroke={INK} stroke-width="3" />
        <text x="1310" y="200" font-family={SERIF} font-style="italic" font-size="30" fill="#b9b2a0" opacity={line}>"Tl · 535 nm"</text>
    </g>)
}

fn scale(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let settle = ease_in_out(progress(t, b4 + 2.2, 2.0));
    let tilt = (1.0 - settle) * (5.0 * (t * 0.9).sin() + 2.0);
    let beam_y = 250.0;
    let (sa, ca) = tilt.to_radians().sin_cos();
    let end = |side: f32| (810.0 + side * 280.0 * ca, beam_y + side * 280.0 * sa);
    let (l, r) = (end(-1.0), end(1.0));
    let pan = |p: (f32, f32)| -> String {
        format!(
            "M{} {} L{} {} M{} {} L{} {} M{} {} Q{} {} {} {} Z",
            n(p.0), n(p.1), n(p.0 - 70.0), n(p.1 + 150.0), n(p.0), n(p.1), n(p.0 + 70.0), n(p.1 + 150.0),
            n(p.0 - 80.0), n(p.1 + 150.0), n(p.0), n(p.1 + 186.0), n(p.0 + 80.0), n(p.1 + 150.0)
        )
    };
    let mut rng = Rng::new(4040);
    let mut dreams = Vec::new();
    for i in 0..110 {
        let x = rng.range(0.0, 1620.0) + (t * rng.range(2.0, 6.0)).rem_euclid(40.0);
        let y = rng.range(20.0, 470.0) - (t * 3.0).rem_euclid(30.0) * rng.f();
        let s = rng.range(4.0, 11.0);
        let tw = 0.35 + 0.65 * (0.5 + 0.5 * (t * rng.range(1.0, 2.5) + i as f32).sin());
        let color = *rng.pick(&[CRYSTAL, "#f4fbff", "#f0c860", "#b9a4f0"]);
        dreams.push(glyph(x, y, s, t * rng.range(-0.3, 0.3) + rng.f() * 6.0, color, tw * 0.85));
    }
    let lattice = Lattice::new(Structure::RockSalt, 1);
    let small = lattice.draw(l.0, l.1 + 112.0, 46.0, t * 0.8, 0.5, &[CRYSTAL, "#f0c860"], "#f4fbff", 0.7, 1.0);
    svgr!(<g>
        {sky("sky-night", 0.2)}
        {stars(77, 120, t, (0.0, 0.0, 1620.0, 520.0), "#e9eef3")}
        {moon(1420.0, 120.0, 30.0, 0.8)}
        {dreams}
        {skyline(29, -40.0, 1680.0, 792.0, 250.0, Era::Mended, "#1b2430", LAMP, 0.55, t)}
        <path d="M770 792 L790 700 L830 700 L850 792 Z" fill={INK} />
        <path d="M800 700 L804 260 L816 260 L820 700 Z" fill={INK} />
        <circle cx="810" cy="244" r="16" fill={INK} />
        <path d="M810 228 L810 206" stroke={INK} stroke-width="4" />
        <path d={format!("M{} {} L{} {}", n(l.0), n(l.1), n(r.0), n(r.1))} stroke={INK} stroke-width="12" stroke-linecap="round" />
        <path d={pan(l)} stroke={INK} stroke-width="3" fill={INK} />
        <path d={pan(r)} stroke={INK} stroke-width="3" fill={INK} />
        {small}
        <path d={format!("M{} {} h52 l-8 -44 h-36 Z", n(r.0 - 26.0), n(r.1 + 150.0))} fill="#8a6a34" stroke={INK} stroke-width="2" />
        <text x={r.0} y={r.1 + 140.0} text-anchor="middle" font-family={SERIF_SC} font-size="15" fill="#f0e0b0">"Fact"</text>
    </g>)
}

fn door(t: f32, a: &Art) -> Svgr<'static> {
    let b5 = a.beat(5);
    let line = ease_in_out(progress(t, b5 + 0.4, 2.8));
    let push = 1.0 + 0.05 * ease_in_out(progress(t, b5 - 1.0, 8.0));
    let lamp_glow = 0.85 + 0.15 * noise(t * 5.0, 3);
    let y = 118.0;
    svgr!(<g>
        {sky("sky-gold", 0.0)}
        {stars(51, 24, t, (0.0, 0.0, 1620.0, 160.0), "#fff6d6")}
        {cloud(300.0 + t * 3.0, 200.0, 1.1, "#f3c79a", 0.7)}
        {cloud(1350.0 + t * 2.0, 170.0, 0.9, "#f0b98a", 0.6)}
        <g transform={camera(push, 810.0, 760.0)}>
            {skyline(66, -60.0, 1700.0, 760.0, 520.0, Era::Old, "#6e5442", "#f2c77a", 0.45, t)}
            <rect x="-60" y="752" width="1760" height="60" fill="#8c8478" />
            <rect x="-60" y="752" width="1760" height="60" fill="url(#stipple)" opacity="0.6" />
            <g transform="translate(121.5 137) scale(0.85)">
                {shop_front(t, 1.0)}
                <circle cx="970" cy="600" r={300.0 * lamp_glow} fill="url(#glow-lamp)" opacity="0.55" />
                {Figure::new(Kind::Man, 968.0, 716.0, 2.5).time(t).draw()}
                <path d="M1200 724 V560" stroke={INK} stroke-width="5" />
                <circle cx="1200" cy="552" r={70.0 * lamp_glow} fill="url(#glow-lamp)" opacity="0.8" />
                <rect x="1190" y="540" width="20" height="18" fill={LAMP} stroke={INK} stroke-width="2" />
            </g>
        </g>
        {if line > 0.001 { book::green_line(0.0, y, 1620.0 * line, line) } else { Svgr::default() }}
        <circle cx={1620.0 * line} cy={y} r={90.0 * (1.0 - ramp(line, 0.85, 0.15)) + 1.0} fill="url(#glow-green)" opacity={0.9 * (1.0 - ramp(line, 0.9, 0.1))} />
    </g>)
}
