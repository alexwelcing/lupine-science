//! Chapter the First: In Which I Am Named by a Machine.
//! The Intake on a night of sleet; the Algorithm; the register; a green shoot.
use super::cut;
use crate::figures::{Figure, Kind, lantern};
use crate::scenery::*;
use crate::style::*;
use crate::{Art, book};
use fframes::{Svgr, svgr};

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 4] = [
        (0.0, exterior),
        (a.beat(2) - 0.2, machine),
        (a.beat(4) - 0.3, register),
        (a.beat(5) - 0.2, shoot),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// The battery crate the foundling was left in, its bottom-left corner at (x, y + 32 s).
pub fn crate_box(x: f32, y: f32, s: f32, t: f32) -> Svgr<'static> {
    let wave = (t * 2.2).sin() * 4.0;
    svgr!(<g transform={place(x, y, s)}>
        <path d={blob(&[(8.0, 2.0), (16.0, -9.0), (27.0, -15.5), (40.0, -14.0), (51.0, -7.0), (56.0, 2.0)])} fill="#ece4d0" stroke={INK} stroke-width="0.9" />
        <path d={blob(&[(8.0, 2.0), (16.0, -9.0), (27.0, -15.5), (40.0, -14.0), (51.0, -7.0), (56.0, 2.0)])} fill="url(#hatch-1)" opacity="0.3" />
        <path d="M14 0 C18 -6 24 -9 30 -9 M38 -2 C42 -6 47 -7 51 -4 M22 1 C26 -3 31 -4 36 -2" stroke={INK} stroke-width="0.6" fill="none" opacity="0.7" />
        <circle cx="33" cy="-9.5" r="4.6" fill="#e8cfb4" stroke={INK} stroke-width="0.6" />
        <path d="M31 -10 q1 0.9 2 0 M34.4 -10 q1 0.9 2 0" stroke={INK} stroke-width="0.5" fill="none" />
        <path d="M28.5 -11 C29 -15 33 -16.5 37 -14.5" stroke="#d8d0bc" stroke-width="2.2" fill="none" />
        <g transform={format!("rotate({} 40 -6)", n(wave))}>
            <path d="M40 -6 L43.5 -12.5" stroke="#ece4d0" stroke-width="2.6" stroke-linecap="round" />
            <circle cx="44" cy="-13.4" r="1.8" fill="#e8cfb4" stroke={INK} stroke-width="0.45" />
        </g>
        <rect x="0" y="0" width="64" height="32" fill="#6b4a2e" stroke={INK} stroke-width="1.4" />
        <path d="M0 10.5 H64 M0 21.5 H64" stroke={INK} stroke-width="0.9" />
        <path d="M2 0 L62 32 M2 32 L62 0" stroke={INK} stroke-width="0.6" opacity="0.4" />
        <rect x="0" y="0" width="64" height="32" fill="url(#hatch-2)" opacity="0.45" />
        <text x="32" y="8.4" text-anchor="middle" font-family={MONO} font-size="5.6" fill="#e8d9b5" opacity="0.85">"LI-ION CELLS"</text>
        <text x="32" y="18.6" text-anchor="middle" font-family={MONO} font-size="5.6" fill="#e8d9b5" opacity="0.85">"FRAGILE"</text>
        <text x="32" y="29" text-anchor="middle" font-family={MONO} font-size="4.6" fill="#e8d9b5" opacity="0.75">"THIS WAY UP"</text>
    </g>)
}

fn exterior(t: f32, a: &Art) -> Svgr<'static> {
    let push = 1.0 + 0.06 * progress(t, 5.0, 8.0) + 0.8 * ease_in_out(progress(t, a.beat(1) + 1.0, 11.0));
    let cam = camera(push, 1060.0, 660.0);
    let flicker = noise(t * 6.0, 4) * 0.5 + 0.5;
    let porter = ramp(t, a.beat(1) + 7.5, 1.6);
    let screen_pulse = 0.85 + 0.15 * (t * 2.0).sin();
    let windows = [830.0, 890.0, 950.0, 1150.0, 1210.0, 1270.0];
    let mut window_paths = String::new();
    for wx in windows {
        for wy in [340.0, 440.0] {
            window_paths.push_str(&format!(
                "M{wx} {} V{} A18 18 0 0 1 {} {} V{} Z ",
                wy + 60.0,
                wy + 18.0,
                wx + 36.0,
                wy + 18.0,
                wy + 60.0
            ));
        }
    }
    svgr!(<g>
        {sky("sky-night", 0.28)}
        <g transform={cam}>
            {moon(330.0, 150.0, 24.0, 0.7)}
            {cloud(310.0 + t * 1.5, 180.0, 1.4, "#29323d", 0.95)}
            {cloud(560.0 + t * 1.0, 110.0, 1.0, "#232b35", 0.9)}
            {cloud(1180.0 + t * 1.2, 150.0, 1.6, "#252d37", 0.9)}
            {skyline(4, -60.0, 1680.0, 472.0, 190.0, Era::Drowned, "#28313c", LAMP, 0.45, t)}
            {turbine(170.0, 300.0, 0.85, t, 0.22, "#3a4451")}
            {turbine(380.0, 336.0, 0.68, t + 3.0, 0.27, "#36404c")}
            {turbine(1520.0, 292.0, 0.9, t + 1.0, 0.2, "#3a4451")}
            {water(470.0, t, "water-night", "#64717f", &[(610.0, LAMP), (1420.0, LAMP), (250.0, "#9fb5c8")])}
            <path d="M-50 552 C250 540 560 556 780 598 L1700 606 L1700 850 L-50 850 Z" fill="#17191a" />
            <path d="M-50 552 C250 540 560 556 780 598 L1700 606 L1700 850 L-50 850 Z" fill="url(#hatch-2)" opacity="0.5" />
            {reeds(9, -40.0, 760.0, 566.0, t, 140, 52.0, "#0f1112")}
            <path d="M780 300 L1060 186 L1340 300 Z" fill="#241c17" stroke={INK} stroke-width="2" />
            <path d="M780 300 L1060 186 L1340 300 Z" fill="url(#hatch-3)" opacity="0.55" />
            <rect x="856" y="168" width="30" height="96" fill="#2c221c" stroke={INK} stroke-width="1.5" />
            <rect x="1236" y="176" width="30" height="88" fill="#2c221c" stroke={INK} stroke-width="1.5" />
            {smoke(871.0, 166.0, t, 3, 0.5, "#4a4f55", 0.35)}
            <rect x="800" y="300" width="520" height="340" fill="#3b2b22" stroke={INK} stroke-width="2" />
            <rect x="800" y="300" width="520" height="340" fill="url(#bricks)" opacity="0.32" />
            <rect x="800" y="300" width="520" height="340" fill="url(#hatch-2)" opacity="0.5" />
            <path d="M800 598 H1320" stroke="#c9c0ac" stroke-width="1.2" stroke-dasharray="6 5" opacity="0.5" />
            <text x="1300" y="592" text-anchor="end" font-family={MONO} font-size="11" fill="#c9c0ac" opacity="0.55">"FLOOD 2029"</text>
            <path d={window_paths} fill="#121820" stroke={INK} stroke-width="1.6" />
            <rect x="1213" y="352" width="30" height="46" fill={LAMP} opacity={0.55 + 0.2 * flicker} />
            <circle cx="1228" cy="372" r="60" fill="url(#glow-lamp)" opacity="0.35" />
            <circle cx="1060" cy="478" r="110" fill="url(#glow-blue)" opacity={0.28 * screen_pulse} />
            <rect x="985" y="452" width="150" height="48" rx="3" fill="#071416" stroke="#3cc7c0" stroke-width="1.6" />
            <text x="1060" y="472" text-anchor="middle" font-family={MONO} font-size="12.5" fill="#86f6ea" opacity={screen_pulse}>"MUNICIPAL INTAKE"</text>
            <text x="1060" y="490" text-anchor="middle" font-family={MONO} font-size="10" fill="#86f6ea" opacity={0.8 * screen_pulse}>"CANVEY · FOUNDLINGS 24H"</text>
            <path d="M1006 640 V556 A54 54 0 0 1 1114 556 V640 Z" fill={LAMP} />
            <path d="M1006 640 V556 A54 54 0 0 1 1114 556 V640 Z" fill="url(#glow-lamp)" />
            <path d="M1006 640 V556 A54 54 0 0 1 1114 556 V640 Z" fill="none" stroke={INK} stroke-width="3" />
            <g opacity={porter}>
                {Figure::new(Kind::Bowler, 1050.0, 640.0, 1.25).time(t).arm(0.12).draw()}
                {lantern(1067.0, 586.0, 0.75, flicker)}
            </g>
            <circle cx="1060" cy="660" r="150" fill="url(#glow-lamp)" opacity="0.5" />
            <rect x="990" y="640" width="140" height="14" fill="#77706a" stroke={INK} stroke-width="1.2" />
            <rect x="975" y="654" width="170" height="14" fill="#6d665f" stroke={INK} stroke-width="1.2" />
            <rect x="960" y="668" width="200" height="14" fill="#635c56" stroke={INK} stroke-width="1.2" />
            <rect x="960" y="640" width="200" height="42" fill="url(#hatch-1)" opacity="0.4" />
            {crate_box(1030.0, 622.0, 0.94, t)}
            <path d="M936 640 V520" stroke={INK} stroke-width="5" />
            <circle cx="936" cy="514" r="44" fill="url(#glow-white)" opacity={0.35 + 0.1 * flicker} />
            <rect x="926" y="502" width="20" height="16" fill="#e9f4ff" stroke={INK} stroke-width="2" />
            {reeds(19, -40.0, 1700.0, 800.0, t, 120, 80.0, "#0b0c0d")}
        </g>
        {precipitation(11, 300, t, Fall::Sleet, "#c9d3dc", 0.55)}
    </g>)
}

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

fn machine(t: f32, a: &Art) -> Svgr<'static> {
    let (b2, b3, b4) = (a.beat(2), a.beat(3), a.beat(4));
    // the list scrolls, slows at the letter T and stops on thallium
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
        if !(196.0..=500.0).contains(&y) {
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
            <circle r="26" fill="#e9dfc4" stroke={INK} stroke-width="2.5" />
            <path d="M-18 6 A20 20 0 0 1 18 6" fill="none" stroke={INK} stroke-width="0.8" />
            <line x1="0" y1="4" x2="0" y2="-19" stroke={RED_INK} stroke-width="1.6" transform={format!("rotate({:.1})", angle)} />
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
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#16120e" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.5" />
        <path d="M-10 690 H1640" stroke="#3a2f24" stroke-width="2" />
        <circle cx="830" cy="330" r="640" fill="url(#glow-blue)" opacity="0.2" />
        <rect x="556" y="66" width="548" height="660" rx="10" fill="#5a4320" stroke={INK} stroke-width="3" />
        <rect x="556" y="66" width="548" height="660" rx="10" fill="url(#hatch-1)" opacity="0.35" />
        <path d="M600 66 C640 20 1020 20 1060 66 Z" fill="#6b5127" stroke={INK} stroke-width="3" />
        <text x="830" y="56" text-anchor="middle" font-family={SERIF_SC} font-size="20" letter-spacing="3" fill="#ecc977">"The Municipal Algorithm"</text>
        <rect x="604" y="124" width="452" height="392" rx="6" fill="#061214" stroke="#2c2210" stroke-width="5" />
        <text x="630" y="158" font-family={MONO} font-size="14" fill="#6fe3d6">"CANVEY INTAKE · NAMING PROTOCOL 7"</text>
        <text x="630" y="181" font-family={MONO} font-size="12.5" fill="#4fb3a9">"FOUNDLING 2031/417 · RECEIVED 23:52"</text>
        <path d="M624 194 H1036" stroke="#2c6e68" stroke-width="1.2" />
        <rect x="620" y="334" width="420" height="34" fill={bar} opacity={0.75} />
        {rows}
        <path d="M624 470 H1036" stroke="#2c6e68" stroke-width="1.2" />
        <text x="630" y="497" font-family={MONO} font-size="12.5" fill={mix("#6fe3d6", "#d7ffc9", done)}>{status_line}</text>
        <rect x="604" y="124" width="452" height="392" rx="6" fill="url(#hatch-h)" opacity="0.18" />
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
        <rect x="660" y="648" width="340" height="52" fill="#3a2b14" stroke={INK} stroke-width="2.5" />
        <rect x="690" y="668" width="280" height="10" rx="5" fill="#120d06" />
        <text x="830" y="642" text-anchor="middle" font-family={SERIF_SC} font-size="15" letter-spacing="2" fill="#ecc977">"Receive Foundlings Here"</text>
        <circle cx="250" cy="520" r="420" fill="url(#glow-lamp)" opacity="0.55" />
        <rect x="120" y="610" width="170" height="12" fill="#2a1e14" stroke={INK} stroke-width="2" />
        <path d="M140 622 V760 M270 622 V760" stroke="#2a1e14" stroke-width="8" />
        {lantern(190.0, 588.0, 1.6, noise(t * 6.0, 4) * 0.5 + 0.5)}
        {Figure::new(Kind::Bowler, 360.0, 760.0, 3.2).time(t).arm(0.35).draw()}
        <path d={blob(&[(382.0, 560.0), (412.0, 548.0), (432.0, 556.0), (428.0, 578.0), (390.0, 584.0)])} fill="#e6dcc6" stroke={INK} stroke-width="1.5" />
        <path d={blob(&[(382.0, 560.0), (412.0, 548.0), (432.0, 556.0), (428.0, 578.0), (390.0, 584.0)])} fill="url(#hatch-1)" opacity="0.4" />
    </g>)
}

fn register(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let reveal = |start: f32, dur: f32| ease_in_out(progress(t, b4 + start, dur));
    let cols = [
        (850.0, 86.0, reveal(0.3, 1.0), "2031/417"),
        (952.0, 214.0, reveal(1.6, 2.4), "Thallium Fenn"),
        (1184.0, 140.0, reveal(4.2, 1.6), "a crate, the steps"),
    ];
    let mut writing = Vec::new();
    for (i, (x, w, r, text)) in cols.iter().enumerate() {
        let id = format!("reg-clip-{i}");
        let size = match i {
            0 => 22.0,
            1 => 34.0,
            _ => 21.0,
        };
        writing.push(svgr!(<g>
            <clipPath id={id.clone()}><rect x={x - 6.0} y="196" width={((w + 12.0) * r).max(0.1)} height="70" /></clipPath>
            <text x={*x} y="249" font-family={SCRIPT} font-size={size} fill="#1c2a44" clip-path={format!("url(#{id})")}>{text.to_string()}</text>
        </g>));
    }
    let remark = reveal(6.5, 3.2);
    // The pen follows each stroke (start, duration, x, width, baseline) and glides between
    // them, so it never jumps.
    let strokes = [(0.3, 1.0, 850.0, 86.0, 248.0), (1.6, 2.4, 952.0, 214.0, 248.0), (4.2, 1.6, 1184.0, 140.0, 248.0), (6.5, 3.2, 880.0, 540.0, 336.0)];
    let local = t - b4;
    let mut pen = (850.0, 248.0);
    for (i, (start, dur, x, w, y)) in strokes.iter().enumerate() {
        let end = start + dur;
        if local >= *start && local <= end {
            pen = (x + w * ease_in_out((local - start) / dur), *y);
        } else if local > end {
            pen = match strokes.get(i + 1) {
                Some((next, _, nx, _, ny)) if local < *next => {
                    let p = smooth((local - end) / (next - end));
                    (lerp(x + w, *nx, p), lerp(*y, *ny, p))
                }
                _ => (x + w, *y),
            };
        }
    }
    let pen_opacity = ramp(local, 0.0, 0.3) * (1.0 - ramp(local, 9.7, 0.4));
    let rules: String = (0..13).map(|i| format!("M180 {} H790 M840 {} H1440 ", 210 + i * 44, 210 + i * 44)).collect();
    let lamp = 0.9 + 0.1 * noise(t * 5.0, 8);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3b2a1c" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-2)" opacity="0.55" />
        <circle cx="1500" cy="40" r="520" fill="url(#glow-lamp)" opacity={0.45 * lamp} />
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
        <clipPath id="reg-remark"><rect x="870" y="296" width={(580.0 * remark).max(0.1)} height="60" /></clipPath>
        <text x="880" y="337" font-family={SCRIPT} font-size="25" fill="#1c2a44" clip-path="url(#reg-remark)">"Remark of the night porter: a poison, but a very pretty word."</text>
        <g transform={format!("translate({} {}) rotate(34)", n(pen.0), n(pen.1))} opacity={pen_opacity}>
            <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
            <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
            <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
            <path d="M0 0 L0 -18" stroke={INK} stroke-width="0.6" />
        </g>
    </g>)
}

fn shoot(t: f32, a: &Art) -> Svgr<'static> {
    let b5 = a.beat(5);
    let grow = ease_out(progress(t, b5 + 0.6, 5.5));
    let leaves = ease_out(progress(t, b5 + 3.6, 3.0));
    let line = ease_in_out(progress(t, b5 + 6.0, 3.2));
    let glow = 0.25 + 0.75 * grow;
    let stem_top = (1102.0 - 10.0 * grow, 560.0 - 120.0 * grow);
    let stem = curve(&[(1104.0, 562.0), (1110.0, 560.0 - 50.0 * grow), (1098.0, 560.0 - 90.0 * grow), stem_top]);
    let leaf = |side: f32| {
        let s = leaves;
        let tip = (stem_top.0 + side * 46.0 * s, stem_top.1 - 18.0 * s);
        format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(stem_top.0),
            n(stem_top.1),
            n(stem_top.0 + side * 20.0 * s),
            n(stem_top.1 - 34.0 * s),
            n(tip.0),
            n(tip.1),
            n(stem_top.0 + side * 28.0 * s),
            n(stem_top.1 + 6.0 * s),
            n(stem_top.0),
            n(stem_top.1)
        )
    };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#121820" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.3" />
        <circle cx="1450" cy="420" r="480" fill="url(#glow-lamp)" opacity="0.32" />
        {book::green_line(0.0, 300.0, 1620.0 * line, line * 0.9)}
        <rect x="-10" y="560" width="1640" height="120" fill="#6a645d" stroke={INK} stroke-width="2" />
        <rect x="-10" y="560" width="1640" height="120" fill="url(#hatch-1)" opacity="0.45" />
        <rect x="-10" y="680" width="1640" height="130" fill="#4e4943" stroke={INK} stroke-width="2" />
        <rect x="-10" y="680" width="1640" height="130" fill="url(#hatch-3)" opacity="0.5" />
        <path d="M1104 562 L1092 598 L1110 640 L1102 680" stroke={INK} stroke-width="2.5" fill="none" />
        <ellipse cx="660" cy="566" rx="300" ry="18" fill="#000000" opacity="0.3" />
        {crate_box(470.0, 422.0, 4.4, t)}
        <circle cx={stem_top.0} cy={stem_top.1} r={150.0 * glow} fill="url(#glow-green)" opacity={glow * 0.8} />
        <path d={stem} stroke={LEAF} stroke-width="6" stroke-linecap="round" fill="none" />
        <path d={leaf(1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.5" opacity={leaves} />
        <path d={leaf(-1.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.5" opacity={leaves} />
        {precipitation(23, 140, t, Fall::Snow, "#e8edf2", 0.75)}
    </g>)
}
