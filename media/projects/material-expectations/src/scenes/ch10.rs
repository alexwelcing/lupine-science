//! Chapter the Last: The Green Line.
//! The shop in the sunshine, its sign repainted, Tally grown at the door; foundling
//! apprentices who choose their own names while he chalks them up; Selenium on a sea wall
//! that heals itself, her plan in her hands; a grain of thallium in the flame, his face lit
//! green; the single line in the spectroscope that puts out leaves; the great balance under a
//! dreaming sky; and Tally at the door at dusk, looking up as the green line crosses the sky.
use super::cut;
use crate::book;
use crate::cast::face::Hat;
use crate::cast::people::{self, Character, Place, SELENIUM_GROWN, TALLY_MAN};
use crate::cast::rig::{self, Arm, Hand};
use crate::cast::wear::Coat;
use crate::lattice::{Lattice, Structure, glyph};
use crate::scenery::*;
use crate::sets::shop::{self, Exterior, Interior, FRONT, WORKSHOP};
use crate::sets::land::{self, Sky};
use crate::sets::street;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 7] = [
        (0.0, shop_front),
        (a.beat(1) - 0.3, workshop),
        (a.beat(2) - 0.3, sea_wall),
        (a.beat(3) - 0.3, flame),
        (cue(a, 3, 1) - 0.2, spectroscope),
        (a.beat(4) - 0.3, scale),
        (a.beat(5) - 0.4, door),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// Start (scene seconds) of caption cue `c` of narration line `line`.
fn cue(a: &Art, line: usize, c: usize) -> f32 {
    a.timing.lines.get(line).and_then(|l| l.cues.get(c)).map_or(a.timing.length, |cue| cue.start)
}

fn blend(a: Arm, b: Arm, k: f32) -> Arm {
    Arm {
        shoulder: lerp(a.shoulder, b.shoulder, k),
        elbow: lerp(a.elbow, b.elbow, k),
        wrist: lerp(a.wrist, b.wrist, k),
        hand: if k < 0.5 { a.hand } else { b.hand },
    }
}

/// A filled circle as a path fragment.
fn dot(d: &mut String, x: f32, y: f32, r: f32) {
    let _ = write!(d, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
}

/// A foundling apprentice of 2074: clean, aproned, varied by `i`.
fn apprentice(i: usize) -> Character {
    let mut c = people::child(5100 + i as u64 * 7);
    c.face.soot = 0.0;
    c.face.hat = Hat::None;
    c.outfit.patches = false;
    c.outfit.mittens = None;
    c.worn = false;
    if c.outfit.coat == Coat::Dress {
        c.outfit.extra = "#efe8d6";
    } else {
        c.outfit.coat = Coat::Waistcoat;
        c.outfit.shirt = "#efe8d6";
        c.outfit.waistcoat = *["#3e5c7c", "#7a3a2a", "#4f5a44"].get(i % 3).unwrap_or(&"#3e5c7c");
        c.outfit.extra = "#8a6a44";
    }
    c
}

// ---------------------------------------------------------------------- the shop front

/// People passing along the pavement in front of the shop.
fn passers_by(t: f32, ground: f32, scale: f32) -> Vec<Svgr<'static>> {
    // (seed, x at t = 0, speed in px/s; negative walks left)
    let walkers: [(u64, f32, f32); 4] = [(7401, 360.0, 44.0), (7402, 1480.0, -38.0), (7408, 1760.0, -50.0), (7404, -160.0, 56.0)];
    let mut out = Vec::new();
    for (seed, x0, v) in walkers.iter() {
        let x = x0 + v * t;
        if !(-120.0..=1740.0).contains(&x) {
            continue;
        }
        let c = people::townsperson(*seed);
        let stride = 0.8;
        let phase = (v.abs() * t) / (68.0 * stride * scale) * std::f32::consts::TAU + *seed as f32;
        let p = rig::alive(rig::walk(phase, stride), t, *seed as u32);
        out.push(c.draw(Place::new(x, ground, scale).flip(*v < 0.0), &p, t));
    }
    // a child bowling a hoop
    let kid = apprentice(9);
    let kx = -80.0 + 92.0 * t;
    if (-120.0..=1740.0).contains(&kx) {
        let phase = t * 9.0;
        let mut p = rig::walk(phase, 1.2);
        p.lean = 10.0;
        p.smile = 0.8;
        p.near_arm = Arm { shoulder: 40.0, elbow: 30.0, wrist: 0.0, hand: Hand::Grip };
        let p = rig::alive(p, t, 77);
        let at = Place::new(kx, ground + 6.0, scale * 0.95);
        let hand = kid.hand_at(at, &p, true);
        let hoop = (kx + 60.0 * scale, ground + 6.0 - 26.0 * scale);
        let spin = t * 300.0;
        out.push(svgr!(<g>
            {kid.draw(at, &p, t)}
            <path d={format!("M{} {} L{} {}", n(hand.0), n(hand.1), n(hoop.0 - 4.0), n(hoop.1 + 6.0))} stroke="#5a3f28" stroke-width="2" />
            <g transform={format!("rotate({} {} {})", n(spin), n(hoop.0), n(hoop.1))}>
                <circle cx={hoop.0} cy={hoop.1} r={26.0 * scale} fill="none" stroke="#8a5a2a" stroke-width="3" />
                <path d={format!("M{} {} h{}", n(hoop.0 - 26.0 * scale), n(hoop.1), n(52.0 * scale))} stroke="#8a5a2a" stroke-width="0.8" opacity="0.5" />
            </g>
        </g>));
    }
    out
}

fn shop_front(t: f32, a: &Art) -> Svgr<'static> {
    let push = lerp(1.08, 1.55, ease_in_out(progress(t, 0.0, a.beat(1) + 0.4)));
    let cam = camera(push, 1000.0, 540.0);
    // Tally in the doorway: checks Mr. Thrum's watch, puts it away, looks up at the sign
    let up = ease_in_out(progress(t, 4.0, 1.2));
    let scale = 0.94;
    let at = Place::new(FRONT.threshold.0 - 6.0, FRONT.threshold.1, scale).flip(true);
    let mut p = rig::stand();
    p.head = 16.0 - 40.0 * up;
    p.look = -0.6 + 1.3 * up;
    p.smile = 0.2 + 0.6 * ramp(t, 5.0, 1.0);
    p.brow = 0.3 * up;
    p.near_arm = blend(Arm { shoulder: 18.0, elbow: 104.0, wrist: -14.0, hand: Hand::Grip }, Arm { shoulder: 4.0, elbow: 12.0, wrist: 4.0, hand: Hand::Relaxed }, up);
    p.far_arm = Arm { shoulder: -8.0, elbow: 20.0, wrist: 0.0, hand: Hand::Relaxed };
    let p = rig::alive(p, t, 101);
    let watch = TALLY_MAN.hand_at(at, &p, true);
    let watch_on = 1.0 - ramp(t, 4.0, 0.5);
    let cat_tail = (t * 1.3).sin() * 6.0;
    svgr!(<g>
        <g transform={cam}>
            {shop::exterior(Exterior::Sunny2074, t)}
            <g transform={format!("translate({} {})", n(FRONT.door.x - 40.0), n(FRONT.ground))}>
                <path d={format!("M-18 0 C-20 -12 -5 -17 8 -14 C17 -12 21 -5 20 0 Z M16 -12 L19 -20 L23 -12 Z M11 -13 L13 -20 L18 -14 Z M-18 -3 C-30 -3 -33 {} -28 {}", n(-8.0 + cat_tail * 0.5), n(-13.0 + cat_tail))} fill="#3a2a1c" stroke={INK} stroke-width="1" />
            </g>
            {TALLY_MAN.draw(at, &p, t)}
            <g opacity={watch_on}>
                <circle cx={watch.0} cy={watch.1} r="3.6" fill={GOLD} stroke={INK} stroke-width="0.8" />
                <circle cx={watch.0} cy={watch.1} r="2.2" fill="#f6efd8" />
            </g>
            {passers_by(t, FRONT.ground, 0.92)}
            {shop::exterior_front(Exterior::Sunny2074, t)}
        </g>
    </g>)
}

// ------------------------------------------------------------------------ the workshop

const NAMES: [&str; 5] = ["Ada", "Kit", "Moss", "Wren", "Juniper"];

/// The slate the apprentices' names go on, hung over the bench.
const SLATE: (f32, f32, f32, f32) = (812.0, 104.0, 244.0, 368.0);

fn workshop(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let push = lerp(1.02, 1.12, ease_in_out(progress(t, b1 - 1.4, 7.0)));
    let (sx, sy, sw, sh) = SLATE;
    let name_x = sx + 104.0;
    let base = |i: usize| sy + 196.0 + i as f32 * 36.0;
    let start = |i: usize| b1 + 0.9 + i as f32 * 0.75;
    let width_of = |i: usize| NAMES[i].len() as f32 * 15.0 + 14.0;
    let mut names = Vec::new();
    for (i, name) in NAMES.iter().enumerate() {
        let r = ease_in_out(progress(t, start(i), 0.65));
        if r <= 0.0 {
            continue;
        }
        let width = width_of(i);
        let id = format!("ch10-name-{i}");
        names.push(svgr!(<g>
            <clipPath id={id.clone()}><rect x={name_x - 6.0} y={base(i) - 32.0} width={(width + 12.0) * r} height="44" /></clipPath>
            <text x={name_x} y={base(i)} font-family={SCRIPT} font-size="32" fill="#f2f0e6" clip-path={format!("url(#{id})")}>{name.to_string()}</text>
        </g>));
    }
    // Tally at the slate, chalk in hand
    let tally_at = Place::new(1086.0, 830.0, 3.0).flip(true);
    let mut tp = rig::stand();
    tp.lean = 10.0;
    tp.head = -10.0;
    tp.look = 0.3;
    tp.smile = 0.4 + 0.4 * ramp(t, start(4) + 0.7, 0.8);
    tp.near_arm.hand = Hand::Grip;
    tp.near_arm.wrist = -20.0;
    let rest = Arm { shoulder: 30.0, elbow: 60.0, wrist: -10.0, hand: Hand::Grip };
    let writing = ramp(t, start(0) - 1.1, 0.7) * (1.0 - ramp(t, start(4) + 0.75, 0.8));
    // the chalk runs along each name, then sweeps back to the start of the next line
    let line_start = |i: usize| (name_x + 4.0, base(i) - 10.0);
    let along = |i: usize| {
        let r = ease_in_out(progress(t, start(i), 0.65));
        (lerp(line_start(i).0, name_x + width_of(i), r), base(i) - 10.0 + (r * std::f32::consts::PI * 3.0).sin() * 4.0)
    };
    let target = {
        let mut p = line_start(0);
        for i in 0..NAMES.len() {
            if t >= start(i) - 0.2 {
                p = along(i);
            }
        }
        for i in 1..NAMES.len() {
            let k = ease_in_out(progress(t, start(i) - 0.2, 0.25));
            if k > 0.0 && k < 1.0 {
                let (a, b) = (along(i - 1), along(i));
                p = (lerp(a.0, b.0, k), lerp(a.1, b.1, k));
            }
        }
        p
    };
    let reaching = TALLY_MAN.reach(tally_at, &tp, true, target);
    tp.near_arm = blend(rest, reaching, writing);
    tp.far_arm = Arm { shoulder: -6.0, elbow: 24.0, wrist: 0.0, hand: Hand::Relaxed };
    let tp = rig::alive(tp, t, 61);
    let chalk_hand = TALLY_MAN.hand_at(tally_at, &tp, true);
    // the apprentices, each putting up a hand when it is their turn to say their name
    let spots: [(f32, bool); 5] = [(250.0, false), (360.0, false), (470.0, false), (582.0, false), (1330.0, true)];
    let mut kids = Vec::new();
    for (i, (x, flip)) in spots.iter().enumerate() {
        let c = apprentice(i);
        let at = Place::new(*x, 812.0 + (i % 2) as f32 * 8.0, 2.42).flip(*flip);
        let turn = ramp(t, start(i) - 0.9, 0.45) * (1.0 - ramp(t, start(i) + 0.5, 0.7));
        let named = ramp(t, start(i) + 0.6, 0.5);
        let mut p = rig::stand();
        p.head = -10.0 + 4.0 * (t * 0.8 + i as f32).sin();
        p.look = 0.35;
        p.smile = 0.3 + 0.6 * named;
        p.mouth = 0.4 * turn * (0.5 + 0.5 * (t * 9.0).sin()).max(0.0);
        p.brow = 0.4 * turn;
        p.lean = -3.0 * turn;
        let down = Arm { shoulder: 6.0 + (i as f32) * 2.0, elbow: 14.0, wrist: 0.0, hand: Hand::Relaxed };
        let up = Arm { shoulder: 166.0 + 6.0 * (t * 7.0 + i as f32).sin(), elbow: 8.0, wrist: 0.0, hand: Hand::Open };
        p.near_arm = blend(down, up, turn);
        p.far_arm = Arm { shoulder: -4.0, elbow: 18.0, wrist: 0.0, hand: Hand::Relaxed };
        let p = rig::alive(p, t, 70 + i as u32);
        kids.push(c.draw(at, &p, t));
    }
    let doodle = format!(
        "M{0} {1} h84 M{2} {1} v-58 M{3} {4} h40 M{0} {1} l-12 26 h24 Z M{5} {1} l-12 26 h24 Z M{2} {6} l-8 0",
        n(sx + 120.0), n(sy + 112.0), n(sx + 162.0), n(sx + 142.0), n(sy + 54.0), n(sx + 204.0), n(sy + 54.0)
    );
    let mut lattice_d = String::new();
    for i in 0..3 {
        for j in 0..3 {
            dot(&mut lattice_d, sx + 34.0 + i as f32 * 22.0, sy + 66.0 + j as f32 * 22.0, 4.0);
        }
    }
    svgr!(<g>
        <g transform={camera(push, 900.0, 470.0)}>
            {shop::interior_back(Interior::Sunny2074, t)}
            <rect x={sx - 10.0} y={sy - 10.0} width={sw + 20.0} height={sh + 20.0} fill="#6b4a2e" stroke={INK} stroke-width="1.5" />
            <rect x={sx} y={sy} width={sw} height={sh} fill="#2f3b33" />
            <rect x={sx} y={sy} width={sw} height={sh} fill="url(#hatch-light)" opacity="0.08" />
            <path d={format!("M{} {} C{} {} {} {} {} {}", n(sx + 10.0), n(sy + 60.0), n(sx + 80.0), n(sy + 80.0), n(sx + 160.0), n(sy + 40.0), n(sx + 230.0), n(sy + 70.0))} stroke="#f2f0e6" stroke-width="8" opacity="0.05" fill="none" />
            <text x={sx + 14.0} y={sy + 36.0} font-family={SCRIPT} font-size="24" fill="#eae6dc" opacity="0.92">"Choose your own name:"</text>
            <path d={format!("M{} {} h{}", n(sx + 14.0), n(sy + 44.0), n(sw - 40.0))} stroke="#eae6dc" stroke-width="1" opacity="0.6" />
            <path d={doodle} stroke="#eae6dc" stroke-width="2" fill="none" opacity="0.55" />
            <path d={lattice_d} fill="#eae6dc" opacity="0.5" />
            <path d={format!("M{0} {1} h44 M{0} {2} h44 M{0} {3} h44 M{4} {5} v44 M{6} {5} v44 M{7} {5} v44", n(sx + 34.0), n(sy + 66.0), n(sy + 88.0), n(sy + 110.0), n(sx + 34.0), n(sy + 66.0), n(sx + 56.0), n(sx + 78.0))} stroke="#eae6dc" stroke-width="1.2" opacity="0.4" />
            {names}
            <rect x={sx + 6.0} y={sy + sh + 10.0} width={sw - 12.0} height="7" fill="#6b4a2e" stroke={INK} stroke-width="0.8" />
            <rect x={sx + 40.0} y={sy + sh + 5.0} width="14" height="5" fill="#f4f0e6" />
            {shop::interior_front(Interior::Sunny2074, t)}
            {kids}
            {TALLY_MAN.draw(tally_at, &tp, t)}
            <path d={format!("M{} {} l-6 -10", n(chalk_hand.0), n(chalk_hand.1))} stroke="#f4f0e6" stroke-width="4" stroke-linecap="round" />
            {shop::interior_light(Interior::Sunny2074, t)}
        </g>
    </g>)
}

// ------------------------------------------------------------------------- the sea wall

fn sea_wall(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Day;
    let b2 = a.beat(2);
    let heal_t = cue(a, 2, 1) - 0.2;
    let heal = ease_in_out(progress(t, heal_t, 2.6));
    let push = lerp(1.0, 1.08, ease_in_out(progress(t, b2 - 0.4, 9.5)));
    let deck = 452.0;
    // Selenium with her plan, and Tally beside her
    let sel = SELENIUM_GROWN;
    let sel_at = Place::new(640.0, deck + 2.0, 2.18);
    let looks_up = ease_in_out(progress(t, b2 + 2.4, 0.8));
    let points = ease_in_out(progress(t, heal_t - 0.4, 0.7));
    let mut sp = rig::stand();
    sp.lean = 4.0;
    sp.head = lerp(18.0, -4.0, looks_up) + 26.0 * points;
    sp.look = lerp(-0.5, 0.1, looks_up) - 0.7 * points;
    sp.smile = 0.2 + 0.7 * ramp(t, b2 + 4.6, 1.0);
    sp.mouth = 0.25 * window(t, b2 + 4.8, b2 + 5.8, 0.3);
    sp.brow = 0.3 * looks_up;
    sp.near_arm.hand = Hand::Grip;
    sp.far_arm.hand = Hand::Grip;
    let holding_near = sel.reach(sel_at, &sp, true, (sel_at.x + 70.0, deck - 238.0));
    let holding_far = sel.reach(sel_at, &sp, false, (sel_at.x + 50.0, deck - 252.0));
    let pointing = Arm { shoulder: 30.0, elbow: 12.0, wrist: 0.0, hand: Hand::Grip };
    sp.near_arm = blend(holding_near, pointing, points);
    sp.far_arm = blend(holding_far, Arm { shoulder: 4.0, elbow: 20.0, wrist: 0.0, hand: Hand::Relaxed }, points);
    let sp = rig::alive(sp, t, 81);
    let hn = sel.hand_at(sel_at, &sp, true);
    let hf = sel.hand_at(sel_at, &sp, false);
    let sheet_on = 1.0 - points;
    let sheet = format!(
        "M{} {} L{} {} L{} {} L{} {} Z",
        n(hf.0 - 6.0), n(hf.1 - 38.0), n(hn.0 + 10.0), n(hn.1 - 30.0), n(hn.0 + 10.0), n(hn.1 + 16.0), n(hf.0 - 6.0), n(hf.1 + 12.0)
    );
    let sketch = format!(
        "M{} {} q14 -30 30 -32 M{} {} h40 M{} {} v-20",
        n(hf.0 + 2.0), n(hf.1 + 2.0), n(hf.0 + 2.0), n(hf.1 + 2.0), n(hf.0 + 32.0), n(hf.1 + 2.0)
    );
    let roll_dir = (30.0_f32 + 12.0).to_radians();
    let roll_end = (hn.0 + roll_dir.sin() * 70.0, hn.1 + roll_dir.cos() * 70.0);
    let roll = format!("M{} {} L{} {}", n(hn.0 - roll_dir.sin() * 16.0), n(hn.1 - roll_dir.cos() * 16.0), n(roll_end.0), n(roll_end.1));
    let him_at = Place::new(910.0, deck + 4.0, 2.1).flip(true);
    let mut tp = rig::stand();
    tp.lean = 3.0;
    tp.head = 6.0 + 20.0 * points;
    tp.look = -0.1 - 0.6 * points;
    tp.smile = 0.3 + 0.6 * ramp(t, b2 + 3.0, 1.0);
    tp.near_arm = Arm { shoulder: -26.0, elbow: 52.0, wrist: 0.0, hand: Hand::Relaxed };
    tp.far_arm = Arm { shoulder: -22.0, elbow: 48.0, wrist: 0.0, hand: Hand::Relaxed };
    let tp = rig::alive(tp, t, 82);
    // the sea breaking along the wall's foot
    let mut foam = Vec::new();
    for i in 0..6 {
        let phase = (t * 0.38 + i as f32 / 6.0 + (i % 2) as f32 * 0.37).rem_euclid(1.0);
        let x = 140.0 + i as f32 * 260.0;
        let r = 26.0 + phase * 70.0;
        let o = (1.0 - phase) * smooth(phase * 5.0);
        foam.push(svgr!(<g opacity={o * 0.85}>
            <circle cx={x} cy={700.0 - phase * 110.0} r={r * 0.6} fill="#ffffff" />
            <circle cx={x - 40.0} cy={712.0 - phase * 70.0} r={r * 0.45} fill="#f2fbff" />
            <circle cx={x + 34.0} cy={706.0 - phase * 140.0} r={r * 0.35} fill="#ffffff" />
        </g>));
    }
    svgr!(<g>
        {land::sky(sky, t)}
        {land::sun(1380.0, 110.0, 34.0, sky, t)}
        {land::clouds(sky, t, 21, 30.0, 200.0, 5, 1.1)}
        <g transform={camera(push, 780.0, 420.0)}>
            {land::city(land::Era::Mended, sky, t, 91, 380.0, 0.8, false)}
            {land::sea_wall(-40.0, 1660.0, deck, 690.0, t, sky, heal, 4)}
            {sel.draw(sel_at, &sp, t)}
            <g opacity={sheet_on}>
                <path d={sheet} fill="#dfe8ee" stroke={INK} stroke-width="1.5" />
                <path d={sketch} stroke="#3e6b9a" stroke-width="1.6" fill="none" />
            </g>
            <path d={roll.clone()} stroke="#dfe8ee" stroke-width="9" stroke-linecap="round" opacity={points} />
            <path d={roll} stroke={INK} stroke-width="1" fill="none" opacity={points} />
            {TALLY_MAN.draw(him_at, &tp, t)}
            {water(690.0, t, "water-day", "#e6f3f8", &[(1380.0, "#fff1c9")])}
            <path d="M-40 692 H1660" stroke="#f4f1e8" stroke-width="5" opacity="0.7" />
            {foam}
        </g>
        {land::flock(200.0, 60.0, 900.0, 150.0, 5, 24.0, t, 7, land::Bird::Gull, sky)}
    </g>)
}

// ---------------------------------------------------------------------------- the flame

/// A Bunsen flame standing on (x, y), `k` its size; `green` turns it from blue to
/// thallium's green.
fn flame_svg(x: f32, y: f32, k: f32, t: f32, green: f32) -> Svgr<'static> {
    let h = (160.0 + noise(t * 8.0, 4) * 10.0 + green * 40.0) * k;
    let w = (26.0 + green * 12.0) * k;
    let sway = noise(t * 3.0, 9) * 6.0 * k;
    let outer = format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
        n(x - w), n(y), n(x - w * 1.2), n(y - h * 0.45), n(x + sway - 8.0 * k), n(y - h * 0.8), n(x + sway), n(y - h),
        n(x + sway + 8.0 * k), n(y - h * 0.8), n(x + w * 1.2), n(y - h * 0.45), n(x + w), n(y)
    );
    let ih = (60.0 + noise(t * 10.0, 5) * 4.0) * k;
    let inner = format!("M{} {} Q{} {} {} {} Q{} {} {} {} Z", n(x - 10.0 * k), n(y), n(x), n(y - ih * 2.0), n(x + 10.0 * k), n(y), n(x), n(y + 4.0 * k), n(x - 10.0 * k), n(y));
    svgr!(<g>
        <circle cx={x} cy={y - h * 0.5} r={(240.0 + 160.0 * green) * k} fill="url(#glow-green)" opacity={green * 0.9} />
        <circle cx={x} cy={y - h * 0.4} r={170.0 * k} fill="url(#glow-blue)" opacity={(1.0 - green) * 0.5} />
        <path d={outer} fill={mix("#5a8cff", THALLIUM, green)} opacity="0.6" />
        <path d={inner} fill={mix("#cfe6ff", "#e6ffd9", green)} opacity="0.9" />
    </g>)
}

fn flame(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let reach = ease_in_out(progress(t, b3 + 0.6, 1.4));
    let green = ease_out(progress(t, b3 + 2.4, 0.9));
    let push = lerp(2.2, 2.42, ease_in_out(progress(t, b3 - 0.6, 6.5)));
    let nozzle = (WORKSHOP.burner.0, WORKSHOP.bench.y - 60.0);
    let loop_at = (lerp(nozzle.0 - 34.0, nozzle.0 - 2.0, reach), lerp(nozzle.1 - 12.0, nozzle.1 - 30.0, reach));
    let at = Place::new(846.0, WORKSHOP.floor, 2.25);
    let mut p = rig::stand();
    p.lean = 10.0;
    p.head = 12.0 - 6.0 * green;
    p.look = -0.3;
    p.brow = 0.5 * green;
    p.smile = 0.2 + 0.6 * ramp(t, b3 + 3.0, 1.0);
    p.near_arm.hand = Hand::Grip;
    p.near_arm.wrist = 20.0;
    let hand_target = (loop_at.0 - 60.0, loop_at.1 + 10.0);
    p.near_arm = TALLY_MAN.reach(at, &p, true, hand_target);
    p.far_arm = TALLY_MAN.reach(at, &p, false, (930.0, WORKSHOP.bench.y - 4.0));
    p.far_arm.hand = Hand::Open;
    let p = rig::alive(p, t, 91);
    let hand = TALLY_MAN.hand_at(at, &p, true);
    let face = at.to_plate((14.0, -170.0));
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#14110d" />
        <g transform={camera(push, 980.0, 430.0)}>
            {shop::interior_back(Interior::Lamplight, t)}
            {TALLY_MAN.draw(at, &p, t)}
            {shop::interior_front(Interior::Lamplight, t)}
            <path d={format!("M{} {} L{} {}", n(hand.0), n(hand.1), n(loop_at.0 - 6.0), n(loop_at.1))} stroke="#c9c2b4" stroke-width="1.6" />
            {flame_svg(nozzle.0, nozzle.1, 0.42, t, green)}
            <circle cx={loop_at.0} cy={loop_at.1} r="5" fill="none" stroke="#e8e4dc" stroke-width="1.4" />
            <circle cx={loop_at.0} cy={loop_at.1} r="2" fill={mix("#cfd6d0", THALLIUM, green)} />
            {shop::interior_light(Interior::Lamplight, t)}
            <circle cx={nozzle.0} cy={nozzle.1 - 40.0} r="300" fill="url(#glow-green)" opacity={0.45 * green} />
            <circle cx={face.0} cy={face.1} r="100" fill="url(#glow-green)" opacity={0.32 * green} />
        </g>
    </g>)
}

// ---------------------------------------------------------------------- the spectroscope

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
            for m in 1..5 {
                if m != 0 {
                    let _ = write!(ticks, "M{} 600 v-4 ", n(x + m as f32 * 20.0));
                }
            }
        }
    }
    let top = cy - 170.0 * line;
    let leaf = |side: f32, at: f32, size: f32| {
        let s = sprout * size;
        let base = (lx, at);
        let tip = (lx + side * 54.0 * s, at - 26.0 * s);
        format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(base.0), n(base.1), n(base.0 + side * 22.0 * s), n(base.1 - 40.0 * s), n(tip.0), n(tip.1),
            n(base.0 + side * 34.0 * s), n(base.1 + 8.0 * s), n(base.0), n(base.1)
        )
    };
    let veins = format!(
        "M{0} {1} q{2} {3} {4} {5} M{0} {1} q{6} {3} {7} {5}",
        n(lx), n(top), n(20.0 * sprout), n(-16.0 * sprout), n(46.0 * sprout), n(-22.0 * sprout), n(-20.0 * sprout), n(-46.0 * sprout)
    );
    let curl = format!("M{} {} q{} {} {} {}", n(lx), n(top), n(-14.0 * sprout), n(-20.0 * sprout), n(-4.0 * sprout), n(-40.0 * sprout));
    let mut knurl = String::new();
    for i in 0..120 {
        let ang = i as f32 / 120.0 * std::f32::consts::TAU;
        let (s, co) = ang.sin_cos();
        let _ = write!(knurl, "M{} {} L{} {} ", n(cx + co * (r + 14.0)), n(cy + s * (r + 14.0)), n(cx + co * (r + 26.0)), n(cy + s * (r + 26.0)));
    }
    let mut specks = String::new();
    let mut rng = Rng::new(535);
    for _ in 0..14 {
        dot(&mut specks, cx + rng.range(-260.0, 260.0), cy + rng.range(-260.0, 260.0), rng.range(1.0, 2.6));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0b0a08" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.25" />
        <clipPath id="ch10-eye"><circle cx={cx} cy={cy} r={r} /></clipPath>
        <g clip-path="url(#ch10-eye)">
            <rect x={cx - r} y={cy - r} width={r * 2.0} height={r * 2.0} fill="#050505" />
            <rect x={cx - r} y={cy - 180.0} width={r * 2.0} height="360" fill="#0d0f12" />
            <path d={format!("M{} {} H{} M{} {} V{}", n(cx - r), n(cy), n(cx + r), n(cx), n(cy - r), n(cy + r))} stroke="#3a3a36" stroke-width="1" />
            <path d={ticks} stroke="#c9c4b4" stroke-width="2" />
            {labels}
            <text x={cx} y="662" text-anchor="middle" font-family={SERIF_SC} font-size="18" letter-spacing="3" fill="#8f8a7d">"wavelength, nm"</text>
            {if line > 0.001 { book::green_line_vertical(lx, cy, 340.0 * line, line) } else { Svgr::default() }}
            <g opacity={sprout}>
                <circle cx={lx} cy={top} r={(90.0 * sprout).max(0.01)} fill="url(#glow-green)" opacity="0.8" />
                <path d={curl} stroke={THALLIUM} stroke-width="4" fill="none" />
                <path d={leaf(1.0, top, 1.0)} fill={THALLIUM} stroke="#2f7a22" stroke-width="1.5" />
                <path d={leaf(-1.0, top, 1.0)} fill={LEAF_LIGHT} stroke="#2f7a22" stroke-width="1.5" />
                <path d={leaf(1.0, top + 70.0, 0.6)} fill={LEAF_LIGHT} stroke="#2f7a22" stroke-width="1.2" />
                <path d={leaf(-1.0, top + 120.0, 0.5)} fill={THALLIUM} stroke="#2f7a22" stroke-width="1.2" />
                <path d={veins} stroke="#2f7a22" stroke-width="1" fill="none" />
            </g>
            <path d={specks} fill="#8f8a7d" opacity="0.35" />
            <circle cx={cx} cy={cy} r={r} fill="url(#plate-vignette)" />
        </g>
        <path d={knurl} stroke="#3a2c18" stroke-width="3" />
        <circle cx={cx} cy={cy} r={r + 10.0} fill="none" stroke="#6b5127" stroke-width="22" />
        <circle cx={cx} cy={cy} r={r + 22.0} fill="none" stroke={INK} stroke-width="3" />
        <circle cx={cx} cy={cy} r={r} fill="none" stroke={INK} stroke-width="3" />
        <path d={format!("M{} {} A{} {} 0 0 1 {} {}", n(cx - r * 0.7), n(cy - r * 0.72), n(r), n(r), n(cx + r * 0.2), n(cy - r - 4.0))} stroke="#e6c98a" stroke-width="4" fill="none" opacity="0.35" />
        <text x="1310" y="200" font-family={SERIF} font-style="italic" font-size="30" fill="#b9b2a0" opacity={line}>"Tl · 535 nm"</text>
        <text x="1310" y="236" font-family={SERIF} font-size="18" fill="#8f8a7d" opacity={line}>"thallium, the green twig"</text>
    </g>)
}

// ---------------------------------------------------------------------- the great balance

fn scale(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let settle = ease_in_out(progress(t, b4 + 2.2, 2.0));
    let tilt = (1.0 - settle) * (5.0 * (t * 0.9).sin() + 2.0);
    let beam_y = 230.0;
    let (sa, ca) = tilt.to_radians().sin_cos();
    let end = |side: f32| (760.0 + side * 270.0 * ca, beam_y + side * 270.0 * sa);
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
    for i in 0..90 {
        let x = rng.range(0.0, 1620.0) + (t * rng.range(2.0, 6.0)).rem_euclid(40.0);
        let y = rng.range(20.0, 470.0) - (t * 3.0).rem_euclid(30.0) * rng.f();
        let s = rng.range(4.0, 11.0);
        let tw = 0.35 + 0.65 * (0.5 + 0.5 * (t * rng.range(1.0, 2.5) + i as f32).sin());
        let color = *rng.pick(&[CRYSTAL, "#f4fbff", "#f0c860", "#b9a4f0"]);
        dreams.push(glyph(x, y, s, t * rng.range(-0.3, 0.3) + rng.f() * 6.0, color, tw * 0.85));
    }
    let lattice = Lattice::new(Structure::RockSalt, 1);
    let small = lattice.draw(l.0, l.1 + 112.0, 46.0, t * 0.8, 0.5, &[CRYSTAL, "#f0c860"], "#f4fbff", 0.7, 1.0);
    // on the leads below, Tally and an apprentice look up at it; she points
    let kid = apprentice(1);
    let roof = 704.0;
    let kid_at = Place::new(1220.0, roof, 2.3).flip(true);
    let mut kp = rig::stand();
    kp.head = -26.0;
    kp.look = 0.9;
    kp.smile = 0.7;
    kp.mouth = 0.3 * window(t, b4 + 0.6, b4 + 2.0, 0.3);
    kp.near_arm = blend(Arm { shoulder: 10.0, elbow: 20.0, wrist: 0.0, hand: Hand::Relaxed }, Arm { shoulder: 148.0, elbow: 8.0, wrist: 0.0, hand: Hand::Point }, ease_in_out(progress(t, b4 + 0.2, 0.8)));
    let kp = rig::alive(kp, t, 93);
    let tally_at = Place::new(1312.0, roof + 4.0, 2.3).flip(true);
    let mut tp = rig::stand();
    tp.head = -22.0;
    tp.look = 0.8;
    tp.smile = 0.5 + 0.3 * settle;
    tp.near_arm = Arm { shoulder: 18.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    tp.far_arm = Arm { shoulder: 10.0, elbow: 20.0, wrist: 0.0, hand: Hand::Relaxed };
    let kj = rig::solve(&kid.build, &kp);
    let kid_shoulder = kid_at.to_plate((kj.shoulder.0 - 4.0, kj.shoulder.1 + kj.lift + 4.0));
    tp.near_arm = TALLY_MAN.reach(tally_at, &tp, true, kid_shoulder);
    tp.near_arm.hand = Hand::Open;
    let tp = rig::alive(tp, t, 94);
    let mut pots = String::new();
    for (i, x) in [140.0_f32, 168.0, 196.0, 470.0, 498.0].iter().enumerate() {
        let h = 30.0 + (i % 2) as f32 * 8.0;
        let _ = write!(pots, "M{} 620 v-{} h18 v{} Z ", n(*x), n(h), n(h));
    }
    let lamp = 0.9 + 0.1 * noise(t * 4.0, 12);
    svgr!(<g>
        {sky("sky-night", 0.2)}
        {stars(77, 120, t, (0.0, 0.0, 1620.0, 520.0), "#e9eef3")}
        {moon(1440.0, 110.0, 30.0, 0.8)}
        {dreams}
        {skyline(29, -40.0, 1680.0, 792.0, 250.0, Era::Mended, "#1b2430", LAMP, 0.55, t)}
        <path d="M720 792 L740 690 L780 690 L800 792 Z" fill={INK} />
        <path d="M750 690 L754 244 L766 244 L770 690 Z" fill={INK} />
        <circle cx="760" cy="228" r="16" fill={INK} />
        <path d="M760 212 L760 190" stroke={INK} stroke-width="4" />
        <path d={format!("M{} {} L{} {}", n(l.0), n(l.1), n(r.0), n(r.1))} stroke={INK} stroke-width="12" stroke-linecap="round" />
        <path d={pan(l)} stroke={INK} stroke-width="3" fill={INK} />
        <path d={pan(r)} stroke={INK} stroke-width="3" fill={INK} />
        {small}
        <path d={format!("M{} {} h52 l-8 -44 h-36 Z", n(r.0 - 26.0), n(r.1 + 150.0))} fill="#8a6a34" stroke={INK} stroke-width="2" />
        <text x={r.0} y={r.1 + 140.0} text-anchor="middle" font-family={SERIF_SC} font-size="15" fill="#f0e0b0">"Fact"</text>
        <path d="M100 620 H560 V812 H100 Z" fill="#20222c" stroke={INK} stroke-width="1.5" />
        <path d="M100 620 H560" stroke="#4a4a5a" stroke-width="3" />
        <path d={pots} fill="#6b4a3a" stroke={INK} stroke-width="1.2" />
        <path d="M980 812 L1000 700 L1640 700 L1640 812 Z" fill="#3a3a46" stroke={INK} stroke-width="2" />
        <path d="M1000 700 H1640" stroke="#6a6a7a" stroke-width="3" />
        <circle cx="1080" cy="660" r={160.0 * lamp} fill="url(#glow-lamp)" opacity="0.5" />
        <path d="M1070 700 v-48 h20 v48 Z" fill="#4a4a56" stroke={INK} stroke-width="1.5" />
        <rect x="1066" y="636" width="28" height="18" fill={LAMP} stroke={INK} stroke-width="1.5" />
        {kid.draw(kid_at, &kp, t)}
        {TALLY_MAN.draw(tally_at, &tp, t)}
        <rect x="980" y="560" width="660" height="252" fill="#0b1a33" opacity="0.18" />
    </g>)
}

// ------------------------------------------------------------------------------ the door

fn door(t: f32, a: &Art) -> Svgr<'static> {
    let b5 = a.beat(5);
    // Tally in his lit doorway at dusk. He looks up; the camera tilts with his look, up past
    // the sign and the roofs into the evening, where the green line crosses the sky.
    let up = ease_in_out(progress(t, b5 + 0.1, 1.0));
    // first a small tilt that keeps him in frame while he speaks, then, as his line ends, a
    // longer one that leaves him below and rises to the sign, the roofs and the sky
    let tilt1 = ease_in_out(progress(t, b5 + 0.2, 2.4));
    let tilt2 = ease_in_out(progress(t, b5 + 2.6, 3.4));
    let push = lerp(1.0, 1.05, ease_in_out(progress(t, b5 - 1.4, 7.5)));
    let lift = 110.0 + 70.0 * tilt1 + 120.0 * tilt2;
    let line = ease_in_out(progress(t, b5 + 1.4, 3.0));
    let scale = 0.94;
    let at = Place::new(FRONT.threshold.0 - 6.0, FRONT.threshold.1, scale).flip(true);
    let mut p = rig::stand();
    p.head = 6.0 - 38.0 * up;
    p.look = 0.9 * up;
    p.smile = 0.3 + 0.5 * ramp(t, b5 + 2.4, 1.2);
    p.brow = 0.3 * up;
    p.near_arm = Arm { shoulder: 6.0, elbow: 14.0, wrist: 2.0, hand: Hand::Relaxed };
    p.far_arm = Arm { shoulder: -8.0, elbow: 20.0, wrist: 0.0, hand: Hand::Relaxed };
    let p = rig::alive(p, t, 102);
    let fl = 0.92 + 0.08 * noise(t * 5.0, 7);
    let dr = FRONT.door;
    let spill = format!(
        "M{} {} L{} {} L{} {} L{} {} Z",
        n(dr.x + 4.0), n(FRONT.ground), n(dr.right() - 4.0), n(FRONT.ground),
        n(dr.right() + 80.0), n(FRONT.kerb + 60.0), n(dr.x - 70.0), n(FRONT.kerb + 60.0)
    );
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#121731" />
        <g transform={camera(push, 1011.0, 300.0)}>
            <g transform={format!("translate(0 {})", n(lift))}>
                {shop::exterior_with_sky(Exterior::Dusk2074, t, sky_line(line))}
                <g transform={super::ch07::facade_skew()}>
                    {street::door(dr, &street::DoorStyle { color: "#1f4a35", panels: 4, fanlight: false, knocker: true, letterbox: true }, &street::DUSK, 1.0, street::Glow::Warm(1.0), t)}
                </g>
                <path d={spill} fill="#ffd28a" opacity={0.22 * fl} />
                <circle cx={dr.cx()} cy={dr.cy() + 20.0} r={150.0 * fl} fill="url(#glow-lamp)" opacity="0.45" />
                {TALLY_MAN.draw(at, &p, t)}
                {shop::exterior_front(Exterior::Dusk2074, t)}
            </g>
        </g>
    </g>)
}

/// The green line in the evening sky: it rises out of the afterglow over the river, passes
/// behind the warehouses and arcs over the roofs, drawn as far as `k` (0..1), with a bright
/// head while it is still travelling.
fn sky_line(k: f32) -> Svgr<'static> {
    if k <= 0.001 {
        return Svgr::default();
    }
    let (p0, p1, p2) = ((-60.0_f32, 300.0_f32), (700.0_f32, -290.0_f32), (1720.0_f32, -60.0_f32));
    let at = |u: f32| {
        let v = 1.0 - u;
        (v * v * p0.0 + 2.0 * u * v * p1.0 + u * u * p2.0, v * v * p0.1 + 2.0 * u * v * p1.1 + u * u * p2.1)
    };
    let steps = 72;
    let mut d = String::new();
    for i in 0..=steps {
        let (x, y) = at(k * i as f32 / steps as f32);
        let _ = write!(d, "{}{} {} ", if i == 0 { "M" } else { "L" }, n(x), n(y));
    }
    let (hx, hy) = at(k);
    let travelling = 1.0 - ramp(k, 0.9, 0.1);
    svgr!(<g fill="none" stroke-linecap="round" stroke-linejoin="round">
        <path d={d.clone()} stroke="#5dd65a" stroke-width="34" opacity="0.10" />
        <path d={d.clone()} stroke="#6ee86a" stroke-width="13" opacity="0.30" />
        <path d={d.clone()} stroke="#b9ffb0" stroke-width="3.4" opacity="0.95" />
        <circle cx={hx} cy={hy} r={64.0 * travelling + 1.0} fill="url(#glow-green)" stroke="none" opacity={0.95 * travelling} />
        <circle cx={hx} cy={hy} r={5.0 * travelling + 0.1} fill="#eaffe4" stroke="none" opacity={travelling} />
    </g>)
}
