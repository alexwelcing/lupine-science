//! Section the third: The Assayer.
//! Lime Street Wharf at evening, where the porter of the Intake brings Tally to Mr. Thrum's
//! door; the narrow shop and its gilt motto; the night the machines began to dream, seen
//! from the roof; and Mr. Thrum at his bench, polishing his spectacles.
//!
//! The street and the workshop are the shared sets (`sets::shop`, `sets::street`,
//! `sets::land`); this file adds the people, their props and the dreaming sky, and holds
//! small helpers for staging the cast that sections four and five use too.
use super::cut;
use crate::cast::face::Hat;
use crate::cast::people::{Character, Place, PORTER, TALLY_BOY, THRUM};
use crate::cast::rig::{self, Arm, Hand, Leg, Pose};
use crate::cast::wear::{self, Coat};
use crate::lattice::{Lattice, Structure};
use crate::sets::land::{self, Sky};
use crate::sets::shop::{self, Exterior, Interior, FRONT, WORKSHOP};
use crate::sets::street::{self, Glow, Rect, Sash};
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;
use std::sync::LazyLock;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 5] = [
        (0.0, wharf),
        (cue(a, 0, 1), doorstep),
        (a.beat(1) + 0.4, facade),
        (a.beat(2) + 0.1, rooftop),
        (a.beat(4) - 0.2, polish),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// Start of caption cue `cue` of narration line `line`, in scene seconds.
pub(crate) fn cue(a: &Art, line: usize, cue: usize) -> f32 {
    a.timing.lines.get(line).and_then(|l| l.cues.get(cue)).map_or_else(|| a.beat(line), |c| c.start)
}

// Mr. Thrum's words, in scene seconds (measured from the pauses in the narration).
const THRUM_SPEAKS: [(f32, f32); 4] = [(39.28, 40.3), (43.61, 44.97), (45.45, 46.53), (46.7, 48.1)];

static ROCK_SALT: LazyLock<Lattice> = LazyLock::new(|| Lattice::new(Structure::RockSalt, 2));
static PEROVSKITE: LazyLock<Lattice> = LazyLock::new(|| Lattice::new(Structure::Perovskite, 1));
static BCC: LazyLock<Lattice> = LazyLock::new(|| Lattice::new(Structure::Bcc, 2));

/// An adult on the shop's pavement (about 170 units tall) and a little nearer the camera.
const STREET: f32 = 0.904;
const KERBSIDE: f32 = 0.93;
/// An adult in the workshop (about 420 units tall), and a little nearer.
pub(crate) const BENCH: f32 = 2.23;

// ------------------------------------------------------------------------ shot A: the wharf

/// Distance walked by `t` for a walk at `v0` that slows to a stop over the `ease` seconds
/// before `stop`; and the walking speed as a fraction of `v0`.
pub(crate) fn walked(t: f32, v0: f32, stop: f32, ease: f32) -> (f32, f32) {
    let t0 = stop - ease;
    if t < t0 {
        (v0 * t, 1.0)
    } else if t < stop {
        let u = t - t0;
        (v0 * (t0 + u - u * u / (2.0 * ease)), 1.0 - u / ease)
    } else {
        (v0 * (t0 + ease * 0.5), 0.0)
    }
}

/// The porter brings Tally along the wharf to the shop, where Mr. Thrum waits at his door
/// with a lantern.
fn wharf(t: f32, _a: &Art) -> Svgr<'static> {
    let m = Exterior::Evening2042;
    let flicker = 0.85 + 0.15 * noise(t * 6.0, 2);
    let push = ease_in_out(progress(t, 0.0, 6.6));
    let cam = view(lerp(1.3, 1.5, push), (lerp(700.0, 900.0, push), 560.0), (810.0, 470.0));
    // 520 units along the pavement, slowing to a stop at 6.1 s
    let (d, speed) = walked(t, 98.0, 6.1, 1.6);
    let k = 1.0 - speed;
    let tally = TALLY_BOY;
    let tally_at = Place::new(925.0 - 520.0 + d, 688.0, KERBSIDE);
    let porter_at = Place::new(tally_at.x - 56.0, 690.0, KERBSIDE);
    let mut tw = rig::walk(d / KERBSIDE / 88.0 * std::f32::consts::TAU + 0.6, 0.9);
    tw.head = 10.0;
    tw.look = -0.3;
    let mut ts = rig::stand();
    ts.head = lerp(6.0, -16.0, ramp(t, 6.0, 0.9));
    ts.look = lerp(-0.2, 0.6, ramp(t, 6.0, 0.9));
    let mut tp = rig::alive(blend(&tw, &ts, k), t, 3);
    // the bundle held to his chest in the far arm
    tp.far_arm = Arm { shoulder: 26.0, elbow: 96.0, wrist: -10.0, hand: Hand::Grip };
    let bundle_at = tally.hand_at(tally_at, &tp, false);
    let mut pw = rig::walk(d / KERBSIDE / 132.0 * std::f32::consts::TAU, 0.85);
    pw.lean = 4.0;
    let mut pp = rig::alive(blend(&pw, &rig::stand(), k), t, 9);
    pp.head = lerp(2.0, -6.0, k);
    // the porter's hand on the boy's shoulder, steering him
    let shoulder = joint(&tally, tally_at, &tp, |j| j.shoulder);
    pp.near_arm = PORTER.reach(porter_at, &pp, true, (shoulder.0 - 8.0, shoulder.1 + 1.5));
    pp.near_arm.hand = Hand::Open;
    pp.near_arm.wrist = 14.0;
    // Mr. Thrum on his step, lantern raised, bending to see the boy as he comes
    let thrum_at = Place::new(FRONT.threshold.0, FRONT.threshold.1, STREET).flip(true);
    let mut th = rig::stand();
    th.lean = lerp(5.0, 13.0, ramp(t, 4.6, 1.6));
    th.head = lerp(4.0, 16.0, ramp(t, 4.6, 1.6));
    th.look = -0.3;
    th.smile = 0.35 * ramp(t, 6.2, 1.0);
    th.far_arm = Arm { shoulder: 40.0 + 20.0 * ramp(t, 4.6, 1.6), elbow: 66.0 - 20.0 * ramp(t, 4.6, 1.6), wrist: -46.0, hand: Hand::Grip };
    th.near_arm = Arm { shoulder: 4.0, elbow: 14.0, wrist: 4.0, hand: Hand::Relaxed };
    let th = rig::alive(th, t, 5);
    let lamp_hand = THRUM.hand_at(thrum_at, &th, false);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2330" />
        <g transform={cam}>
            {shop::exterior(m, t)}
            {hand_lantern(lamp_hand.0, lamp_hand.1, STREET * 0.4, flicker)}
            {THRUM.draw(thrum_at, &th, t)}
            {tally.draw(tally_at, &tp, t)}
            {bundle(bundle_at.0, bundle_at.1 + 1.0, KERBSIDE)}
            {PORTER.draw(porter_at, &pp, t)}
            {shop::exterior_front(m, t)}
            <circle cx={lamp_hand.0} cy={lamp_hand.1 + 10.0} r="90" fill="url(#glow-lamp)" opacity={0.25 * flicker} />
        </g>
    </g>)
}

// --------------------------------------------------------------------- shot B: the doorstep

/// At the door: the old man bends with his lantern and holds out his hand, the boy looks up
/// and puts his own in it, and the porter presents him with a sweep of his hand.
fn doorstep(t: f32, a: &Art) -> Svgr<'static> {
    let m = Exterior::Evening2042;
    let b = cue(a, 0, 1);
    let flicker = 0.85 + 0.15 * noise(t * 6.0, 2);
    let push = ease_in_out(progress(t, b - 1.1, 5.5));
    let cam = view(lerp(2.6, 2.75, push), (950.0, 560.0), (810.0, 410.0));
    let tally = TALLY_BOY;
    let tally_at = Place::new(912.0, 688.0, KERBSIDE);
    let thrum_at = Place::new(FRONT.threshold.0, FRONT.threshold.1, STREET).flip(true);
    let porter_at = Place::new(848.0, 694.0, 0.95);
    // Mr. Thrum bends and holds out his hand
    let offer = ease_in_out(progress(t, b + 0.4, 1.2));
    let mut th = rig::stand();
    th.lean = 16.0 + 8.0 * offer;
    th.head = 14.0;
    th.look = -0.5;
    th.smile = 0.4 + 0.2 * ramp(t, b + 3.2, 0.8);
    th.brow = 0.3;
    th.far_arm = Arm { shoulder: 64.0, elbow: 46.0, wrist: -50.0, hand: Hand::Grip };
    let mut th = rig::alive(th, t, 5);
    // the boy looks up, hesitates, and puts his hand in the old man's
    let take = ease_in_out(progress(t, b + 2.3, 1.1));
    let mut tp = rig::stand();
    tp.head = -18.0;
    tp.look = 0.55;
    tp.brow = 0.5 - 0.3 * take;
    tp.smile = 0.2 * ramp(t, b + 3.4, 0.8);
    tp.far_arm = Arm { shoulder: -8.0, elbow: 18.0, wrist: 0.0, hand: Hand::Grip };
    let mut tp = rig::alive(tp, t, 3);
    // where the hands meet: the boy's arm nearly straight, a little below the line from his
    // shoulder to the old man's
    let ts = joint(&tally, tally_at, &tp, |j| j.shoulder);
    let hs = joint(&THRUM, thrum_at, &th, |j| j.shoulder);
    let ang = (hs.1 - ts.1).atan2(hs.0 - ts.0) + 0.3;
    let arm = (tally.build.upper_arm + tally.build.forearm) * KERBSIDE * 0.92;
    let meet = (ts.0 + ang.cos() * arm, ts.1 + ang.sin() * arm);
    let dist = (hs.0 - meet.0).hypot(hs.1 - meet.1).max(1.0);
    let back = ((hs.0 - meet.0) / dist, (hs.1 - meet.1) / dist);
    let reach = THRUM.reach(thrum_at, &th, true, (meet.0 + back.0 * 13.0, meet.1 + back.1 * 13.0));
    th.near_arm = blend_arm(&Arm { shoulder: 4.0, elbow: 14.0, wrist: 4.0, hand: Hand::Relaxed }, &Arm { wrist: -8.0, hand: Hand::Open, ..reach }, offer);
    let treach = tally.reach(tally_at, &tp, true, meet);
    tp.near_arm = blend_arm(&Arm { shoulder: 6.0, elbow: 12.0, wrist: 4.0, hand: Hand::Relaxed }, &Arm { wrist: 4.0, hand: Hand::Grip, ..treach }, take);
    let bundle_at = tally.hand_at(tally_at, &tp, false);
    // the porter presents the boy, then lets his hand fall
    let show = window(t, b + 1.4, b + 3.8, 0.5);
    let mut pp = rig::alive(rig::stand(), t, 9);
    pp.head = -4.0;
    let brim = joint(&PORTER, porter_at, &pp, |j| j.neck);
    let sweep = PORTER.reach(porter_at, &pp, true, (brim.0 + 16.0, brim.1 + 8.0));
    pp.near_arm = blend_arm(&Arm { shoulder: 10.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed }, &Arm { hand: Hand::Open, wrist: -10.0, ..sweep }, show);
    pp.far_arm = Arm { shoulder: 16.0, elbow: 40.0, wrist: 0.0, hand: Hand::Grip };
    let paper = PORTER.hand_at(porter_at, &pp, false);
    let lamp_hand = THRUM.hand_at(thrum_at, &th, false);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2330" />
        <g transform={cam}>
            {shop::exterior(m, t)}
            {hand_lantern(lamp_hand.0, lamp_hand.1, STREET * 0.4, flicker)}
            {THRUM.draw(thrum_at, &th, t)}
            {tally.draw(tally_at, &tp, t)}
            {bundle(bundle_at.0, bundle_at.1 + 1.0, KERBSIDE)}
            <g transform={format!("translate({} {}) rotate(-14) scale({})", n(paper.0 - 2.0), n(paper.1), 0.4)}>
                <path d="M-3 -2 h26 v34 h-26 Z" fill="#e9dcbc" stroke={INK} stroke-width="0.8" />
                <path d="M1 6 h18 M1 11 h16 M1 16 h18 M1 21 h12" stroke={INK_SOFT} stroke-width="0.6" />
                <circle cx="17" cy="27" r="3.2" fill={RED_INK} stroke={INK} stroke-width="0.5" />
            </g>
            {PORTER.draw(porter_at, &pp, t)}
            <circle cx={lamp_hand.0} cy={lamp_hand.1 + 8.0} r="110" fill="url(#glow-lamp)" opacity={0.3 * flicker} />
        </g>
        <rect x="-10" y="-10" width="420" height="812" fill="url(#ch03-shade-left)" />
        <defs>
            <linearGradient id="ch03-shade-left" x1="0" y1="0" x2="1" y2="0">
                <stop offset="0" stop-color="#141a22" stop-opacity="0.5" />
                <stop offset="1" stop-color="#141a22" stop-opacity="0" />
            </linearGradient>
        </defs>
    </g>)
}

// ---------------------------------------------------------------------- shot C: the façade

/// The whole narrow shop between its warehouses, then in to the gilt motto on the bow
/// window, which catches the light as it is read.
fn facade(t: f32, a: &Art) -> Svgr<'static> {
    let m = Exterior::Evening2042;
    let start = a.beat(1) + 0.4;
    let motto = cue(a, 1, 1);
    let u = ease_in_out(progress(t, start - 0.6, 5.8));
    let zoom = lerp(1.0, 3.5, u);
    let focus = (828.0, 472.0);
    let cam = view(zoom, focus, (lerp(focus.0, 810.0, u), lerp(focus.1, 400.0, u)));
    // a glint passing along the gilt letters as they are read
    let r = FRONT.bow_window;
    let size = street::fit_text(shop::MOTTO, r.w - 16.0, 14.0, 0.43);
    let p = progress(t, motto + 0.25, 1.7);
    let sweep = if t > motto + 0.2 && t < motto + 2.05 {
        let x = lerp(r.x - 10.0, r.right() + 10.0, p);
        svgr!(<g transform={format!("skewX(-1.0) translate({} 0)", n(FRONT.ground * 0.0175))}>
            <clipPath id="ch03-motto"><rect x={x - 22.0} y={r.y} width="44" height="22" /></clipPath>
            <text x={r.cx()} y={r.y + 15.5} text-anchor="middle" font-family={SERIF} font-style="italic" font-size={size} fill="#fff4cf" clip-path="url(#ch03-motto)">{shop::MOTTO}</text>
            <circle cx={x} cy={r.y + 11.0} r="26" fill="url(#glow-gold)" opacity={0.7 * (1.0 - (2.0 * p - 1.0).abs()).max(0.0).sqrt()} />
        </g>)
    } else {
        Svgr::default()
    };
    // the porter goes back along the wharf, alone
    let (d, _) = walked(t - start + 0.8, 62.0, 40.0, 1.0);
    let porter_at = Place::new(860.0 - d, 692.0, KERBSIDE).flip(true);
    let pp = rig::alive(rig::walk(d / KERBSIDE / 132.0 * std::f32::consts::TAU, 0.85), t, 9);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a2330" />
        <g transform={cam}>
            {shop::exterior(m, t)}
            {PORTER.draw(porter_at, &pp, t)}
            {shop::exterior_front(m, t)}
            {sweep}
        </g>
    </g>)
}

// ---------------------------------------------------------------------- shot D: the roof

/// The machines begin to dream: Mr. Thrum and Tally sit out on the leads of the shop among
/// the chimney pots, and the sky over the data halls across the river fills with imagined
/// crystals.
fn rooftop(t: f32, a: &Art) -> Svgr<'static> {
    let start = a.beat(2) + 0.1;
    let b3 = a.beat(3);
    let dream = 22.2;
    let shown = 0.03 + 0.22 * ease_in_out(progress(t, dream - 0.4, b3 - dream + 0.4)) + 0.75 * ease_in(progress(t, cue(a, 3, 1), a.beat_end(3) - cue(a, 3, 1) + 1.0));
    let pulse = ramp(t, b3, 2.0);
    let rush = ramp(t, cue(a, 3, 2), 2.0);
    let big = |k: usize| ramp(t, cue(a, 3, 1) + 0.6 + k as f32 * 1.9, 2.0);
    let pull = ease_in_out(progress(t, start - 1.1, 14.0));
    let cam = view(lerp(1.32, 1.05, pull), (1040.0, 540.0), (lerp(980.0, 1030.0, pull), lerp(570.0, 545.0, pull)));
    let flicker = 0.85 + 0.15 * noise(t * 5.0, 4);
    // Mr. Thrum sits on the leads; at "vast and patient minds" he points across the river
    let point = window(t, b3 - 0.2, cue(a, 3, 2) + 0.8, 0.8);
    let thrum_at = Place::new(1190.0, 628.0, 2.5).flip(true);
    let mut th = rig::sit();
    th.lean = -2.0;
    th.head = -16.0 - 10.0 * point;
    th.look = 0.45;
    th.smile = 0.25;
    th.near_leg = Leg { hip: 108.0, knee: 146.0, ankle: 0.0 };
    th.far_leg = Leg { hip: 100.0, knee: 136.0, ankle: 0.0 };
    th.far_arm = Arm { shoulder: 52.0, elbow: 30.0, wrist: 6.0, hand: Hand::Relaxed };
    th.near_arm = blend_arm(&Arm { shoulder: 48.0, elbow: 36.0, wrist: 4.0, hand: Hand::Relaxed }, &Arm { shoulder: 124.0, elbow: 6.0, wrist: 6.0, hand: Hand::Point }, ease_in_out(point));
    let th = rig::alive(th, t, 5);
    // Tally hugs his knees and stares, mouth open, as the sky fills
    let wonder = ramp(t, cue(a, 3, 1), 2.0);
    let tally = tally_bare();
    let tally_at = Place::new(930.0, 632.0, 2.55).flip(true);
    let mut tp = rig::sit();
    tp.lean = 4.0;
    tp.head = -28.0 - 8.0 * wonder;
    tp.look = 0.85;
    tp.brow = 0.3 + 0.5 * wonder;
    tp.mouth = 0.35 * wonder;
    tp.near_leg = Leg { hip: 116.0, knee: 154.0, ankle: 0.0 };
    tp.far_leg = Leg { hip: 110.0, knee: 150.0, ankle: 0.0 };
    tp.near_arm = Arm { shoulder: 58.0, elbow: 44.0, wrist: 6.0, hand: Hand::Grip };
    tp.far_arm = Arm { shoulder: 54.0, elbow: 50.0, wrist: 6.0, hand: Hand::Grip };
    let tp = rig::alive(tp, t, 3);
    let s = Sky::Night;
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0d121a" />
        {street::defs()}
        <g transform={cam}>
            {land::sky(s, t)}
            {land::moon(1450.0, 96.0, 26.0, 0.8)}
            {dream_field(t, shown, (-60.0, -90.0, 1760.0, 520.0), 470, 2061)}
            <g opacity={big(0)}>{ROCK_SALT.draw(250.0, 150.0, 36.0, t * 0.22, 0.5 + 0.1 * (t * 0.3).sin(), &[CRYSTAL, "#f3ead2"], "#9fd7f0", 0.45, 1.0)}</g>
            <g opacity={big(1)}>{PEROVSKITE.draw(1180.0, 130.0, 66.0, -t * 0.18 + 1.0, 0.4, &[CRYSTAL, LAMP, "#f3ead2"], "#9fd7f0", 0.45, 1.0)}</g>
            <g opacity={big(2)}>{BCC.draw(720.0, 40.0, 30.0, t * 0.15 + 2.0, 0.65, &["#f3ead2", CRYSTAL], "#9fd7f0", 0.4, 1.0)}</g>
            {land::city(land::Era::Old, s, t, 16, 430.0, 0.5, false)}
            {sparks(t, 0.2 + 0.4 * pulse + 0.4 * rush, 470.0, 1.0 + 1.2 * rush)}
            <ellipse cx="700" cy="470" rx="900" ry="60" fill="url(#glow-blue)" opacity={0.2 + 0.25 * pulse} />
            {land::data_halls(-40.0, 1660.0, 478.0, 0.75, t, s, 3)}
            {land::river(s, t, 478.0, 560.0, 5)}
            {land::lights_on_water(&[180.0, 760.0, 1250.0], 478.0, s, t)}
            {night_roofs(85, 1700.0, 490.0)}
            {thrum_roof(t, flicker)}
            {THRUM.draw(thrum_at, &th, t)}
            {tally.draw(tally_at, &tp, t)}
            {parapet()}
            <circle cx="760" cy="300" r="700" fill="url(#glow-blue)" opacity={0.08 + 0.1 * shown} />
        </g>
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#plate-vignette)" opacity="0.6" />
    </g>)
}

/// The roof of Mr. Thrum's shop behind the two of them: its slates, the dormer with the
/// lamp inside, the chimney stack.
fn thrum_roof(t: f32, flicker: f32) -> Svgr<'static> {
    let night = street::NIGHT;
    let roof = [(1460.0, 200.0), (1720.0, 200.0), (1720.0, 640.0), (960.0, 640.0), (960.0, 632.0)];
    let dormer = Rect::new(1280.0, 350.0, 100.0, 120.0);
    svgr!(<g>
        {street::chimney(1478.0, 236.0, 92.0, 150.0, 3, &night, 702, t, 1.0)}
        {street::slate_roof(&roof, &night, 701, 0.0, "ch03-roof")}
        <path d="M960 632 L1460 200" stroke="#9fc0d6" stroke-width="2.2" opacity="0.5" />
        <path d="M1258 474 L1258 340 L1330 286 L1402 340 L1402 474 Z" fill="#3a2a22" stroke="#06080b" stroke-width="2" />
        {street::brick_wall(Rect::new(1260.0, 340.0, 140.0, 134.0), &street::DARK, &night, 703)}
        <path d="M1246 344 L1330 278 L1414 344" stroke="#1a1410" stroke-width="12" fill="none" stroke-linejoin="round" />
        {street::window(dormer, &Sash { cols: 2, rows: 2, frame: "#e2d6bd", curtains: Some("#7a3a2e"), arch: false }, Glow::Warm(1.0), &night, 704, t)}
        <circle cx="1330" cy="420" r={260.0 * flicker} fill="url(#glow-lamp)" opacity="0.32" />
    </g>)
}

/// The brick parapet along the edge of the leads, its stone coping at y 612.
fn parapet() -> Svgr<'static> {
    let night = street::NIGHT;
    let mut joints = String::new();
    let mut x = 760.0;
    while x < 1720.0 {
        let _ = write!(joints, "M{} 616 v16 ", n(x));
        x += 74.0;
    }
    svgr!(<g>
        {street::brick_wall(Rect::new(760.0, 632.0, 960.0, 210.0), &street::DARK, &night, 705)}
        <path d="M760 632 H1720 V842 H760 Z" fill="url(#hatch-2)" opacity="0.3" />
        <path d="M748 612 H1720 V634 H748 Z" fill="#6f6a66" stroke="#06080b" stroke-width="2" />
        <path d="M748 612 H1720" stroke="#b9d3e6" stroke-width="2.5" opacity="0.55" />
        <path d={joints} stroke="#06080b" stroke-width="1.2" />
        <path d="M748 634 H1720 V646 H748 Z" fill="#000000" opacity="0.35" />
        {street::drainpipe(1252.0, 634.0, 842.0, &night)}
        <path d="M800 648 q6 -8 14 0 q4 -6 10 0 M1500 648 q8 -10 16 0 q6 -6 12 0 M1060 648 q6 -6 12 0" stroke="#3f5a2e" stroke-width="4" fill="none" stroke-linecap="round" />
        <ellipse cx="1330" cy="614" rx="260" ry="26" fill="url(#glow-lamp)" opacity="0.35" />
    </g>)
}

// ---------------------------------------------------------------------- shot E: the bench

/// Mr. Thrum at his bench by the lamp, polishing his spectacles as he speaks; Tally, cap in
/// hand, watches him from the other side of the lamp.
fn polish(t: f32, _a: &Art) -> Svgr<'static> {
    let m = Interior::Lamplight;
    let w = WORKSHOP;
    let trade = THRUM_SPEAKS[2].0 - 0.3;
    // a slow push in on the old man as he comes to the point
    let push = ease_in_out(progress(t, THRUM_SPEAKS[1].0 - 1.2, 4.6));
    let cam = view(lerp(2.1, 2.32, push), (lerp(632.0, 660.0, push), lerp(470.0, 462.0, push)), (810.0, lerp(400.0, 395.0, push)));
    let thrum = thrum_bare();
    let thrum_at = Place::new(870.0, w.floor, BENCH).flip(true);
    // polishing, then holding the lenses up to the lamp at "Our trade, Tally"
    let up = ease_in_out(progress(t, trade, 0.9));
    let mut th = rig::polish(t);
    th.mouth = talk(t, &THRUM_SPEAKS);
    th.brow = 0.55 * window(t, THRUM_SPEAKS[0].0 - 0.2, THRUM_SPEAKS[0].1 + 0.6, 0.3) - 0.15 * window(t, THRUM_SPEAKS[1].0, THRUM_SPEAKS[1].1, 0.3) + 0.3 * up;
    th.smile = 0.15 + 0.4 * ramp(t, THRUM_SPEAKS[1].0 + 0.3, 0.6) * (1.0 - 0.4 * up) + 0.3 * ramp(t, THRUM_SPEAKS[3].0, 0.6);
    let mut lifted = th;
    lifted.head = -2.0;
    lifted.look = 0.0;
    lifted.near_arm = Arm { shoulder: 52.0, elbow: 74.0, wrist: -30.0, hand: Hand::Grip };
    lifted.far_arm = Arm { shoulder: 44.0, elbow: 84.0, wrist: -24.0, hand: Hand::Grip };
    let mut th = blend(&th, &lifted, up);
    // at "is to find out which" he turns his eyes from the lenses to the boy
    th.head += 10.0 * ramp(t, THRUM_SPEAKS[3].0, 0.6);
    th.look -= 0.3 * ramp(t, THRUM_SPEAKS[3].0, 0.6);
    let th = rig::alive(th, t, 5);
    let hn = thrum.hand_at(thrum_at, &th, true);
    let hf = thrum.hand_at(thrum_at, &th, false);
    let mid = ((hn.0 + hf.0) * 0.5, (hn.1 + hf.1) * 0.5 - 3.0);
    let tilt = (hf.1 - hn.1).atan2(hf.0 - hn.0).to_degrees();
    let rub = (t * 6.0).sin() * (1.0 - up);
    let glint = 0.3 + 0.7 * up * (0.6 + 0.4 * (t * 3.0).sin());
    // Tally, cap in hand, looking up at him
    let tally = tally_bare();
    let tally_at = Place::new(384.0, 792.0, 2.42);
    let mut tp = rig::stand();
    tp.head = -16.0;
    tp.look = 0.45;
    tp.brow = 0.2 + 0.3 * window(t, trade, trade + 2.2, 0.4);
    tp.smile = 0.25 * ramp(t, THRUM_SPEAKS[3].1 - 0.4, 0.8);
    tp.near_arm = Arm { shoulder: 22.0, elbow: 64.0, wrist: 10.0, hand: Hand::Grip };
    tp.far_arm = Arm { shoulder: 18.0, elbow: 70.0, wrist: 10.0, hand: Hand::Grip };
    let tp = rig::alive(tp, t, 3);
    let cap_at = tally.hand_at(tally_at, &tp, true);
    let win = w.window;
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#1d150f" />
        <g transform={cam}>
            {shop::interior_back(m, t)}
            <clipPath id="ch03-win"><rect x={win.x + 8.0} y={win.y + 8.0} width={win.w - 16.0} height={win.h - 16.0} /></clipPath>
            <g clip-path="url(#ch03-win)" opacity="0.9">{dream_field(t + 40.0, 1.0, (win.x, win.y, win.w, win.h * 0.8), 70, 77)}</g>
            {thrum.draw(thrum_at, &th, t)}
            {cloth(hn, BENCH, t)}
            {spectacles(mid, BENCH * 0.6, tilt + rub * 6.0, glint)}
            {overhand(&thrum, thrum_at, &th, true)}
            {shop::interior_front(m, t)}
            {tally.draw(tally_at, &tp, t)}
            {cap(cap_at.0, cap_at.1, 2.42)}
            {shop::interior_light(m, t)}
        </g>
    </g>)
}

// -------------------------------------------------------------------- the dreaming sky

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
pub(crate) fn dream_field(t: f32, shown: f32, area: (f32, f32, f32, f32), count: usize, seed: u64) -> Svgr<'static> {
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

/// Glyphs rising from the halls like sparks from a chimney.
fn sparks(t: f32, strength: f32, y0: f32, speed: f32) -> Svgr<'static> {
    let mut d = String::new();
    let mut rng = Rng::new(909);
    for i in 0..54 {
        let x0 = rng.range(0.0, 1560.0);
        let period = rng.range(5.0, 9.0) / speed;
        let phase = rng.f() * period;
        let age = (t + phase).rem_euclid(period) / period;
        if (i as f32) / 54.0 > strength {
            continue;
        }
        let x = x0 + (age * 4.0 + i as f32).sin() * 18.0 + age * 40.0;
        let y = y0 - age * 360.0;
        let s = 3.0 + 3.0 * (1.0 - age);
        if age < 0.95 {
            glyph_into(&mut d, x, y, s, t * 1.5 + i as f32);
        }
    }
    svgr!(<path d={d} stroke="#d4f6ff" stroke-width="1.1" fill="none" opacity="0.85" />)
}

/// The roofs of the wharf by night, falling away to the river: rows of slate and chimney
/// pots with a few lit windows, between `y0` (far) and the plate's foot.
fn night_roofs(seed: u64, x1: f32, y0: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut layers = Vec::new();
    for row in 0..3 {
        let depth = row as f32 / 2.0;
        let s = 0.6 + 0.5 * depth;
        let base = y0 + 70.0 + 95.0 * row as f32;
        let mut roofs = String::new();
        let mut walls = String::new();
        let mut stacks = String::new();
        let mut pots = String::new();
        let mut lit = String::new();
        let mut edges = String::new();
        let mut x = -60.0 + rng.f() * 40.0;
        while x < x1 {
            let w = rng.range(90.0, 170.0) * s;
            let ridge = base - rng.range(40.0, 75.0) * s;
            let eave = base - rng.range(4.0, 14.0) * s;
            if rng.f() < 0.6 {
                // a pitched roof seen along its ridge
                let _ = write!(roofs, "M{} {} L{} {} L{} {} L{} {} Z ", n(x), n(eave), n(x + w * 0.18), n(ridge), n(x + w * 0.82), n(ridge), n(x + w), n(eave));
                let _ = write!(edges, "M{} {} L{} {} ", n(x + w * 0.18), n(ridge), n(x + w * 0.82), n(ridge));
            } else {
                // a gable end
                let _ = write!(roofs, "M{} {} L{} {} L{} {} Z ", n(x), n(eave), n(x + w * 0.5), n(ridge - 10.0 * s), n(x + w), n(eave));
                let _ = write!(edges, "M{} {} L{} {} L{} {} ", n(x + 4.0), n(eave - 3.0), n(x + w * 0.5), n(ridge - 10.0 * s), n(x + w - 4.0), n(eave - 3.0));
            }
            let _ = write!(walls, "M{} {} H{} V{} H{} Z ", n(x), n(eave), n(x + w), n(base + 120.0), n(x));
            let windows = (w / (38.0 * s)) as usize;
            for k in 0..windows {
                if rng.f() < 0.28 {
                    let wx = x + 12.0 * s + k as f32 * 38.0 * s;
                    let _ = write!(lit, "M{} {} h{} v{} h-{} Z ", n(wx), n(eave + 18.0 * s), n(10.0 * s), n(15.0 * s), n(10.0 * s));
                }
            }
            if rng.f() < 0.75 {
                let cx = x + rng.range(0.15, 0.7) * w;
                let ch = rng.range(26.0, 44.0) * s;
                let cw = rng.range(22.0, 40.0) * s;
                let _ = write!(stacks, "M{} {} v-{} h{} v{} Z ", n(cx), n(ridge + 6.0), n(ch), n(cw), n(ch));
                let count = 1 + (cw / (10.0 * s)) as usize;
                for p in 0..count.min(4) {
                    let px = cx + 2.0 * s + p as f32 * 9.0 * s;
                    let _ = write!(pots, "M{} {} l{} -{} h{} l{} {} Z ", n(px), n(ridge + 6.0 - ch), n(1.0 * s), n(9.0 * s), n(4.0 * s), n(1.0 * s), n(9.0 * s));
                }
            }
            x += w + rng.range(-6.0, 4.0);
        }
        let tone = mix("#121820", "#1d2530", depth);
        layers.push(svgr!(<g>
            <path d={walls} fill={mix(&tone, "#000000", 0.2)} />
            <path d={roofs.clone()} fill={tone.clone()} stroke="#06080b" stroke-width="1" />
            <path d={roofs} fill="url(#hatch-2)" opacity="0.25" />
            <path d={edges} stroke="#8fb8d0" stroke-width={1.2 + depth} opacity="0.45" fill="none" />
            <path d={stacks} fill={mix(&tone, "#3a2a22", 0.4)} stroke="#06080b" stroke-width="1" />
            <path d={pots} fill="#3a2a22" stroke="#06080b" stroke-width="0.8" />
            <path d={lit} fill={LAMP} opacity="0.85" />
        </g>));
    }
    Svgr::from(layers)
}

// =========================================================================================
// Shared with sections four and five: helpers, the street, the workshop and their props.
// =========================================================================================

/// A camera: the world point `world` appears at the plate point `plate`, magnified `zoom`.
pub(crate) fn view(zoom: f32, world: (f32, f32), plate: (f32, f32)) -> String {
    format!("translate({:.2} {:.2}) scale({:.4})", plate.0 - world.0 * zoom, plate.1 - world.1 * zoom, zoom)
}

/// How far open a speaker's mouth is at `t`, talking through `segments` (scene seconds):
/// a rhythm of syllables, shut in the pauses.
pub(crate) fn talk(t: f32, segments: &[(f32, f32)]) -> f32 {
    let mut m = 0.0_f32;
    for &(a, b) in segments {
        let w = window(t, a, b, 0.1);
        if w > 0.0 {
            let syl = 0.5 + 0.5 * (t * 14.0 + 2.0 * (t * 2.3).sin()).sin();
            m = m.max(w * (0.2 + 0.8 * syl) * (0.75 + 0.25 * noise(t * 3.0, 11)));
        }
    }
    clamp01(m)
}

pub(crate) fn blend_arm(x: &Arm, y: &Arm, k: f32) -> Arm {
    let k = clamp01(k);
    Arm {
        shoulder: lerp(x.shoulder, y.shoulder, k),
        elbow: lerp(x.elbow, y.elbow, k),
        wrist: lerp(x.wrist, y.wrist, k),
        hand: if k < 0.5 { x.hand } else { y.hand },
    }
}

fn blend_leg(x: &Leg, y: &Leg, k: f32) -> Leg {
    Leg { hip: lerp(x.hip, y.hip, k), knee: lerp(x.knee, y.knee, k), ankle: lerp(x.ankle, y.ankle, k) }
}

/// A pose between `a` and `b`.
pub(crate) fn blend(a: &Pose, b: &Pose, k: f32) -> Pose {
    let k = clamp01(k);
    Pose {
        lean: lerp(a.lean, b.lean, k),
        head: lerp(a.head, b.head, k),
        near_arm: blend_arm(&a.near_arm, &b.near_arm, k),
        far_arm: blend_arm(&a.far_arm, &b.far_arm, k),
        near_leg: blend_leg(&a.near_leg, &b.near_leg, k),
        far_leg: blend_leg(&a.far_leg, &b.far_leg, k),
        blink: lerp(a.blink, b.blink, k),
        mouth: lerp(a.mouth, b.mouth, k),
        brow: lerp(a.brow, b.brow, k),
        look: lerp(a.look, b.look, k),
        smile: lerp(a.smile, b.smile, k),
        anchor: a.anchor,
        breath: lerp(a.breath, b.breath, k),
    }
}

/// A joint of a posed character, on the plate.
pub(crate) fn joint(c: &Character, at: Place, p: &Pose, pick: fn(&rig::Joints) -> (f32, f32)) -> (f32, f32) {
    let j = rig::solve(&c.build, p);
    let q = pick(&j);
    at.to_plate((q.0, q.1 + j.lift))
}

/// A character's hand drawn again, over whatever it holds.
pub(crate) fn overhand(c: &Character, at: Place, p: &Pose, near: bool) -> Svgr<'static> {
    let b = &c.build;
    let j = rig::solve(b, p);
    let a = if near { p.near_arm } else { p.far_arm };
    let long = if c.outfit.coat == Coat::Outgrown { 4.5 } else { 0.0 };
    let hand_y = if c.outfit.coat == Coat::Waistcoat { b.forearm + 0.5 } else { b.forearm + long * 0.4 };
    let (elbow, off) = if near { (j.near_elbow, (0.0, 0.0)) } else { (j.far_elbow, (-3.0 * b.limb, 1.0)) };
    let d = rig::dir(a.shoulder + a.elbow);
    let w = (elbow.0 + off.0 + d.0 * hand_y, elbow.1 + off.1 + d.1 * hand_y);
    let sx = if at.flip { -at.scale } else { at.scale };
    let skin = if near { c.face.skin.to_owned() } else { wear::dark(c.face.skin, 0.24) };
    svgr!(<g transform={format!("translate({} {}) scale({} {}) translate(0 {})", n(at.x), n(at.y), sx, at.scale, n(j.lift))}>
        <g transform={format!("translate({} {}) rotate({})", n(w.0), n(w.1), n(-(a.shoulder + a.elbow + a.wrist)))}>
            {wear::hand(a.hand, &skin, b.hand, c.outfit.mittens)}
        </g>
    </g>)
}

/// Mr. Thrum with his spectacles off, for polishing them.
pub(crate) fn thrum_bare() -> Character {
    let mut c = THRUM;
    c.face.spectacles = false;
    c
}

/// Tally indoors, his cap off.
pub(crate) fn tally_bare() -> Character {
    let mut c = TALLY_BOY;
    c.face.hat = Hat::None;
    c.face.soot = 0.35;
    c
}

// ------------------------------------------------------------------------------- props

/// Gold-rimmed spectacles at `c`, turned `angle` degrees, `s` plate pixels per unit.
pub(crate) fn spectacles(c: (f32, f32), s: f32, angle: f32, glint: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({}) scale({})", n(c.0), n(c.1), n(angle), s)}>
        <path d="M-15 -1 L-26 -6 M15 -1 L26 -6" stroke={GOLD_DEEP} stroke-width="1.1" fill="none" />
        <circle cx="-8" cy="0" r="6.6" fill="#d8eef4" fill-opacity="0.3" stroke={GOLD} stroke-width="1.4" />
        <circle cx="8" cy="0" r="6.6" fill="#d8eef4" fill-opacity="0.3" stroke={GOLD} stroke-width="1.4" />
        <path d="M-1.4 -1 Q0 -3.6 1.4 -1" stroke={GOLD} stroke-width="1.2" fill="none" />
        <path d="M-11 -3 L-7 -5 M5 -3 L9 -5" stroke="#ffffff" stroke-width="1.1" opacity={glint} />
    </g>)
}

/// A polishing cloth bunched round the hand at `h`.
fn cloth(h: (f32, f32), s: f32, t: f32) -> Svgr<'static> {
    let w = (t * 6.0).sin() * 1.5;
    let (x, y) = h;
    let pts = [(-7.0, -4.0), (-2.0, -7.0), (5.0, -5.0), (8.0, 1.0), (6.0 + w, 9.0), (2.0, 14.0), (-3.0, 11.0), (-6.0, 4.0)];
    let p: Vec<(f32, f32)> = pts.iter().map(|(px, py)| (x + px * s, y + py * s)).collect();
    svgr!(<g>
        <path d={blob(&p)} fill="#efe8d8" stroke={INK} stroke-width={0.7 * s} />
        <path d={format!("M{} {} q{} {} {} {} M{} {} q{} {} {} {}", n(x - 4.0 * s), n(y - 2.0 * s), n(3.0 * s), n(4.0 * s), n(2.0 * s), n(11.0 * s), n(x + 3.0 * s), n(y - 3.0 * s), n(2.0 * s), n(5.0 * s), n(3.0 * s), n(10.0 * s))} stroke="#a89f8c" stroke-width={0.5 * s} fill="none" />
    </g>)
}

/// Tally's flat cap, held at `h`.
fn cap(x: f32, y: f32, s: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) scale({})", n(x), n(y), s)}>
        <path d="M-10 -2 C-11 -8 -2 -11 7 -8 C12 -6 12 0 9 3 C3 5 -6 4 -10 -2 Z" fill="#6f6a5c" stroke={INK} stroke-width="0.7" />
        <path d="M-10 -2 C-6 2 3 4 9 3 L13 6 C6 8 -6 6 -11 1 Z" fill="#4d493f" stroke={INK} stroke-width="0.6" />
        <path d="M-6 -6 L4 -7 M-8 -3 L6 -4" stroke="#4d493f" stroke-width="0.5" />
    </g>)
}

/// Tally's bundle, knotted in a cloth.
fn bundle(x: f32, y: f32, s: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) scale({})", n(x), n(y), s)}>
        <path d="M-9 2 C-12 -6 -6 -12 1 -11 C9 -10 12 -3 10 4 C8 10 -5 11 -9 2 Z" fill="#c9b892" stroke={INK} stroke-width="0.8" />
        <path d="M-2 -11 L-1 -15 L3 -14 L2 -10 M-6 -4 C-2 -2 4 -2 8 -5" stroke={INK} stroke-width="0.6" fill="#b8a47c" />
        <path d="M-9 2 C-5 6 4 7 10 4" stroke="#8c7a58" stroke-width="0.6" fill="none" />
    </g>)
}

/// A tin hand lantern hanging from a hand at (x, y); `s` is the plate scale of a figure.
pub(crate) fn hand_lantern(x: f32, y: f32, s: f32, flicker: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) scale({})", n(x), n(y), s)}>
        <circle cx="0" cy="22" r={70.0 * flicker} fill="url(#glow-lamp)" opacity="0.55" />
        <path d="M-6 8 Q0 -6 6 8" stroke={INK} stroke-width="1.4" fill="none" />
        <path d="M-7 8 H7 L9 13 H-9 Z" fill="#3a332c" stroke={INK} stroke-width="1" />
        <path d="M-8 13 H8 V32 H-8 Z" fill="#ffd98f" opacity={0.75 + 0.25 * flicker} />
        <path d={format!("M0 29 q-2.6 -5 0 -{} q2.6 5 0 {}", n(9.0 * flicker), n(9.0 * flicker))} fill="#fff3c4" />
        <path d="M-8 13 H8 V32 H-8 Z M-3 13 V32 M3 13 V32" fill="none" stroke={INK} stroke-width="1" />
        <path d="M-10 32 H10 V36 H-10 Z" fill="#3a332c" stroke={INK} stroke-width="1" />
    </g>)
}


/// A forearm reaching in from `from` (off the plate) to the wrist at `wrist`: the sleeve of
/// `c`'s coat with its cuff and the hand beyond, `s` plate pixels per body unit. `bend` turns
/// the hand at the wrist (degrees); `mirror` puts the thumb on the other side. Returns the
/// drawing and the plate point of the hand's tip (the pointing finger's end for `Point`).
pub(crate) fn forearm(c: &Character, from: (f32, f32), wrist: (f32, f32), s: f32, hand: Hand, bend: f32, mirror: bool) -> (Svgr<'static>, (f32, f32)) {
    let (dx, dy) = (wrist.0 - from.0, wrist.1 - from.1);
    let len = dx.hypot(dy).max(1.0);
    let angle = dx.atan2(dy).to_degrees();
    let limb = c.build.limb;
    let (w0, w1) = (14.0 * limb * s, 9.5 * limb * s);
    let rolled = c.outfit.coat == Coat::Waistcoat;
    let cloth = if rolled { c.face.skin } else { c.outfit.coat_color };
    let long = if c.outfit.coat == Coat::Outgrown { 2.0 * s } else { 0.0 };
    let k = c.build.hand / 17.0;
    let mx = if mirror { -1.0 } else { 1.0 };
    // the hand's tip in hand units, turned by the bend, then by the arm
    let tip_local = match hand {
        Hand::Point => (3.7, 22.6),
        Hand::Open => (-1.0, 20.0),
        _ => (0.4, 14.0),
    };
    let (sb, cb) = (-bend).to_radians().sin_cos();
    let tl = (tip_local.0 * k * s * mx, tip_local.1 * k * s);
    let tb = (tl.0 * cb - tl.1 * sb, tl.0 * sb + tl.1 * cb + 1.5 * s - long);
    let (sa, ca) = (-angle).to_radians().sin_cos();
    let tip = (wrist.0 + tb.0 * ca - tb.1 * sa, wrist.1 + tb.0 * sa + tb.1 * ca);
    let sleeve = format!("M{} {} L{} {} L{} 0 L{} 0 Z", n(-w0 / 2.0), n(-len), n(w0 / 2.0), n(-len), n(w1 / 2.0), n(-w1 / 2.0));
    let bare = (c.build.forearm * 0.8 * s).min(len);
    let shirt_sleeve = if rolled {
        let roll = format!("M{} {} L{} {} L{} {} L{} {} Z", n(-w0 * 0.62), n(-bare - 7.0 * s), n(w0 * 0.62), n(-bare - 7.0 * s), n(w0 * 0.58), n(-bare), n(-w0 * 0.58), n(-bare));
        let upper = format!("M{} {} L{} {} L{} {} L{} {} Z", n(-w0 * 0.7), n(-len), n(w0 * 0.7), n(-len), n(w0 * 0.6), n(-bare - 6.0 * s), n(-w0 * 0.6), n(-bare - 6.0 * s));
        svgr!(<g>
            <path d={upper.clone()} fill={c.outfit.shirt} stroke={INK} stroke-width={0.9 * s} />
            <path d={upper} fill="url(#hatch-1)" opacity="0.15" />
            <path d={format!("M{} {} q{} {} {} {} M{} {} q{} {} {} {}", n(-w0 * 0.5), n(-bare - 20.0 * s), n(w0 * 0.4), n(5.0 * s), n(w0 * 0.9), n(2.0 * s), n(-w0 * 0.4), n(-bare - 34.0 * s), n(w0 * 0.3), n(6.0 * s), n(w0 * 0.8), n(3.0 * s))} stroke={wear::dark(c.outfit.shirt, 0.35)} stroke-width={0.6 * s} fill="none" />
            <path d={roll} fill={c.outfit.shirt} stroke={INK} stroke-width={0.8 * s} />
        </g>)
    } else {
        Svgr::default()
    };
    let sleeve = if rolled {
        format!("M{} {} L{} {} L{} 0 L{} 0 Z", n(-w0 * 0.55), n(-bare - 1.0), n(w0 * 0.55), n(-bare - 1.0), n(w1 / 2.0), n(-w1 / 2.0))
    } else {
        sleeve
    };
    let folds = format!(
        "M{} {} q{} {} {} {} M{} {} q{} {} {} {} M{} {} q{} {} {} {}",
        n(-w1 * 0.45), n(-len * 0.3), n(w1 * 0.3), n(4.0 * s), n(w1 * 0.7), n(2.0 * s),
        n(-w0 * 0.4), n(-len * 0.62), n(w0 * 0.3), n(5.0 * s), n(w0 * 0.75), n(1.0 * s),
        n(w1 * 0.1), n(-len * 0.12), n(w1 * 0.2), n(2.0 * s), n(w1 * 0.38), n(0.5 * s)
    );
    let cuff = if rolled {
        Svgr::default()
    } else {
        svgr!(<g>
            <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(-w1 * 0.5), n(-6.0 * s), n(w1 * 0.5), n(-6.0 * s), n(w1 * 0.52), n(0.5 * s), n(-w1 * 0.52), n(0.5 * s))} fill={wear::dark(cloth, 0.2)} stroke={INK} stroke-width={0.6 * s} />
            <circle cx={w1 * 0.3 * mx} cy={-3.0 * s} r={0.9 * s} fill={c.outfit.buttons} />
        </g>)
    };
    let shirt = if long > 0.0 || rolled {
        Svgr::default()
    } else {
        svgr!(<path d={format!("M{} 0 L{} 0 L{} {} L{} {} Z", n(-w1 * 0.44), n(w1 * 0.44), n(w1 * 0.42), n(2.4 * s), n(-w1 * 0.42), n(2.4 * s))} fill={c.outfit.shirt} stroke={INK} stroke-width={0.5 * s} />)
    };
    let drawing = svgr!(<g transform={format!("translate({} {}) rotate({})", n(wrist.0), n(wrist.1), n(-angle))}>
        <g transform={format!("translate(0 {}) scale({} 1) rotate({}) scale({})", n(1.5 * s - long), mx, n(-bend * mx), s)}>
            {wear::hand(hand, c.face.skin, c.build.hand, c.outfit.mittens)}
        </g>
        {shirt}
        {shirt_sleeve}
        <path d={sleeve.clone()} fill={cloth} stroke={INK} stroke-width={0.9 * s} stroke-linejoin="round" />
        <path d={sleeve} fill="url(#hatch-1)" opacity="0.22" />
        <path d={folds} fill="none" stroke={wear::dark(cloth, 0.45)} stroke-width={0.6 * s} stroke-linecap="round" />
        {cuff}
    </g>);
    (drawing, tip)
}
