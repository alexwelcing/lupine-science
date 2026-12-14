//! Section the Seventh: the weighing.
//! Mr. Thrum ill upstairs and the shop lit cold below; Tally on the stool at the bench's end,
//! pouring liquid nitrogen until frost blooms on the glass, and the pellet on the magnet
//! lifting at one corner like an iron filing; the resistance falling and never reaching
//! nothing; Mr. Glister at the door, his paper on the Ledger, "Only sign"; the paper pushed
//! away, and the Ledger glowing. Cold electric blue throughout.
use super::ch06::{blend, pellet, talk, track, view};
use super::cut;
use crate::cast::face::Hat;
use crate::cast::people::{Character, Place, GLISTER, TALLY_YOUTH, THRUM};
use crate::cast::rig::{self, Arm, Hand, Pose};
use crate::cast::wear::{self, Coat};
use crate::sets::shop::{self, Exterior, Interior, FRONT, WORKSHOP};
use crate::sets::street::{self, DoorStyle, Glow};
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::f32::consts::PI;
use std::fmt::Write as _;

const FROST: &str = "#eef8ff";
/// The shop's door, as the shop's front paints it.
pub(crate) const SHOP_GREEN: &str = "#24392f";

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 6] = [
        (0.0, outside),
        (a.beat(1) - 0.2, bench),
        (a.beat(3) - 0.2, graph),
        (a.beat(4) - 0.2, doorway),
        (a.beat(4) + 2.5, offer),
        (a.beat(6) - 0.2, refusal),
    ];
    cut(a.t, &shots, 1.0, a)
}

/// Mr. Thrum in his nightcap and nightshirt.
pub(crate) fn thrum_abed() -> Character {
    let mut th = THRUM;
    th.face.hat = Hat::Night;
    th.face.hat_color = "#e6dcc8";
    th.face.hat_band = "#b9a27a";
    th.outfit.coat = Coat::Nightshirt;
    th.outfit.coat_color = "#ebe3d1";
    th.outfit.shirt = "#ebe3d1";
    th.outfit.neck = "#d9cdb4";
    th.outfit.chain = false;
    th.outfit.mittens = None;
    th
}

/// A flat-colour filter: everything drawn through it becomes a silhouette of `color`.
pub(crate) fn flat(id: &'static str, color: &'static str) -> Svgr<'static> {
    svgr!(<filter id={id} x="-30%" y="-30%" width="160%" height="160%">
        <feFlood flood-color={color} />
        <feComposite in2="SourceGraphic" operator="in" />
    </filter>)
}

/// Just the hand of `c` at the end of its arm, to lay over things the rest of the figure is
/// behind (a hand resting on the Ledger, on the bench's far side).
pub(crate) fn hand_over(c: &Character, at: Place, pose: &Pose, near: bool) -> Svgr<'static> {
    let j = rig::solve(&c.build, pose);
    let w = if near { j.near_wrist } else { j.far_wrist };
    let arm = if near { pose.near_arm } else { pose.far_arm };
    let p = at.to_plate((w.0, w.1 + j.lift));
    let sx = if at.flip { -at.scale } else { at.scale };
    let shade = if near { 0.0 } else { 0.06 };
    let skin = mix(c.face.skin, "#120b06", shade);
    svgr!(<g transform={format!("translate({} {}) scale({} {}) rotate({})", n(p.0), n(p.1), sx, at.scale, n(-(arm.shoulder + arm.elbow + arm.wrist)))}>
        {wear::hand(arm.hand, &skin, c.build.hand, c.outfit.mittens)}
    </g>)
}

/// The skew the shop's crooked front is drawn with, for anything laid over it.
pub(crate) fn facade_skew() -> String {
    format!("skewX(-1.0) translate({} 0)", n(FRONT.ground * 0.0175))
}

// --------------------------------------------------------------- shot A: the shop at night

/// Shot A: Lime Street at night. Upstairs, Mr. Thrum's shadow coughs on the blind by his
/// candle; below, the workshop is lit cold, and Tally's shadow moves among the jars.
fn outside(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    let m = Exterior::Night2048;
    let up = FRONT.upstairs[1];
    let bow = FRONT.bow_window;
    let (z, cx, cy) = track(t, &[
        (0.0, 0.0, 1.05, 830.0, 400.0),
        (b0 - 0.8, 2.6, 2.3, up.cx(), up.cy() + 24.0),
        (b0 + 2.3, 2.9, 2.05, bow.cx() + 30.0, bow.cy() - 20.0),
    ]);
    // Mr. Thrum sitting up in bed, coughing
    let cough = (t * 2.1).sin().max(0.0).powf(5.0) * window(t, 0.6, b0 + 3.4, 0.3);
    let th = thrum_abed();
    let mut tp = rig::sit();
    tp.lean = -12.0 + 26.0 * cough;
    tp.head = 8.0 + 14.0 * cough;
    tp.near_arm = Arm { shoulder: 30.0 + 50.0 * cough, elbow: 100.0, wrist: 0.0, hand: Hand::Fist };
    tp.far_arm = Arm { shoulder: 10.0, elbow: 40.0, wrist: 0.0, hand: Hand::Relaxed };
    let tp = rig::alive(tp, t, 5);
    let th_place = Place::new(up.x + 26.0, up.bottom() - 4.0, 0.66);
    // Tally at the bench behind the bow window
    let ty_place = Place::new(bow.x + 96.0, FRONT.ground + 4.0, 0.9);
    let mut ty = rig::write(t);
    ty.lean = 24.0 + 4.0 * (t * 0.6).sin();
    let ty = rig::alive(ty, t, 3);
    let rot = format!("rotate(1.1 {} {})", n(up.cx()), n(up.cy()));
    svgr!(<g>
        <defs>
            {flat("ch07-warm", "#3a1e0c")}
            {flat("ch07-cold", "#0a1626")}
            <clipPath id="ch07-up"><rect x={up.x + 6.0} y={up.y + 6.0} width={up.w - 12.0} height={up.h - 10.0} transform={rot.clone()} /></clipPath>
            <clipPath id="ch07-bow"><rect x={bow.x + 6.0} y={bow.y + 30.0} width={bow.w - 12.0} height={bow.h - 34.0} /></clipPath>
        </defs>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::exterior(m, t)}
            <g clip-path="url(#ch07-up)">
                <g transform={rot} filter="url(#ch07-warm)" opacity="0.62">{th.draw(th_place, &tp, t)}</g>
            </g>
            <g clip-path="url(#ch07-bow)">
                <g filter="url(#ch07-cold)" opacity="0.6">{TALLY_YOUTH.draw(ty_place, &ty, t)}</g>
            </g>
            {shop::exterior_front(m, t)}
        </g>
    </g>)
}

// ------------------------------------------------------------- shot B: the cold, the magnet

/// A steel hand-dewar held by its handle at (0, 0), its body to the left of the handle and its
/// lip at the top left; `angle` tips it to pour.
fn hand_dewar(x: f32, y: f32, angle: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <path d="M-14 -16 C2 -16 2 12 -14 12" fill="none" stroke="#3a3f44" stroke-width="4.5" />
        <path d="M-50 -24 L-14 -24 L-13 32 Q-32 42 -51 32 Z" fill="#aab4bc" stroke={INK} stroke-width="1.6" />
        <path d="M-45 -20 L-46 30" stroke="#e8eef2" stroke-width="3" opacity="0.7" />
        <path d="M-20 -20 L-19 30" stroke="#5d6870" stroke-width="2" opacity="0.6" />
        <rect x="-53" y="-31" width="42" height="9" rx="2" fill="#7c8890" stroke={INK} stroke-width="1.4" />
        <path d="M-53 -31 L-60 -35 L-53 -24 Z" fill="#7c8890" stroke={INK} stroke-width="1.2" />
        <rect x="-45" y="-6" width="26" height="20" fill="#f1ead8" stroke={INK} stroke-width="0.8" />
        <text x="-32" y="3" text-anchor="middle" font-family={SERIF_SC} font-size="5.5" fill={INK}>"Nitrogen"</text>
        <text x="-32" y="10" text-anchor="middle" font-family={SERIF} font-size="5" fill={INK_SOFT}>"77 K"</text>
    </g>)
}

/// A tall glass beaker standing at (x, base), `fill` of it liquid nitrogen, frosted to
/// `frost` (0..1) from the foot up; the pellet inside while `pellet_in`.
fn beaker(x: f32, base: f32, fill: f32, frost: f32, pellet_in: bool, t: f32) -> Svgr<'static> {
    let (w, h) = (52.0, 76.0);
    let top = base - h;
    let level = base - 6.0 - fill * (h - 22.0);
    let mut bubbles = String::new();
    let mut rng = Rng::new(707);
    for _ in 0..9 {
        let bx = x + rng.range(-20.0, 20.0);
        let speed = rng.range(30.0, 60.0);
        let by = base - 8.0 - ((t * speed + rng.f() * 40.0) % ((base - 8.0 - level).max(1.0)));
        if fill > 0.05 {
            let _ = write!(bubbles, "M{} {} m-2 0 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 ", n(bx), n(by));
        }
    }
    let mut crystals = String::new();
    let mut rng = Rng::new(708);
    let frost_top = base - frost * h;
    for _ in 0..34 {
        let side = if rng.f() < 0.5 { -1.0 } else { 1.0 };
        let cy = rng.range(top + 4.0, base - 4.0);
        if cy < frost_top {
            continue;
        }
        let cx = x + side * rng.range(w * 0.35, w * 0.5);
        let l = rng.range(4.0, 10.0);
        let _ = write!(crystals, "M{} {} l{} {} M{} {} l{} {} M{} {} l{} {} ", n(cx), n(cy), n(side * l), n(-l * 0.6), n(cx), n(cy), n(side * l * 0.8), n(l * 0.5), n(cx + side * l * 0.4), n(cy - l * 0.25), n(side * l * 0.3), n(-l * 0.5));
    }
    let frost_h = (base - frost_top).max(0.0);
    let pellet_svg = if pellet_in { pellet(x, base - 14.0, 15.0, "#7f8b96", "#5d6873") } else { Svgr::default() };
    svgr!(<g>
        <ellipse cx={x} cy={base + 1.0} rx="34" ry="5" fill="#000000" opacity="0.35" />
        <rect x={x - w / 2.0} y={level} width={w} height={(base - level - 2.0).max(0.0)} fill="#bfe6ff" opacity={0.55 * f32::from(fill > 0.02)} />
        {pellet_svg}
        <path d={bubbles} fill="none" stroke="#ffffff" stroke-width="1" opacity="0.8" />
        <rect x={x - w / 2.0} y={frost_top} width={w} height={frost_h.max(0.1)} fill={FROST} opacity={0.55 * f32::from(frost_h > 0.5)} />
        <path d={crystals} stroke="#ffffff" stroke-width="1.4" stroke-linecap="round" />
        <path d={format!("M{} {} L{} {} Q{} {} {} {} L{} {}", n(x - w / 2.0), n(top), n(x - w / 2.0), n(base - 4.0), n(x), n(base + 2.0), n(x + w / 2.0), n(base - 4.0), n(x + w / 2.0), n(top))} fill="none" stroke={INK} stroke-width="1.8" />
        <ellipse cx={x} cy={top} rx={w / 2.0 + 2.0} ry="5" fill="none" stroke={INK} stroke-width="1.6" />
        <path d={format!("M{} {} L{} {}", n(x - w / 2.0 + 6.0), n(top + 8.0), n(x - w / 2.0 + 6.0), n(base - 12.0))} stroke="#ffffff" stroke-width="3" opacity="0.5" />
        <path d={format!("M{} {} h8 M{} {} h6 M{} {} h8", n(x + w / 2.0 - 10.0), n(top + 20.0), n(x + w / 2.0 - 8.0), n(top + 34.0), n(x + w / 2.0 - 10.0), n(top + 48.0))} stroke={INK} stroke-width="1" opacity="0.6" />
    </g>)
}

/// Cold vapour curling up from (x, y) and spilling down, of strength `k`.
fn vapour(x: f32, y: f32, k: f32, t: f32, seed: u32) -> Svgr<'static> {
    if k <= 0.01 {
        return Svgr::default();
    }
    let mut d = String::new();
    for i in 0..7 {
        let ph = (t * 0.7 + i as f32 / 7.0).fract();
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let px = x + side * (6.0 + ph * 40.0) + noise(t * 0.8 + i as f32, seed) * 8.0;
        let py = y - 10.0 + ph * ph * 60.0 - (1.0 - ph) * 20.0;
        let r = 6.0 + ph * 16.0;
        let _ = write!(d, "M{} {} a{} {} 0 1 0 {} 0 a{} {} 0 1 0 {} 0 ", n(px - r), n(py), n(r), n(r * 0.7), n(2.0 * r), n(r), n(r * 0.7), n(-2.0 * r));
    }
    svgr!(<path d={d} fill="#f2fbff" opacity={0.28 * k} />)
}

/// The magnet block on its cork mat, its top face centred at (x, y).
fn magnet(x: f32, y: f32) -> Svgr<'static> {
    svgr!(<g>
        <ellipse cx={x} cy={y + 34.0} rx="58" ry="8" fill="#8a6a44" stroke={INK} stroke-width="1.2" />
        <path d={format!("M{} {} L{} {} A44 11 0 0 0 {} {} L{} {} Z", n(x - 44.0), n(y), n(x - 44.0), n(y + 30.0), n(x + 44.0), n(y + 30.0), n(x + 44.0), n(y))} fill="#3a3f46" stroke={INK} stroke-width="1.8" />
        <path d={format!("M{} {} L{} {} A44 11 0 0 0 {} {} L{} {} Z", n(x), n(y + 11.0), n(x), n(y + 41.0), n(x + 44.0), n(y + 30.0), n(x + 44.0), n(y))} fill="#9c2a22" opacity="0.85" />
        <ellipse cx={x} cy={y} rx="44" ry="11" fill="#5d6670" stroke={INK} stroke-width="1.8" />
        <ellipse cx={x - 10.0} cy={y - 2.0} rx="20" ry="4" fill="#ffffff" opacity="0.25" />
        <text x={x - 24.0} y={y + 26.0} font-family={SERIF_SC} font-size="10" fill="#d8dde2">"N"</text>
        <text x={x + 20.0} y={y + 27.0} font-family={SERIF_SC} font-size="10" fill="#f2d8d0">"S"</text>
    </g>)
}

/// A paper tag on a thread, hung from (x, y) with its label.
fn tag(x: f32, y: f32, label: &'static str, opacity: f32, t: f32) -> Svgr<'static> {
    let sway = (t * 1.4 + x).sin() * 2.0;
    svgr!(<g opacity={opacity}>
        <path d={format!("M{} {} Q{} {} {} {}", n(x), n(y), n(x + 10.0), n(y - 20.0), n(x + 22.0 + sway), n(y - 36.0))} stroke={INK} stroke-width="0.8" fill="none" />
        <g transform={format!("translate({} {}) rotate({})", n(x + 22.0 + sway), n(y - 36.0), n(-8.0 + sway))}>
            <path d="M0 -8 L10 -14 L62 -14 L62 6 L10 6 Z" fill="#efe4c8" stroke={INK} stroke-width="1" />
            <circle cx="8" cy="-4" r="2" fill="none" stroke={INK} stroke-width="0.8" />
            <text x="36" y="-0.5" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="10" fill={INK}>{label}</text>
        </g>
    </g>)
}

/// Shot B: at the bench's end, on its stool, Tally pours nitrogen until frost blooms on the
/// glass, sets the pellet on the magnet with tongs, and watches it lift at one corner only,
/// as the iron filing beside it does.
fn bench(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let b2 = a.beat(2);
    let m = Interior::ColdNight;
    let top = WORKSHOP.bench.y;
    let bx = 1378.0;
    let (mx, my) = (1290.0, top - 42.0);
    let tipping = ease_in_out(progress(t, b1 - 0.6, 0.8)) * (1.0 - ease_in_out(progress(t, b1 + 3.4, 0.6)));
    let fill = clamp01((t - (b1 - 0.2)) / 3.6);
    let frost = ease_out(progress(t, b1 + 1.3, 3.6));
    let carry = ease_in_out(progress(t, b1 + 4.0, 1.3));
    let tongs_on = window(t, b1 + 3.8, b1 + 5.6, 0.25);
    let tilt = 16.0 * ease_out(progress(t, b2 + 0.1, 1.6));
    let filing = ease_out(progress(t, b2 + 2.4, 1.2));
    let tags = ramp(t, b2 + 2.4, 0.6);
    // the pellet: in the beaker, then carried to the magnet by the tongs
    let p0 = (bx, top - 14.0);
    let p1 = (mx - 4.0, my - 7.0);
    let via = (1330.0, top - 112.0);
    let u = carry;
    let pellet_at = (
        (1.0 - u) * (1.0 - u) * p0.0 + 2.0 * u * (1.0 - u) * via.0 + u * u * p1.0,
        (1.0 - u) * (1.0 - u) * p0.1 + 2.0 * u * (1.0 - u) * via.1 + u * u * p1.1,
    );
    // Tally standing at the bench's end by his stool, facing along it
    let place = Place::new(1508.0, WORKSHOP.floor, 2.2).flip(true);
    let mut pose = rig::stand();
    pose.lean = 14.0 + 10.0 * window(t, b1 + 3.8, b1 + 5.6, 0.4) + 6.0 * ramp(t, b2 - 0.6, 1.0);
    pose.head = 16.0 + 6.0 * ramp(t, b2 - 0.6, 1.0);
    pose.look = -0.7;
    pose.brow = -0.1 - 0.45 * ramp(t, b2 + 0.4, 1.0);
    pose.mouth = 0.12 * ramp(t, b2 + 0.6, 0.6);
    // the near hand pours from the dewar over the beaker, then stands it on the bench's end
    let pour_hand = (bx + 4.0 + 16.0 * (1.0 - tipping), top - 149.0 + 30.0 * (1.0 - tipping));
    let parked = (1452.0, top - 40.0);
    let park = ease_in_out(progress(t, b1 + 3.8, 0.5));
    let near_target = (lerp(pour_hand.0, parked.0, park), lerp(pour_hand.1, parked.1, park));
    pose.near_arm = TALLY_YOUTH.reach(place, &pose, true, near_target);
    pose.near_arm.hand = Hand::Grip;
    pose.near_arm.wrist = -6.0;
    // the far hand rests on the bench, then works the tongs, then rests again
    let rest_hand = (1446.0, top - 12.0);
    let tong_hand = (pellet_at.0 + 44.0, pellet_at.1 - 56.0);
    let far_target = if t < b1 + 3.7 {
        rest_hand
    } else if t < b1 + 5.5 {
        let k = ramp(t, b1 + 3.7, 0.35);
        (lerp(rest_hand.0, tong_hand.0, k), lerp(rest_hand.1, tong_hand.1, k))
    } else {
        let k = ramp(t, b1 + 5.5, 0.5);
        (lerp(tong_hand.0, rest_hand.0, k), lerp(tong_hand.1, rest_hand.1, k))
    };
    pose.far_arm = TALLY_YOUTH.reach(place, &pose, false, far_target);
    pose.far_arm.hand = if t < b1 + 3.7 || t > b1 + 5.8 { Hand::Relaxed } else { Hand::Grip };
    pose.far_arm.wrist = -10.0;
    let pose = rig::alive(pose, t, 3);
    let near_hand = TALLY_YOUTH.hand_at(place, &pose, true);
    let hand = TALLY_YOUTH.hand_at(place, &pose, false);
    let dewar_angle = -100.0 * tipping * (1.0 - park);
    let dewar = hand_dewar(near_hand.0, near_hand.1, dewar_angle);
    let lip = {
        let a = dewar_angle.to_radians();
        let (lx, ly) = (-58.0, -31.0);
        (near_hand.0 + lx * a.cos() - ly * a.sin(), near_hand.1 + lx * a.sin() + ly * a.cos())
    };
    let stream_on = window(t, b1 - 0.2, b1 + 3.3, 0.2);
    let stream = if stream_on > 0.0 {
        let wob = noise(t * 9.0, 3) * 2.0;
        svgr!(<path d={format!("M{} {} Q{} {} {} {}", n(lip.0), n(lip.1), n(lip.0 - 6.0 + wob), n(lip.1 + 20.0), n(bx - 6.0), n(top - 30.0))} stroke="#dff4ff" stroke-width="4" fill="none" opacity={0.85 * stream_on} stroke-linecap="round" />)
    } else {
        Svgr::default()
    };
    // the tongs, from the hand to the pellet
    let tongs = if tongs_on > 0.0 {
        let tip = if t < b1 + 4.0 { (bx, top - 20.0) } else { (pellet_at.0 + 6.0, pellet_at.1 - 4.0) };
        svgr!(<g opacity={tongs_on}>
            <path d={format!("M{} {} L{} {} M{} {} L{} {}", n(hand.0), n(hand.1), n(tip.0 - 3.0), n(tip.1), n(hand.0 + 4.0), n(hand.1 + 2.0), n(tip.0 + 4.0), n(tip.1))} stroke="#5b6670" stroke-width="3" stroke-linecap="round" />
            <path d={format!("M{} {} L{} {}", n(hand.0), n(hand.1), n(hand.0 + 4.0), n(hand.1 + 2.0))} stroke={INK} stroke-width="5" stroke-linecap="round" />
        </g>)
    } else {
        Svgr::default()
    };
    // the pellet on the magnet, lifting at one corner; the iron filing beside it
    let on_magnet = t >= b1 + 5.3;
    let pellet_svg = if on_magnet {
        svgr!(<g transform={format!("rotate({} {} {})", n(-tilt), n(mx - 30.0), n(my))}>
            {pellet(mx - 4.0, my - 7.0, 25.0, "#7f8b96", "#5d6873")}
        </g>)
    } else if t >= b1 + 4.0 {
        pellet(pellet_at.0, pellet_at.1, 15.0 + 10.0 * carry, "#7f8b96", "#5d6873")
    } else {
        Svgr::default()
    };
    let filing_svg = svgr!(<g transform={format!("rotate({} {} {})", n(-22.0 * filing), n(mx + 22.0), n(my + 3.0))}>
        <path d={format!("M{} {} l34 -4 l1.5 4 l-34 4 Z", n(mx + 22.0), n(my + 3.0))} fill="#4a4e54" stroke={INK} stroke-width="1.1" />
        <path d={format!("M{} {} l30 -3.4", n(mx + 24.0), n(my + 2.0))} stroke="#9aa2aa" stroke-width="0.8" />
    </g>);
    let frost_glow = ramp(t, b1 + 1.0, 2.0);
    let (z, cx, cy) = track(t, &[
        (0.0, 0.0, 1.6, 1250.0, 420.0),
        (b1 + 0.5, 4.0, 1.85, 1300.0, 430.0),
        (b2 - 0.5, 1.4, 2.7, 1320.0, 440.0),
        (b2 + 3.6, 2.0, 2.45, 1320.0, 430.0),
    ]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::interior_back(m, t)}
            {shop::interior_front(m, t)}
            <circle cx={bx - 30.0} cy={top - 60.0} r={180.0 + 60.0 * frost_glow} fill="url(#glow-blue)" opacity={0.35 + 0.25 * frost_glow} />
            {magnet(mx, my)}
            {filing_svg}
            {pellet_svg}
            {beaker(bx, top, fill * (1.0 - 0.3 * carry), frost, t < b1 + 4.0, t)}
            {vapour(bx, top - 76.0, fill * (1.0 - 0.6 * ramp(t, b2 + 2.0, 2.0)), t, 7)}
            {vapour(mx - 4.0, my - 10.0, ramp(t, b1 + 5.3, 0.4) * (1.0 - ramp(t, b2 + 3.0, 3.0)) * 0.6, t, 8)}
            {stream}
            {tongs}
            {TALLY_YOUTH.draw(place, &pose, t)}
            {dewar}
            {tag(mx - 26.0, my - 16.0, "Glisterium", tags, t)}
            {tag(mx + 40.0, my, "iron filing", tags, t + 0.7)}
            {shop::interior_light(m, t)}
        </g>
    </g>)
}

// -------------------------------------------------------------------- shot C: the graph

fn resistance(x: f32) -> f32 {
    let sig = |v: f32| 1.0 / (1.0 + (-v).exp());
    200.0
        + 185.0 * sig((1050.0 - x) / 38.0)
        + 125.0 * sig((800.0 - x) / 34.0)
        + 75.0 * sig((615.0 - x) / 30.0)
        + 30.0 * (1.0 - (-(540.0 - x).max(0.0) / 120.0).exp())
}

/// Where the pen is along the old temperature axis (1450 warm .. 230 cold), keyed to the
/// "fall"s measured on the narration.
fn pen_x(t: f32, b3: f32) -> f32 {
    let keys = [(0.0, 1450.0), (1.35, 1140.0), (2.5, 930.0), (2.92, 900.0), (3.6, 720.0), (3.9, 700.0), (4.58, 540.0), (4.9, 520.0), (6.8, 230.0)];
    let s = t - b3;
    if s <= 0.0 {
        return 1450.0;
    }
    for w in keys.windows(2) {
        let (a, b) = (w[0], w[1]);
        if s <= b.0 {
            return lerp(a.1, b.1, smooth((s - a.0) / (b.0 - a.0)));
        }
    }
    230.0
}

/// The graph's x for a point of the temperature axis.
fn gx(old: f32) -> f32 {
    500.0 + (old - 230.0) * (1040.0 / 1220.0)
}

/// Shot C: the recorder draws the resistance falling as the pellet cools, and falling, and
/// falling, and never reaching nothing; Tally watches, his breath smoking in the cold.
fn graph(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let px = pen_x(t, b3);
    let mut pts = Vec::new();
    let mut x = 1450.0;
    while x > px {
        pts.push((gx(x), resistance(x)));
        x -= 6.0;
    }
    pts.push((gx(px), resistance(px)));
    let curve = if pts.len() > 1 { polyline(&pts) } else { String::new() };
    let pen = (gx(px), resistance(px));
    let never = ramp(t, b3 + 5.4, 0.5);
    let nothing = ramp(t, b3 + 5.9, 0.5);
    let pen_on = ramp(t, b3 - 0.35, 0.3) * (1.0 - ramp(t, b3 + 6.9, 0.45));
    let zero = 680.0;
    let mut ticks = String::new();
    for k in 0..12 {
        let x = 500.0 + k as f32 * 94.5;
        let _ = write!(ticks, "M{} {} v10 ", n(x), n(zero));
    }
    for k in 0..6 {
        let y = zero - k as f32 * 96.0;
        let _ = write!(ticks, "M500 {} h-10 ", n(y));
    }
    // Tally, close, at the left: his face lit by the cold lamp
    let place = Place::new(250.0, 1230.0, 4.6);
    let mut pose = rig::stand();
    pose.lean = 6.0;
    pose.head = 4.0;
    pose.look = 0.15;
    pose.brow = -0.1 - 0.5 * never;
    pose.mouth = 0.08 + 0.12 * never;
    pose.near_arm = Arm { shoulder: 10.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    let pose = rig::alive(pose, t, 3);
    // a breath of vapour every few seconds
    let breath_ph = ((t - b3 + 0.5) / 2.6).fract();
    let breath_k = (1.0 - breath_ph) * f32::from(breath_ph < 0.7);
    let mouth = (place.x + 30.0 * 4.6 * 0.2 + 88.0, place.y - 172.0 * 4.6 + 0.0);
    let breath = svgr!(<g opacity={0.35 * breath_k}>
        <ellipse cx={mouth.0 + 30.0 + 70.0 * breath_ph} cy={mouth.1 - 10.0 * breath_ph} rx={14.0 + 30.0 * breath_ph} ry={8.0 + 12.0 * breath_ph} fill="#f2fbff" />
    </g>);
    let carriage = pen.0;
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0e1722" />
        <g transform="rotate(-1.2 1000 400)">
            <rect x="400" y="20" width="1200" height="760" fill="#e9eee6" />
            <rect x="400" y="20" width="1200" height="760" fill="url(#graph-paper)" opacity="0.8" />
            <rect x="400" y="20" width="1200" height="760" fill="none" stroke={INK} stroke-width="2" />
            <text x="1010" y="100" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="30" fill={INK}>"Sample I, Glisterium. — Resistance as it cooled."</text>
            <path d={format!("M500 140 V{} H1560", n(zero))} stroke={INK} stroke-width="2.5" fill="none" />
            <path d={ticks} stroke={INK} stroke-width="2" />
            <text x="470" y="410" text-anchor="middle" font-family={SERIF_SC} font-size="20" fill={INK} transform="rotate(-90 470 410)">"Resistance"</text>
            <text x="1030" y="730" text-anchor="middle" font-family={SERIF_SC} font-size="20" fill={INK}>"Temperature"</text>
            <text x="572" y="730" font-family={SERIF} font-style="italic" font-size="18" fill={INK_SOFT}>"colder"</text>
            <text x="1500" y="730" text-anchor="end" font-family={SERIF} font-style="italic" font-size="18" fill={INK_SOFT}>"warmer"</text>
            <path d="M566 724 h-40 m8 -5 l-8 5 l8 5 M1506 724 h40 m-8 -5 l8 5 l-8 5" stroke={INK_SOFT} stroke-width="1.6" fill="none" />
            <path d={format!("M500 {} H1560", n(zero))} stroke={RED_INK} stroke-width={2.0 + 3.0 * nothing} stroke-dasharray="10 7" opacity={0.5 + 0.5 * nothing} />
            <text x="1550" y={zero - 12.0} text-anchor="end" font-family={SERIF} font-style="italic" font-size="22" fill={RED_INK} opacity={0.4 + 0.6 * nothing}>"nothing"</text>
            <path d={curve} stroke="#1f3f8a" stroke-width="4" fill="none" stroke-linejoin="round" stroke-linecap="round" />
            <g opacity={never}>
                <path d={format!("M{} 616 h20 M{} 616 V{} M{} {} h20", n(gx(230.0) - 10.0), n(gx(230.0)), n(zero - 4.0), n(gx(230.0) - 10.0), n(zero - 4.0))} stroke={RED_INK} stroke-width="2.5" />
                <text x={gx(230.0) + 20.0} y="656" font-family={SCRIPT} font-size="34" fill={RED_INK}>"never"</text>
            </g>
            // the recorder: a carriage on its rail, and the pen arm down to the nib
            <g opacity={pen_on}>
                <rect x="400" y="22" width="1200" height="12" fill="#8a6a34" stroke={INK} stroke-width="1.5" />
                <rect x={carriage - 22.0} y="16" width="44" height="26" fill="#b08d57" stroke={INK} stroke-width="1.5" />
                <path d={format!("M{} 42 V{}", n(carriage), n(pen.1 - 18.0))} stroke="#6b4a22" stroke-width="4" />
                <path d={format!("M{} {} l-5 -18 h10 Z", n(pen.0), n(pen.1))} fill="#c9c2b4" stroke={INK} stroke-width="1.2" />
                <circle cx={pen.0} cy={pen.1} r="4" fill="#1f3f8a" />
            </g>
        </g>
        <ellipse cx="300" cy="560" rx="380" ry="420" fill="url(#glow-blue)" opacity="0.3" />
        {TALLY_YOUTH.draw(place, &pose, t)}
        {breath}
        <rect x="-10" y="-10" width="1640" height="812" fill="#0a1626" opacity="0.12" />
    </g>)
}

// ------------------------------------------------------------------ shot D: at the door

/// Shot D: Mr. Glister comes along Lime Street in the dark, and the shop door opens on the
/// cold light within.
fn doorway(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let m = Exterior::Night2048;
    let open = ease_in_out(progress(t, b4 - 0.2, 1.2));
    let walk_u = ease_out(progress(t, b4 - 1.2, 2.2));
    let x = lerp(1330.0, FRONT.threshold.0 + 30.0, walk_u);
    let walking = 1.0 - ramp(t, b4 + 0.8, 0.4);
    let place = Place::new(x, FRONT.ground + 4.0, 0.92).flip(true);
    let phase = (1330.0 - x) / (75.0 * 0.92) * PI;
    let mut stand = rig::stand();
    stand.far_arm = Arm { shoulder: 24.0, elbow: 14.0, wrist: 0.0, hand: Hand::Grip };
    stand.head = -2.0;
    stand.smile = 0.5;
    let mut walk = rig::walk(phase, 0.8);
    walk.far_arm = Arm { shoulder: 18.0 + 10.0 * phase.sin(), elbow: 14.0, wrist: 0.0, hand: Hand::Grip };
    let mut pose = blend(&stand, &walk, walking);
    // he touches his hat to whoever opened the door
    let mut tip = pose;
    tip.near_arm = GLISTER.reach(place, &tip, true, place.to_plate((14.0, -176.0)));
    tip.near_arm.hand = Hand::Open;
    tip.head = 6.0;
    pose = blend(&pose, &tip, window(t, b4 + 1.1, b4 + 2.6, 0.4));
    let pose = rig::alive(pose, t, 7);
    let cane_hand = GLISTER.hand_at(place, &pose, false);
    let door = FRONT.door;
    let spill = format!(
        "M{} {} L{} {} L{} {} L{} {} Z",
        n(door.x + 4.0), n(FRONT.ground), n(door.right() - 4.0), n(FRONT.ground), n(door.right() + 80.0), n(FRONT.kerb + 60.0), n(door.x - 70.0), n(FRONT.kerb + 60.0)
    );
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.7, 1080.0, 520.0), (b4, 2.8, 1.9, 1030.0, 540.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::exterior(m, t)}
            <g transform={facade_skew()}>
                {street::door(door, &DoorStyle { color: SHOP_GREEN, panels: 4, fanlight: false, knocker: true, letterbox: true }, &street::NIGHT, open, Glow::Cold(0.9), t)}
            </g>
            <path d={spill} fill="#bfe3ff" opacity={0.22 * open} />
            <ellipse cx={x} cy={FRONT.ground + 5.0} rx="26" ry="4" fill="#000000" opacity="0.4" />
            {crate::cast::people::cane(cane_hand, FRONT.ground + 4.0, 0.92, -0.04)}
            {GLISTER.draw(place, &pose, t)}
            {shop::exterior_front(m, t)}
        </g>
    </g>)
}

// ------------------------------------------------------------------ shots E, F: the offer

/// Where the two of them stand at the bench, and the Ledger between them.
const TALLY_X: f32 = 790.0;
const GLISTER_X: f32 = 1088.0;

/// The promissory note, centred on (0, 0), 900 x 560; the sum glowing by `glow`.
fn note(glow: f32) -> Svgr<'static> {
    svgr!(<g>
        <rect x="-444" y="-274" width="900" height="560" fill="#000000" opacity="0.4" />
        <rect x="-450" y="-280" width="900" height="560" fill="#f3ead2" stroke={INK} stroke-width="2.5" />
        <rect x="-430" y="-260" width="860" height="520" fill="none" stroke={GOLD_DEEP} stroke-width="2" />
        <rect x="-422" y="-252" width="844" height="504" fill="none" stroke={GOLD_DEEP} stroke-width="1" />
        <text x="0" y="-190" text-anchor="middle" font-family={DISPLAY_SC} font-size="46" fill={INK}>"Promissory Note"</text>
        <text x="0" y="-120" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="30" fill={INK_SOFT}>"Pay to Mr. Thallium Fenn"</text>
        <text x="0" y="-78" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="26" fill={INK_SOFT}>"the sum of"</text>
        <ellipse cx="0" cy="-10" rx="360" ry="70" fill="url(#glow-gold)" opacity={glow} />
        <text x="0" y="-14" text-anchor="middle" font-family={SCRIPT} font-size="62" fill={mix(INK, GOLD_DEEP, glow)}>"Two Million Pounds"</text>
        <text x="0" y="40" text-anchor="middle" font-family={SERIF_SC} font-size="34" fill={mix(INK, GOLD_DEEP, glow)}>"£2,000,000"</text>
        <text x="0" y="98" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="24" fill={INK_SOFT}>"for the Assayer’s seal upon Glisterium"</text>
        <text x="250" y="188" text-anchor="middle" font-family={SCRIPT} font-size="40" fill={INK}>"Q. Glister"</text>
        <path d="M150 200 H360" stroke={INK} stroke-width="1.5" />
        <path d="M-380 200 H-150" stroke={INK} stroke-width="1.5" />
        <text x="-265" y="228" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="20" fill={RED_INK}>"sign here"</text>
        <path d="M-370 190 l14 -10 M-370 190 l14 6" stroke={RED_INK} stroke-width="2" />
        <circle cx="360" cy="-200" r="34" fill="#8e1f2f" stroke={INK} stroke-width="2" />
        <text x="360" y="-192" text-anchor="middle" font-family={SCRIPT} font-size="26" fill="#f2c2a8">"Q.G."</text>
    </g>)
}

/// The note lying on the bench, seen at the bench's angle: a thin sheet, centred at (x, y).
fn note_flat(x: f32, y: f32, angle: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <path d="M-46 0 L-36 -12 L46 -12 L40 0 Z" fill="#f3ead2" stroke={INK} stroke-width="1.2" />
        <path d="M-30 -8 h40 M-28 -4 h52 M-20 -9.5 h20" stroke={INK_SOFT} stroke-width="0.8" />
        <circle cx="30" cy="-8" r="3" fill="#8e1f2f" />
    </g>)
}

/// A pen held out, nib down-left, its grip at (x, y).
fn pen(x: f32, y: f32, angle: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <path d="M-2 -40 L2 -40 L2.4 30 L-2.4 30 Z" fill="#1d1712" stroke={INK} stroke-width="0.8" />
        <path d="M-2.6 30 L2.6 30 L0 44 Z" fill={GOLD} stroke={INK} stroke-width="0.8" />
        <path d="M-2.4 -40 L2.4 -40 L2.4 -30 L-2.4 -30 Z" fill={GOLD} />
    </g>)
}

/// An arm reaching so that its open hand lies flat on a surface, palm down, near `point`.
fn flat_hand(c: &Character, at: Place, pose: &Pose, near: bool, point: (f32, f32)) -> Arm {
    // aim the wrist a hand's length back from the point and a little above the surface
    let back = c.build.hand * 0.6 * at.scale;
    let dx = if at.flip { back } else { -back };
    let mut arm = c.reach(at, pose, near, (point.0 + dx, point.1 - 6.0 * at.scale / 2.2));
    arm.hand = Hand::Open;
    arm.wrist = 86.0 - (arm.shoulder + arm.elbow);
    arm
}

/// Tally behind the bench, and his pose: `push` slides a hand forward over the Ledger.
fn tally_at_bench(t: f32, push: f32, ledger_hand: f32, brow: f32, look: f32) -> (Place, Pose) {
    let place = Place::new(TALLY_X, WORKSHOP.floor, 2.22);
    let top = WORKSHOP.bench.y;
    let mut pose = rig::stand();
    pose.lean = 8.0 + 6.0 * push;
    pose.head = 10.0;
    pose.look = look;
    pose.brow = brow;
    let rest = (TALLY_X + 96.0, top - 4.0);
    let shove = (WORKSHOP.ledger.0 + 130.0, top - 12.0);
    let target = (lerp(rest.0, shove.0, push), lerp(rest.1, shove.1, push));
    pose.near_arm = flat_hand(&TALLY_YOUTH, place, &pose, true, target);
    let on_ledger = (WORKSHOP.ledger.0 - 30.0, top - 18.0);
    let idle = (TALLY_X + 70.0, top - 2.0);
    pose.far_arm = flat_hand(&TALLY_YOUTH, place, &pose, false, (lerp(idle.0, on_ledger.0, ledger_hand), lerp(idle.1, on_ledger.1, ledger_hand)));
    (place, rig::alive(pose, t, 3))
}

/// Mr. Glister in front of the bench, leaning over it toward Tally.
fn glister_at_bench(t: f32, lean: f32, hand: (f32, f32), hand_shape: Hand, mouth: f32) -> (Place, Pose) {
    let place = Place::new(GLISTER_X, WORKSHOP.floor + 14.0, 2.22).flip(true);
    let mut pose = rig::stand();
    pose.lean = lean;
    pose.head = 4.0 + lean * 0.3;
    pose.look = -0.3;
    pose.smile = 0.55;
    pose.brow = 0.25;
    pose.mouth = mouth;
    pose.near_leg.hip = 10.0;
    pose.far_arm = Arm { shoulder: -24.0, elbow: 80.0, wrist: 10.0, hand: Hand::Fist };
    if hand_shape == Hand::Open {
        pose.near_arm = flat_hand(&GLISTER, place, &pose, true, hand);
    } else {
        pose.near_arm = GLISTER.reach(place, &pose, true, hand);
        pose.near_arm.hand = hand_shape;
        pose.near_arm.wrist = -30.0;
    }
    (place, rig::alive(pose, t, 7))
}

/// The Ledger glowing where it lies on the bench.
fn ledger_glow(k: f32, t: f32) -> Svgr<'static> {
    if k <= 0.0 {
        return Svgr::default();
    }
    let (x, y) = (WORKSHOP.ledger.0, WORKSHOP.bench.y - 18.0);
    let mut rng = Rng::new(770);
    let pts: Vec<(f32, f32)> = (0..9).map(|_| (x + rng.range(-90.0, 90.0), y + rng.range(-60.0, 0.0))).collect();
    let mut d = String::new();
    for (i, (px, py)) in pts.iter().enumerate() {
        let tw = (0.5 + 0.5 * (t * 2.0 + i as f32 * 1.7).sin()).powf(4.0);
        let r = 3.0 + 7.0 * tw;
        let _ = write!(d, "M{} {} l{r:.1} {r:.1} l-{r:.1} {r:.1} l-{r:.1} -{r:.1} Z ", n(*px), n(py - r));
    }
    svgr!(<g opacity={k}>
        <ellipse cx={x} cy={y - 10.0} rx="300" ry="190" fill="url(#glow-gold)" opacity="0.95" />
        <ellipse cx={x} cy={y} rx="150" ry="90" fill="url(#glow-lamp)" opacity="0.8" />
        <ellipse cx={x} cy={y + 2.0} rx="96" ry="18" fill="#fff3c4" opacity="0.45" />
        <path d={d} fill="#fff6d6" />
    </g>)
}

/// Shot E: Mr. Glister lays his paper on the Ledger and slides it to Tally; the sum upon it,
/// close; then, leaning nearer, "Only sign," softly, with a pen held out, and his shadow
/// climbing the shelves behind him.
fn offer(t: f32, a: &Art) -> Svgr<'static> {
    let b4 = a.beat(4);
    let b5 = a.beat(5);
    let m = Interior::ColdNight;
    let top = WORKSHOP.bench.y;
    let slide = ease_in_out(progress(t, b4 + 2.5, 1.4));
    let paper_at = (lerp(GLISTER_X - 150.0, WORKSHOP.ledger.0 + 40.0, slide), top - 22.0);
    let pen_shift = ease_in_out(progress(t, b5, 1.2));
    let looming = ramp(t, b5 + 2.2, 1.4);
    let lean = 22.0 + 10.0 * ramp(t, b5 - 0.4, 1.0);
    let hand_on_paper = (paper_at.0 + 34.0, paper_at.1 - 6.0);
    let pen_hand = (WORKSHOP.ledger.0 + 30.0, top - 74.0);
    let ghand = (lerp(hand_on_paper.0, pen_hand.0, pen_shift), lerp(hand_on_paper.1, pen_hand.1, pen_shift));
    let mouth = talk(t, b5, b5 + 3.4, 23) * 0.55;
    let (gp, gpose) = glister_at_bench(t, lean, ghand, if pen_shift > 0.3 { Hand::Grip } else { Hand::Open }, mouth);
    let pen_svg = if pen_shift > 0.3 {
        let h = GLISTER.hand_at(gp, &gpose, true);
        pen(h.0, h.1, -40.0)
    } else {
        Svgr::default()
    };
    let (tp, tpose) = tally_at_bench(t, 0.0, 0.0, 0.1 - 0.3 * ramp(t, b5, 1.0), -0.5 + 0.3 * ramp(t, b5 + 1.0, 1.0));
    // his shadow on the shelves, cast by the cold lamp
    let shadow_place = Place::new(GLISTER_X + 160.0, WORKSHOP.floor - 30.0, 2.8).flip(true);
    let shadow_fig = GLISTER.draw(shadow_place, &gpose, t);
    // the close insert of the note
    let insert = window(t, b4 + 4.4, b5 - 0.2, 0.35);
    let glow = ramp(t, b4 + 4.8, 0.8);
    let insert_svg = if insert > 0.0 {
        let tap = (t * 3.0).sin().max(0.0) * 6.0;
        let arm = Arm { shoulder: 75.0, elbow: 13.0, wrist: -10.0, hand: Hand::Point };
        svgr!(<g opacity={insert}>
            <rect x="-10" y="-10" width="1640" height="812" fill="#d8d2bf" />
            <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-h)" opacity="0.15" />
            <g transform="translate(780 400) rotate(-3) scale(1.12)">{note(glow)}</g>
            <g transform={format!("translate({} {}) scale(-7.5 7.5)", n(1680.0 - tap), n(282.0 + tap * 0.5))}>
                {wear::arm(&GLISTER.build, &GLISTER.outfit, &arm, GLISTER.face.skin, false)}
            </g>
            <rect x="-10" y="-10" width="1640" height="812" fill="#0a1626" opacity="0.18" />
        </g>)
    } else {
        Svgr::default()
    };
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.6, 880.0, 420.0), (b4 + 3.4, 1.0, 1.9, 880.0, 450.0), (b5 - 0.6, 1.2, 2.15, 880.0, 420.0)]);
    svgr!(<g>
        <defs>{flat("ch07-loom", "#08101c")}</defs>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::interior_back(m, t)}
            <g filter="url(#ch07-loom)" opacity={0.45 * looming}>{shadow_fig}</g>
            {TALLY_YOUTH.draw(tp, &tpose, t)}
            {shop::interior_front(m, t)}
            {note_flat(paper_at.0, paper_at.1 + 6.0, -2.0)}
            {hand_over(&TALLY_YOUTH, tp, &tpose, true)}
            {hand_over(&TALLY_YOUTH, tp, &tpose, false)}
            {GLISTER.draw(gp, &gpose, t)}
            {pen_svg}
            {shop::interior_light(m, t)}
        </g>
        {insert_svg}
    </g>)
}

/// Shot F: "I would know." Tally pushes the paper back across the Ledger and off the bench;
/// his hand rests on the Ledger, which glows; Mr. Glister straightens, turns, and goes.
fn refusal(t: f32, a: &Art) -> Svgr<'static> {
    let b6 = a.beat(6);
    let m = Interior::ColdNight;
    let top = WORKSHOP.bench.y;
    let push = ease_in_out(progress(t, b6 - 0.1, 1.3)) * (1.0 - ease_in_out(progress(t, b6 + 1.6, 0.8)));
    let pushed = ease_in_out(progress(t, b6 - 0.1, 1.3));
    let fall = progress(t, b6 + 1.1, 1.3);
    let glow = ramp(t, b6 + 1.6, 0.8);
    let (tp, tpose) = tally_at_bench(t, push, ramp(t, b6 + 1.2, 0.6), -0.3, -0.6 + 0.3 * ramp(t, b6 + 2.4, 0.8));
    // the paper: shoved off the Ledger, over the bench's edge, fluttering down
    let start = (WORKSHOP.ledger.0 + 40.0, top - 22.0);
    let edge = (GLISTER_X - 60.0, top - 22.0);
    let paper_svg = if fall <= 0.0 {
        let p = (lerp(start.0, edge.0, pushed), start.1);
        note_flat(p.0, p.1 + 6.0, -2.0 + 6.0 * pushed)
    } else {
        let y = edge.1 + 240.0 * fall * fall;
        let x = edge.0 + 40.0 * fall + 14.0 * (fall * 9.0).sin();
        note_flat(x, y, -2.0 + 70.0 * fall + 20.0 * (fall * 7.0).sin())
    };
    // Mr. Glister straightens, turns and walks out of the light
    let straighten = ramp(t, b6 + 0.6, 0.8);
    let turn = smooth(progress(t, b6 + 2.45, 0.32));
    let leave = progress(t, b6 + 2.8, 2.6);
    let gx0 = GLISTER_X + leave * 700.0;
    let place = Place::new(gx0, WORKSHOP.floor + 14.0, 2.22).flip(true);
    let mut stand = rig::stand();
    stand.lean = lerp(30.0, 2.0, straighten);
    stand.head = lerp(12.0, -2.0, straighten);
    stand.smile = lerp(0.5, -0.1, straighten);
    stand.brow = lerp(0.25, -0.5, straighten);
    stand.far_arm = Arm { shoulder: -24.0, elbow: 80.0, wrist: 10.0, hand: Hand::Fist };
    stand.near_arm = Arm { shoulder: lerp(60.0, 8.0, straighten), elbow: lerp(40.0, 12.0, straighten), wrist: 0.0, hand: Hand::Relaxed };
    let mut walk = rig::walk(leave * 2.6 * 2.0 * PI, 0.8);
    walk.brow = -0.5;
    walk.far_arm.hand = Hand::Fist;
    let gpose = rig::alive(blend(&stand, &walk, ramp(t, b6 + 2.8, 0.3)), t, 7);
    let squeeze = (PI * turn).cos();
    let glister = svgr!(<g transform={format!("translate({} 0) scale({:.3} 1) translate({} 0)", n(gx0), squeeze, n(-gx0))}>
        {GLISTER.draw(place, &gpose, t)}
    </g>);
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 2.0, 860.0, 430.0), (b6 + 1.4, 1.6, 2.3, 800.0, 440.0), (b6 + 3.0, 2.5, 1.9, 860.0, 420.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill={NIGHT} />
        <g transform={view(z, cx, cy)}>
            {shop::interior_back(m, t)}
            {TALLY_YOUTH.draw(tp, &tpose, t)}
            {shop::interior_front(m, t)}
            {ledger_glow(glow, t)}
            {paper_svg}
            {hand_over(&TALLY_YOUTH, tp, &tpose, true)}
            {hand_over(&TALLY_YOUTH, tp, &tpose, false)}
            {glister}
            {shop::interior_light(m, t)}
        </g>
    </g>)
}
