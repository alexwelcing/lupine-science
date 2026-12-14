//! Section the fifth: In Which the World Begins to Change.
//! A montage in which colour comes into the book: the Ledger's first TRUE, written in
//! Tally's hand; the salt-and-iron cell; the Heap falling silent and its children walking
//! to school; a crystal sponge drinking the desert air; the roofs of London painted into a
//! field of power; the living sea wall standing firm; and the weighing at the bench, Mr.
//! Thrum and Tally (fifteen now) watching the beam.
use super::ch03::{cue, forearm, talk, view, walked, BENCH};
use super::cut;
use crate::cast::face::Hat;
use crate::cast::people::{self, Place, TALLY_YOUTH, THRUM};
use crate::cast::rig::{self, Arm, Hand};
use crate::sets::land::{self, Bird, Sky};
use crate::sets::shop::{self, Interior, WORKSHOP};
use crate::sets::street::{self, DoorStyle, Glow, Rect};
use crate::style::*;
use crate::{Art, book};
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let heap_cue = cue(a, 1, 1);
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

/// A dip pen with its nib at (x, y), its shaft running down to the right, in Tally's hand.
fn pen(x: f32, y: f32, opacity: f32) -> Svgr<'static> {
    let wrist = (x + 56.0, y + 70.0);
    let (hand, _) = forearm(&TALLY_YOUTH, (wrist.0 + 720.0, wrist.1 + 420.0), wrist, 3.9, Hand::Grip, 8.0, false);
    svgr!(<g opacity={opacity}>
    <g transform={format!("translate({} {}) rotate(146)", n(x), n(y))}>
        <path d="M-3.5 -26 L3.5 -26 L3 -190 L-3 -190 Z" fill="#3a2a1c" stroke={INK} stroke-width="1" />
        <path d="M-4 -26 L4 -26 L3 -40 L-3 -40 Z" fill="#b89a5a" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L3.6 -26 L-3.6 -26 Z" fill="#c9c2b4" stroke={INK} stroke-width="0.8" />
        <path d="M0 0 L0 -18" stroke={INK} stroke-width="0.6" />
    </g>
    {hand}
    </g>)
}

/// Shot A: the Ledger, and the first entry that is TRUE.
fn ledger(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    let number = ease_in_out(progress(t, b0 + 0.1, 0.65));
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
    } else if t > b0 + 0.75 {
        (332.0 + 38.0 * smooth((t - (b0 + 0.75)) / 0.15), y_new - 2.0)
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

/// Shot B2: the Heap at Erith falls silent, its fires going out and the smog lifting, and its
/// children, the cell-larks, walk down the lane to the new school, where the mistress rings
/// her bell at the door.
fn school(t: f32, a: &Art) -> Svgr<'static> {
    let heap_cue = cue(a, 1, 1);
    let start = heap_cue + 0.35 - 1.0;
    let clear = ramp(t, heap_cue + 0.4, 3.2);
    let ring = ramp(t, heap_cue + 2.2, 0.6);
    let smog = Sky::Smog;
    let day = Sky::Day;
    let light = street::DAY;
    let school = Rect::new(1170.0, 400.0, 380.0, 236.0);
    let roof = [(school.x - 26.0, school.y + 6.0), (school.cx() - 40.0, school.y - 112.0), (school.cx() + 40.0, school.y - 112.0), (school.right() + 26.0, school.y + 6.0)];
    let door = Rect::new(school.cx() - 34.0, school.bottom() - 132.0, 68.0, 132.0);
    // the mistress at the door, ringing a hand bell
    let teacher = {
        let mut c = people::townsperson(25);
        c.face.hat = Hat::Bonnet;
        c
    };
    let teacher_at = Place::new(door.cx() - 60.0, school.bottom(), 0.95).flip(true);
    let mut tp = rig::alive(rig::stand(), t, 8);
    let swing = (t * 9.0).sin() * 14.0 * ring;
    tp.near_arm = Arm { shoulder: 70.0 + 30.0 * ring + swing * 0.5, elbow: 40.0 - 20.0 * ring, wrist: swing, hand: Hand::Grip };
    tp.smile = 0.5;
    tp.mouth = 0.3 * ring;
    let bell_at = teacher.hand_at(teacher_at, &tp, true);
    // the children, walking down the lane to school in twos and threes
    let mut kids = Vec::new();
    let lane_y = |x: f32| lerp(760.0, school.bottom() + 6.0, clamp01((x + 100.0) / (door.x - 40.0 + 100.0)));
    for i in 0..7 {
        let c = people::child(40 + i as u64);
        let (d, _) = walked(t - start, 52.0 + (i % 3) as f32 * 5.0, 99.0, 1.0);
        let x = 900.0 + d - i as f32 * 150.0 + if i % 2 == 0 { 0.0 } else { 34.0 };
        if !(-120.0..door.x - 70.0).contains(&x) {
            continue;
        }
        let y = lane_y(x) + if i % 2 == 0 { 0.0 } else { -10.0 };
        let depth = clamp01((x + 100.0) / (door.x - 40.0 + 100.0));
        let s = lerp(1.6, 1.0, depth);
        let at = Place::new(x, y, s);
        let mut p = rig::walk(d / s / 88.0 * std::f32::consts::TAU + i as f32, 0.9);
        p.smile = 0.3 + 0.3 * clear;
        p.head = -2.0;
        let p = rig::alive(p, t, i as u32 + 11);
        kids.push((y, c.draw(at, &p, t)));
    }
    kids.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let kids: Vec<Svgr> = kids.into_iter().map(|(_, k)| k).collect();
    svgr!(<g>
        {street::defs()}
        {land::sky(smog, t)}
        <g opacity={clear}>{land::sky(day, t)}</g>
        {land::clouds(smog, t, 4, 40.0, 220.0, 4, 1.1)}
        {land::flock(200.0, 90.0, 1100.0, 150.0, 7, 16.0, t, 9, Bird::Sparrow, day)}
        {land::city(land::Era::Drowned, smog, t, 12, 520.0, 0.55, false)}
        {land::heap(470.0, 600.0, 900.0, 430.0, t, smog, 3, 0.48 * clear)}
        <rect x="-20" y="590" width="1660" height="230" fill={mix("#5c574a", "#6f8a4a", clear)} />
        <rect x="-20" y="590" width="1660" height="230" fill="url(#hatch-1)" opacity="0.25" />
        {land::grass(-20.0, 1640.0, 600.0, 26.0, t, 31, day, 0.6)}
        <path d={format!("M-40 800 C300 760 700 700 {} {} L{} {} C700 712 300 790 -40 830 Z", n(door.x - 10.0), n(school.bottom() + 2.0), n(door.right() + 10.0), n(school.bottom() + 12.0))} fill="#c2ad83" stroke={INK} stroke-width="1.2" />
        {street::brick_wall(school, &street::RED, &light, 81)}
        {street::slate_roof(&roof, &light, 82, 0.0, "ch05-school-roof")}
        {street::window(Rect::new(school.x + 40.0, school.y + 60.0, 84.0, 110.0), &street::SIX_OVER_SIX, Glow::Warm(0.6), &light, 83, t)}
        {street::window(Rect::new(school.right() - 124.0, school.y + 60.0, 84.0, 110.0), &street::SIX_OVER_SIX, Glow::Warm(0.6), &light, 84, t)}
        {street::door(door, &DoorStyle { color: "#3d5a8a", panels: 4, fanlight: true, knocker: false, letterbox: false }, &light, 0.6, Glow::Warm(0.8), t)}
        <path d={format!("M{} {} h70 v-46 l-35 -26 l-35 26 Z", n(school.cx() - 35.0), n(school.y - 100.0))} fill="#e8dcc0" stroke={INK} stroke-width="1.6" />
        <g transform={format!("rotate({:.1} {} {})", (t * 5.0).sin() * 22.0 * ring, n(school.cx()), n(school.y - 142.0))}>
            <path d={format!("M{} {} v6 M{} {} Q{} {} {} {} Q{} {} {} {} Z", n(school.cx()), n(school.y - 142.0), n(school.cx() - 13.0), n(school.y - 110.0), n(school.cx() - 13.0), n(school.y - 136.0), n(school.cx()), n(school.y - 136.0), n(school.cx() + 13.0), n(school.y - 136.0), n(school.cx() + 13.0), n(school.y - 110.0))} fill={GOLD} stroke={INK} stroke-width="1.4" />
        </g>
        <path d={format!("M{} {} q8 8 0 16 M{} {} q12 14 0 28", n(school.cx() + 30.0), n(school.y - 132.0), n(school.cx() + 42.0), n(school.y - 138.0))} stroke={INK} stroke-width="1.6" fill="none" opacity={ring * (0.5 + 0.5 * (t * 5.0).cos().abs())} />
        <rect x={school.cx() - 70.0} y={school.y + 14.0} width="140" height="28" fill="#e8dcc0" stroke={INK} stroke-width="1.2" />
        <text x={school.cx()} y={school.y + 34.0} text-anchor="middle" font-family={SERIF_SC} font-size="17" letter-spacing="2" fill={INK}>"Erith School"</text>
        {teacher.draw(teacher_at, &tp, t)}
        <g transform={format!("translate({} {}) rotate({:.1})", n(bell_at.0), n(bell_at.1), swing)}>
            <path d="M0 0 v6 M-7 20 Q-7 6 0 6 Q7 6 7 20 Z" fill={GOLD} stroke={INK} stroke-width="1" />
        </g>
        {kids}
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

/// Shot C: a crystal sponge drinking the desert air; a drop at a time the jar beneath it
/// fills, and a girl kneels by it with her tin cup, and a seedling comes up beside her.
fn sponge(t: f32, a: &Art) -> Svgr<'static> {
    let b2 = a.beat(2);
    let s = Sky::Gold;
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
        let sz = 1.8 + 2.6 * life;
        let _ = write!(motes, "M{} {} m-{sz:.1} 0 a{sz:.1} {sz:.1} 0 1 0 {:.1} 0 a{sz:.1} {sz:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), sz * 2.0, sz * 2.0);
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
        let k = sprout * size;
        format!("M620 {} q{} {} {} {} q{} {} {} {} Z", n(y), n(side * 18.0 * k), n(-30.0 * k), n(side * 48.0 * k), n(-16.0 * k), n(-side * 24.0 * k), n(20.0 * k), n(-side * 48.0 * k), n(16.0 * k))
    };
    let stem_top = 712.0 - 100.0 * sprout;
    // the girl kneeling by the jar
    let girl = {
        let mut c = people::child(7);
        c.face.hat = Hat::Shawl;
        c.face.hat_color = "#c9b48a";
        c.outfit.coat_color = "#8a5a3a";
        c
    };
    let girl_at = Place::new(940.0, 722.0, 1.75).flip(true);
    let mut gp = rig::kneel();
    gp.head = 10.0 - 22.0 * ramp(t, b2 + 3.4, 1.0);
    gp.look = -0.3 + 0.5 * ramp(t, b2 + 3.4, 1.0);
    gp.smile = 0.2 + 0.5 * level;
    gp.brow = 0.4;
    let mut gp = rig::alive(gp, t, 6);
    gp.near_arm = girl.reach(girl_at, &gp, true, (842.0, 690.0));
    gp.near_arm.hand = Hand::Grip;
    let cup = girl.hand_at(girl_at, &gp, true);
    svgr!(<g>
        {land::sky(s, t)}
        {land::sun(1300.0, 170.0, 46.0, s, t)}
        {land::clouds(s, t, 7, 40.0, 160.0, 3, 0.9)}
        {land::desert(s, t, 3, 430.0)}
        <path d={motes} fill={CRYSTAL} opacity={0.8 * (1.0 - ramp(t, b2 + 5.5, 1.0))} />
        <ellipse cx="780" cy="716" rx="150" ry="14" fill="#5a3a1a" opacity="0.25" />
        <path d="M700 712 L730 470 M860 712 L830 470 M780 726 L780 500" stroke="#6b4a2e" stroke-width="6" />
        <path d="M690 470 H870 L856 490 H704 Z" fill="#8a6a3c" stroke={INK} stroke-width="2" />
        <path d="M756 490 H804 L786 512 H774 Z" fill="#9a9690" stroke={INK} stroke-width="1.5" />
        {framework(780.0, 352.0, 100.0, yaw, 0.38, wet)}
        {drops}
        <path d="M730 600 L732 712 Q780 724 828 712 L830 600 Z" fill="#dfe9ea" opacity="0.35" stroke={INK} stroke-width="2" />
        <path d={format!("M732 {} L732 712 Q780 724 828 712 L828 {} Q780 {} 732 {} Z", n(water_top), n(water_top), n(water_top + 8.0), n(water_top))} fill={WATER} opacity="0.85" />
        <path d="M740 612 V704" stroke="#ffffff" stroke-width="3" opacity="0.6" />
        <path d={format!("M620 714 Q626 {} 620 {}", n(712.0 - 60.0 * sprout), n(stem_top))} stroke={LEAF} stroke-width={3.0 + 3.0 * sprout} fill="none" stroke-linecap="round" opacity={ramp(sprout, 0.0, 0.05)} />
        <path d={leaf(1.0, 1.0, stem_top)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.4" opacity={ramp(sprout, 0.3, 0.2)} />
        <path d={leaf(-1.0, 0.85, stem_top + 26.0)} fill={LEAF_LIGHT} stroke="#2f5a22" stroke-width="1.4" opacity={ramp(sprout, 0.5, 0.2)} />
        {girl.draw(girl_at, &gp, t)}
        <path d={format!("M{} {} h18 l-2 16 h-14 Z", n(cup.0 - 9.0), n(cup.1 - 6.0))} fill="#a9b2b8" stroke={INK} stroke-width="1.2" />
    </g>)
}

/// Shot D: the solar paint spreading over the roofs of London, slate after slate; a painter
/// on the nearest roof with his pot and brush, the colour running away from him.
fn roofs(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let s = Sky::Day;
    let light = street::DAY;
    let zoom = 1.0 + 0.06 * progress(t, b3 - 1.2, 7.0);
    let cam = camera(zoom, 620.0, 560.0);
    // the painter kneels on the near roof, working from left to right
    let painter = {
        let mut c = people::townsperson(18);
        c.face.hat = Hat::Cap;
        c.face.hat_color = "#6f6a5c";
        c.outfit.coat = crate::cast::wear::Coat::Waistcoat;
        c
    };
    let painter_at = Place::new(520.0, 668.0, 1.7);
    let stroke = (t * 3.0).sin();
    let mut pp = rig::crouch();
    pp.lean = 30.0;
    pp.head = 24.0;
    pp.look = -0.5;
    pp.smile = 0.35;
    let mut pp = rig::alive(pp, t, 4);
    pp.near_arm = painter.reach(painter_at, &pp, true, (636.0 + 30.0 * stroke, 626.0 + 6.0 * stroke));
    pp.near_arm.hand = Hand::Grip;
    let brush = painter.hand_at(painter_at, &pp, true);
    // rows of roofs, far to near; each turns blue when the paint reaches it
    let mut rows = Vec::new();
    let rows_def: [(f32, f32, f32, f32, u64); 3] = [(330.0, 400.0, 150.0, 0.55, 10), (430.0, 520.0, 210.0, 0.78, 20), (560.0, 680.0, 330.0, 1.0, 30)];
    let mut k = 0;
    for (ridge, eave, w, depth, seed) in rows_def {
        let mut rng = Rng::new(seed);
        let mut x = -80.0 + rng.f() * 40.0;
        let mut parts = Vec::new();
        while x < 1700.0 {
            let ww = w * rng.range(0.8, 1.25);
            let poly = [(x, ridge + rng.range(-3.0, 3.0)), (x + ww, ridge + rng.range(-3.0, 3.0)), (x + ww, eave), (x, eave)];
            let mid = (x + ww * 0.5) / 1620.0;
            let d = 0.65 * mid + 0.35 * (1.0 - depth);
            let solar = ramp(t, b3 - 0.4 + d * 4.2, 1.0);
            parts.push(street::slate_roof(&poly, &light, seed * 31 + k, solar, &format!("ch05-roof-{k}")));
            if rng.f() < 0.55 {
                parts.push(street::chimney(x + ww * rng.range(0.25, 0.7), ridge + 4.0, 30.0 + 20.0 * depth, 34.0 + 30.0 * depth, 2 + (rng.next_u64() % 2) as u32, &light, seed + k, t, 0.0));
            }
            parts.push(svgr!(<rect x={x} y={eave} width={ww} height={40.0 * depth + 20.0} fill={mix("#8a7a64", "#c9b994", rng.f())} stroke={INK} stroke-width="1" />));
            k += 1;
            parts.push(svgr!(<path d={format!("M{} {} V{}", n(x), n(ridge - 4.0), n(eave + 40.0 * depth + 20.0))} stroke={INK} stroke-width="2.4" />));
            x += ww;
        }
        rows.push(svgr!(<g>{parts}<rect x="-80" y={eave + 40.0 * depth + 20.0} width="1800" height="16" fill="#2a2420" opacity="0.85" /></g>));
    }
    svgr!(<g>
        {street::defs()}
        {land::sky(s, t)}
        {land::sun(1420.0, 110.0, 34.0, s, t)}
        {land::clouds(s, t, 6, 40.0, 220.0, 5, 1.0)}
        <g transform={cam}>
            {land::city(land::Era::Old, s, t, 17, 320.0, 0.7, false)}
            {rows}
            {painter.draw(painter_at, &pp, t)}
            <path d={format!("M{} {} l-3 -26 h6 Z", n(brush.0), n(brush.1 + 6.0))} fill="#7a5a3a" stroke={INK} stroke-width="1" />
            <path d={format!("M{} {} l-6 12 h12 Z", n(brush.0), n(brush.1 + 6.0))} fill={SOLAR} stroke={INK} stroke-width="1" />
            <path d="M430 676 h40 l-4 -34 h-32 Z" fill="#8a8f96" stroke={INK} stroke-width="1.4" />
            <ellipse cx="450" cy="642" rx="16" ry="3.4" fill={SOLAR} />
            <path d="M432 650 q-6 6 -2 12" stroke={SOLAR} stroke-width="3" fill="none" />
        </g>
        <circle cx="1450" cy="120" r="300" fill="url(#glow-white)" opacity={0.3 * ramp(t, b3, 2.5)} />
    </g>)
}

/// Shot E: the living sea wall in a storm, struck and cracked, mending itself; when it stands
/// firm the sky clears and the people on the promenade cheer.
fn sea_wall(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let firm = cue(a, 4, 1);
    let clear = ramp(t, firm, 3.5);
    let heal = ease_in_out(progress(t, b4 + 0.8, firm - b4 + 0.4));
    let storm = Sky::Storm;
    let zoom = 1.0 + 0.08 * ease_in_out(progress(t, b4 - 0.6, 3.0)) - 0.08 * ease_in_out(progress(t, firm - 0.3, 3.0));
    let cam = camera(zoom, 760.0, 420.0);
    let top = 330.0;
    // townsfolk on the promenade behind the railing
    let mut folk = Vec::new();
    for (i, (x, seed, flip)) in [(380.0, 12_u64, false), (452.0, 33, false), (1030.0, 0, true), (1080.0, 34, true), (1150.0, 36, true), (1236.0, 39, true)].iter().enumerate() {
        let c = if *seed == 0 { people::child(5) } else { people::townsperson(*seed) };
        let at = Place::new(*x, top + 4.0, 0.9).flip(*flip);
        let cheer = ramp(t, firm + 0.4 + i as f32 * 0.25, 0.6);
        let mut p = rig::alive(rig::stand(), t, i as u32 + 3);
        p.head = -6.0 + 4.0 * (i % 2) as f32;
        p.smile = 0.1 + 0.6 * cheer;
        p.mouth = 0.35 * cheer;
        if i % 2 == 0 {
            let wave = (t * 7.0 + i as f32).sin() * 14.0 * cheer;
            p.near_arm = Arm { shoulder: lerp(6.0, 96.0, cheer), elbow: lerp(10.0, 70.0, cheer) + wave, wrist: 0.0, hand: if cheer > 0.5 { Hand::Open } else { Hand::Relaxed } };
        }
        folk.push(c.draw(at, &p, t));
    }
    svgr!(<g>
        {land::sky(storm, t)}
        <g opacity={clear}>{land::sky(Sky::Day, t)}</g>
        <g transform={cam}>
            <g opacity={1.0 - clear}>{land::overcast(storm, t, 9, 160.0)}</g>
            {land::clouds(storm, t, 9, 120.0, 230.0, 3, 1.1)}
            {folk}
            {land::sea_wall(-40.0, 1660.0, top, 650.0, t, storm, heal, 4)}
            {sea(t, 650.0, clear, firm)}
            <g opacity={1.0 - clear}>{land::rain(storm, t, 3, (-20.0, 0.0, 1660.0, 660.0), 0.25)}</g>
        </g>
        <circle cx="1250" cy="180" r="460" fill="url(#glow-gold)" opacity={0.35 * clear} />
    </g>)
}

/// Shot F: at the bench by daylight, Tally (fifteen now) sets the new sample on the balance;
/// Mr. Thrum, spectacles on, watches the beam; it is weighed, and found true.
fn bench(t: f32, a: &Art) -> Svgr<'static> {
    let m = Interior::Daylight;
    let w = WORKSHOP;
    let b5 = a.beat(5);
    let weighed = b5 + 2.7;
    let found = b5 + 3.87;
    let push = ease_in_out(progress(t, b5 - 1.2, 9.0));
    let cam = view(lerp(2.25, 2.45, push), (w.balance.0, 452.0), (810.0, 402.0));
    // Tally lays the sample in the right-hand pan, then stands back to watch
    let youth = TALLY_YOUTH;
    let youth_at = Place::new(w.balance.0 + 232.0, w.floor, BENCH * 1.02).flip(true);
    let lay = window(t, b5 + 0.4, b5 + 2.3, 0.6);
    let mut yp = rig::stand();
    yp.lean = 10.0 + 8.0 * lay;
    yp.head = 14.0;
    yp.look = -0.5;
    yp.smile = 0.1 + 0.6 * ramp(t, found + 0.3, 0.8);
    yp.brow = 0.2 + 0.3 * ramp(t, weighed, 0.6);
    yp.far_arm = Arm { shoulder: 8.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    let mut yp = rig::alive(yp, t, 12);
    let pan = (w.balance.0 + 88.0, w.bench.y - 92.0);
    let laid = youth.reach(youth_at, &yp, true, (pan.0 + 10.0, pan.1 - 8.0));
    yp.near_arm = crate::scenes::ch03::blend_arm(&Arm { shoulder: 14.0, elbow: 46.0, wrist: 4.0, hand: Hand::Relaxed }, &Arm { hand: Hand::Grip, wrist: 10.0, ..laid }, lay);
    let sample_hand = youth.hand_at(youth_at, &yp, true);
    let set_down = smooth(progress(t, b5 + 1.2, 0.5));
    let sample = (lerp(sample_hand.0, pan.0, set_down), lerp(sample_hand.1 + 4.0, pan.1 - 2.0, set_down));
    // Mr. Thrum, on the far side, leans in to read the beam, then straightens, smiling
    let thrum_at = Place::new(w.balance.0 - 252.0, w.floor, BENCH);
    let read = window(t, b5 + 1.6, found + 0.6, 0.6);
    let mut th = rig::stand();
    th.lean = 8.0 + 6.0 * read;
    th.head = 8.0 + 6.0 * read - 10.0 * ramp(t, found + 0.4, 0.8);
    th.look = -0.2 + 0.2 * read;
    th.smile = 0.25 + 0.55 * ramp(t, found + 0.2, 0.8);
    th.brow = 0.2 * read;
    th.mouth = talk(t, &[(found + 0.5, found + 1.2)]) * 0.6;
    th.near_arm = Arm { shoulder: 30.0, elbow: 60.0, wrist: 0.0, hand: Hand::Relaxed };
    th.far_arm = Arm { shoulder: 24.0, elbow: 70.0, wrist: 0.0, hand: Hand::Relaxed };
    let th = rig::alive(th, t, 5);
    let check = ease_out(progress(t, found, 0.7));
    let glow = ramp(t, found, 0.6);
    let cx = w.balance.0;
    let cy = w.bench.y - 216.0;
    let tick = format!(
        "M{} {} L{} {} L{} {}",
        n(cx - 22.0), n(cy - 2.0),
        n(cx - 22.0 + 16.0 * clamp01(check * 2.0)), n(cy - 2.0 + 17.0 * clamp01(check * 2.0)),
        n(cx - 6.0 + 38.0 * clamp01(check * 2.0 - 1.0)), n(cy + 15.0 - 50.0 * clamp01(check * 2.0 - 1.0))
    );
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a1d14" />
        <g transform={cam}>
            {shop::interior_back(m, t)}
            {THRUM.draw(thrum_at, &th, t)}
            {youth.draw(youth_at, &yp, t)}
            {shop::interior_front(m, t)}
            <g transform={format!("translate({} {})", n(sample.0), n(sample.1))}>
                <circle cx="0" cy="-8" r="24" fill="url(#glow-blue)" opacity="0.7" />
                <path d="M-8 0 L-10 -8 L-4 -17 L5 -17 L10 -8 L7 0 Z" fill="#7fc8f0" stroke={INK} stroke-width="0.9" />
                <path d="M-4 -17 L-1 -7 L7 0 M-1 -7 L-10 -8" stroke={INK} stroke-width="0.5" fill="none" />
            </g>
            {crate::scenes::ch03::overhand(&youth, youth_at, &yp, true)}
            {shop::interior_light(m, t)}
            <circle cx={cx} cy={cy} r="80" fill="url(#glow-green)" opacity={0.6 * glow} />
            <path d={tick} stroke="#1f7a12" stroke-width="7" stroke-linecap="round" stroke-linejoin="round" fill="none" opacity={glow} />
        </g>
    </g>)
}

/// The sea before the wall: heaving swells, foam riding them and spray thrown up against
/// the wall on each wave's beat, all moving smoothly in time.
fn sea(t: f32, top: f32, clear: f32, firm: f32) -> Svgr<'static> {
    let surface = |x: f32| top + 10.0 * (x * 0.012 - t * 1.6).sin() + 6.0 * (x * 0.031 + t * 1.1).sin();
    let mut water = format!("M-60 {}", n(surface(-60.0)));
    let mut x = -60.0;
    while x <= 1680.0 {
        let _ = write!(water, " L{} {}", n(x), n(surface(x)));
        x += 16.0;
    }
    water.push_str(" L1680 840 L-60 840 Z");
    let row_y = |row: usize, x: f32| {
        let r = row as f32;
        top + 26.0 + r * 36.0 * (1.0 + r * 0.3) + (5.0 + r * 3.5) * (x * 0.01 * (1.0 - 0.12 * r) - t * (1.2 + 0.2 * r) + r).sin()
    };
    let mut swells = String::new();
    let mut foam = String::new();
    for row in 0..4 {
        let mut x = -60.0;
        let _ = write!(swells, "M{} {}", n(x), n(row_y(row, x)));
        while x <= 1680.0 {
            x += 20.0;
            let _ = write!(swells, " L{} {}", n(x), n(row_y(row, x)));
        }
        swells.push(' ');
        for k in 0..9 {
            let len = 28.0 + 14.0 * row as f32;
            let x = (k as f32 * 197.0 + row as f32 * 61.0 + t * (36.0 + row as f32 * 14.0)).rem_euclid(1860.0) - 120.0;
            let y = row_y(row, x) - 2.0;
            let _ = write!(foam, "M{} {} q{} {} {} {} ", n(x), n(y), n(len * 0.5), n(-4.0 - row as f32), n(len), n(0.0));
        }
    }
    // spray against the wall: a burst at each of three places, every 3.2 s, harder once the
    // wall stands firm; each droplet swells in and fades out
    let mut spray = String::new();
    let power = 1.0 + 0.6 * ramp(t, firm, 1.0);
    for (site, x0) in [300.0_f32, 820.0, 1340.0].iter().enumerate() {
        let period = 3.2;
        let since = (t + site as f32 * 1.07).rem_euclid(period);
        let beat = ((t + site as f32 * 1.07) / period).floor();
        let mut rng = Rng::new(beat.max(0.0) as u64 * 7 + site as u64 * 131 + 5);
        for _ in 0..18 {
            let vx = rng.range(-90.0, 90.0);
            let vy = -rng.range(140.0, 360.0) * power;
            let x = x0 + rng.range(-60.0, 60.0) + vx * since;
            let y = top + vy * since + 330.0 * since * since;
            let r = rng.range(2.0, 5.5) * smooth(since / 0.25) * (1.0 - smooth((since - 1.2) / 0.8));
            if r > 0.2 && y < top + 4.0 {
                let _ = write!(spray, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
            }
        }
    }
    let deep = mix("#2c383d", "#2f5a6e", clear);
    let lit = mix("#5d6a6c", "#7fa7b8", clear);
    svgr!(<g>
        <defs>
            <linearGradient id="ch05-sea" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color={lit} />
                <stop offset="1" stop-color={deep} />
            </linearGradient>
        </defs>
        <path d={water.clone()} fill="url(#ch05-sea)" stroke={INK} stroke-width="1.6" />
        <path d={water} fill="url(#hatch-h)" opacity="0.18" />
        <path d={swells} stroke="#1d2629" stroke-width="1.4" fill="none" opacity="0.6" />
        <path d={foam} stroke="#eef2ee" stroke-width="2.6" fill="none" stroke-linecap="round" opacity="0.85" />
        <path d={spray} fill="#f4f7f2" opacity="0.9" />
    </g>)
}
