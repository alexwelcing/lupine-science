//! Section the Sixth: Mr. Glister.
//! A gilder's brush over a little grey pellet; Mr. Glister on his stage with his Oracle and
//! his floating pellet; half the city queueing for shares, Selenium among them; and his
//! long shadow over the shop at sunset, reaching for the Assayer's seal. Gold, purple and
//! crimson: glitter, not light.
use super::cut;
use crate::cast::face::{Beard, Hair, Hat};
use crate::cast::people::{self, Character, Place, CLERK, GLISTER, SELENIUM_YOUNG};
use crate::cast::rig::{self, Arm, Build, Hand, Leg, Pose};
use crate::cast::wear::Coat;
use crate::narration::CH06;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::f32::consts::PI;
use std::fmt::Write as _;

const CRIMSON: &str = "#8e1f2f";
const VELVET: &str = "#4a1d55";
const GILT: &str = "#c9a14a";
const MAHOGANY: &str = "#4a2418";

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 4] = [
        (0.0, gilding),
        (a.beat(1) - 0.2, stage),
        (a.beat(3) - 0.2, shares),
        (a.beat(4) - 0.2, shadow),
    ];
    cut(a.t, &shots, 1.0, a)
}

/// The plate border turns to gold as the section's first line is read, and stays gold.
pub fn gilt(t: f32) -> f32 {
    ramp(t, CH06.lines[0].start - 0.3, 2.6)
}

// ------------------------------------------------------------------------------ helpers

/// The camera: world point (cx, cy) at the centre of the plate, `z` times larger, never
/// showing past the edges of the 1620 x 792 world.
pub(crate) fn view(z: f32, cx: f32, cy: f32) -> String {
    let z = z.max(1.0);
    let (hw, hh) = (810.0 / z, 396.0 / z);
    let cx = cx.clamp(hw, 1620.0 - hw);
    let cy = cy.clamp(hh, 792.0 - hh);
    format!("translate({:.2} {:.2}) scale({:.4})", 810.0 - cx * z, 396.0 - cy * z, z)
}

/// Camera moves: from the first key's (zoom, x, y), each later key eases there over its
/// (start, duration).
pub(crate) fn track(t: f32, keys: &[(f32, f32, f32, f32, f32)]) -> (f32, f32, f32) {
    let mut v = (keys[0].2, keys[0].3, keys[0].4);
    for k in &keys[1..] {
        let u = ease_in_out(progress(t, k.0, k.1));
        v = (lerp(v.0, k.2, u), lerp(v.1, k.3, u), lerp(v.2, k.4, u));
    }
    v
}

/// A pose part way from `a` to `b`.
pub(crate) fn blend(a: &Pose, b: &Pose, u: f32) -> Pose {
    let u = clamp01(u);
    if u <= 0.0 {
        return *a;
    }
    if u >= 1.0 {
        return *b;
    }
    let l = |x: f32, y: f32| x + (y - x) * u;
    let arm = |p: &Arm, q: &Arm| Arm {
        shoulder: l(p.shoulder, q.shoulder),
        elbow: l(p.elbow, q.elbow),
        wrist: l(p.wrist, q.wrist),
        hand: if u < 0.5 { p.hand } else { q.hand },
    };
    let leg = |p: &Leg, q: &Leg| Leg { hip: l(p.hip, q.hip), knee: l(p.knee, q.knee), ankle: l(p.ankle, q.ankle) };
    Pose {
        lean: l(a.lean, b.lean),
        head: l(a.head, b.head),
        near_arm: arm(&a.near_arm, &b.near_arm),
        far_arm: arm(&a.far_arm, &b.far_arm),
        near_leg: leg(&a.near_leg, &b.near_leg),
        far_leg: leg(&a.far_leg, &b.far_leg),
        blink: l(a.blink, b.blink),
        mouth: l(a.mouth, b.mouth),
        brow: l(a.brow, b.brow),
        look: l(a.look, b.look),
        smile: l(a.smile, b.smile),
        anchor: if u < 0.5 { a.anchor } else { b.anchor },
        breath: l(a.breath, b.breath),
    }
}

/// How far open a speaking mouth is, between `from` and `to`.
pub(crate) fn talk(t: f32, from: f32, to: f32, seed: u32) -> f32 {
    let on = window(t, from, to, 0.15);
    if on <= 0.0 {
        return 0.0;
    }
    let syllable = 0.5 + 0.5 * (t * 12.5 + 2.5 * noise(t * 1.7, seed)).sin();
    let phrase = (0.55 + 0.45 * noise(t * 3.1, seed + 11)).clamp(0.0, 1.0);
    on * (0.12 + 0.8 * syllable * phrase)
}

/// The shoulder joint of a posed figure, in figure coordinates as placed (with its lift).
fn shoulder_of(c: &Character, pose: &Pose) -> (f32, f32) {
    let j = rig::solve(&c.build, pose);
    (j.shoulder.0, j.shoulder.1 + j.lift)
}

/// A wrist target that puts the gripping hand of `c` on `grip` (plate), reaching from its
/// shoulder.
fn grip_target(c: &Character, at: Place, pose: &Pose, grip: (f32, f32)) -> (f32, f32) {
    let s = at.to_plate(shoulder_of(c, pose));
    let (dx, dy) = (grip.0 - s.0, grip.1 - s.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let back = c.build.hand * 0.55 * at.scale;
    (grip.0 - dx / len * back, grip.1 - dy / len * back)
}

/// A person on the street, of the sex and hat asked for, otherwise varied by `seed`.
pub(crate) fn londoner(seed: u64, woman: bool, hat: Hat) -> Character {
    let mut c = people::townsperson(seed);
    if woman {
        c.build = Build { belly: c.build.belly.min(4.0), chest: 25.0, ..Build::WOMAN };
        if !matches!(c.outfit.coat, Coat::Dress | Coat::LongCoat) {
            c.outfit.coat = if seed % 2 == 0 { Coat::Dress } else { Coat::LongCoat };
        }
        c.face.hair = Hair::Bun;
        c.face.beard = Beard::None;
    } else {
        c.build = Build { belly: c.build.belly, chest: c.build.chest.max(25.0), ..Build::MAN };
        if matches!(c.outfit.coat, Coat::Dress | Coat::LongCoat) {
            c.outfit.coat = Coat::Frock;
        }
        if c.face.hair == Hair::Bun {
            c.face.hair = Hair::Short;
        }
    }
    c.face.hat = hat;
    c
}

/// The little grey pellet, a pressed disc seen from a little above, centred on its top face.
pub(crate) fn pellet(cx: f32, cy: f32, rx: f32, top: &str, side: &str) -> Svgr<'static> {
    let ry = rx * 0.34;
    let th = rx * 0.36;
    let body = format!(
        "M{} {} A{} {} 0 0 0 {} {} L{} {} A{} {} 0 0 1 {} {} Z",
        n(cx - rx), n(cy), n(rx), n(ry), n(cx + rx), n(cy), n(cx + rx), n(cy + th), n(rx), n(ry), n(cx - rx), n(cy + th)
    );
    let pits = format!(
        "M{} {} h2 M{} {} h1.6 M{} {} h2.4 M{} {} h1.4",
        n(cx - rx * 0.4), n(cy - ry * 0.2), n(cx + rx * 0.2), n(cy + ry * 0.3), n(cx + rx * 0.5), n(cy - ry * 0.4), n(cx - rx * 0.1), n(cy + ry * 0.5)
    );
    svgr!(<g>
        <path d={body} fill={side.to_owned()} stroke={INK} stroke-width={(rx * 0.05).max(1.0)} />
        <ellipse cx={cx} cy={cy} rx={rx} ry={ry} fill={top.to_owned()} stroke={INK} stroke-width={(rx * 0.05).max(1.0)} />
        <ellipse cx={cx - rx * 0.25} cy={cy - ry * 0.25} rx={rx * 0.45} ry={ry * 0.35} fill="#ffffff" opacity="0.18" />
        <path d={pits} stroke={INK} stroke-width={(rx * 0.04).max(0.8)} opacity="0.5" stroke-linecap="round" />
    </g>)
}

/// Velvet hanging in folds between x0 and x1, from `top` to `bottom`.
fn velvet(x0: f32, x1: f32, top: f32, bottom: f32, base: &str, folds: usize, t: f32, seed: u32) -> Svgr<'static> {
    let mut dark = String::new();
    let mut light = String::new();
    let w = (x1 - x0) / folds as f32;
    for i in 0..folds {
        let x = x0 + (i as f32 + 0.5) * w;
        let sway = noise(t * 0.3 + i as f32, seed) * 4.0;
        let k = 0.3 + 0.12 * noise(i as f32 * 3.1, seed + 3);
        let _ = write!(
            dark,
            "M{} {} C{} {} {} {} {} {} L{} {} C{} {} {} {} {} {} Z ",
            n(x - w * k), n(top),
            n(x - w * k * 0.7 + sway), n(lerp(top, bottom, 0.4)), n(x - w * k * 1.2 + sway), n(lerp(top, bottom, 0.7)), n(x - w * k + sway * 1.5), n(bottom),
            n(x + w * k + sway * 1.5), n(bottom),
            n(x + w * k * 1.1 + sway), n(lerp(top, bottom, 0.7)), n(x + w * k * 0.6 + sway), n(lerp(top, bottom, 0.4)), n(x + w * k), n(top)
        );
        let hx = x + w * 0.5;
        let _ = write!(light, "M{} {} C{} {} {} {} {} {} ", n(hx), n(top), n(hx + sway * 0.5), n(lerp(top, bottom, 0.45)), n(hx - 3.0 + sway), n(lerp(top, bottom, 0.75)), n(hx + sway * 1.5), n(bottom));
    }
    svgr!(<g>
        <rect x={x0} y={top} width={x1 - x0} height={bottom - top} fill={base.to_owned()} />
        <path d={dark} fill={mix(base, "#0b0410", 0.55)} opacity="0.85" />
        <path d={light} fill="none" stroke={mix(base, "#f2c9e8", 0.35)} stroke-width={w * 0.16} opacity="0.35" stroke-linecap="round" />
        <rect x={x0} y={top} width={x1 - x0} height={bottom - top} fill="url(#hatch-1)" opacity="0.18" />
    </g>)
}

/// Twinkles: four-pointed stars at the given points, each with its own rhythm.
fn twinkles(points: &[(f32, f32)], t: f32, size: f32, seed: u32) -> String {
    let mut d = String::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        let tw = (0.5 + 0.5 * (t * (1.3 + (i % 5) as f32 * 0.37) + i as f32 * 2.1 + seed as f32).sin()).powf(6.0);
        let r = size * 1.2 * tw;
        if r > 0.4 {
            let q = r * 0.22;
            let _ = write!(d, "M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z ", n(x), n(y - r), n(x + q), n(y - q), n(x + r), n(y), n(x + q), n(y + q), n(x), n(y + r), n(x - q), n(y + q), n(x - r), n(y), n(x - q), n(y - q));
        }
    }
    d
}

// ------------------------------------------------------------------- shot A: the gilder

/// A gilder's tip: a fan of squirrel hair in a card, its hairs' edge at (0, 0), handle up.
fn gilders_tip(x: f32, y: f32, angle: f32, gold: f32) -> Svgr<'static> {
    let mut hairs = String::new();
    for i in 0..15 {
        let u = i as f32 / 14.0 - 0.5;
        let _ = write!(hairs, "M{} -62 Q{} -30 {} 0 ", n(u * 70.0), n(u * 78.0), n(u * 84.0));
    }
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <path d="M-42 0 Q0 6 42 0 L35 -62 L-35 -62 Z" fill="#8a6a4c" opacity="0.85" />
        <path d={hairs} fill="none" stroke="#3b2a1c" stroke-width="1.1" opacity="0.8" />
        <path d="M-42 -1 Q0 5 42 -1" fill="none" stroke={GOLD} stroke-width="4" opacity={gold} />
        <path d="M-40 -60 L40 -60 L38 -92 L-38 -92 Z" fill="#d9ccae" stroke={INK} stroke-width="1.6" />
        <path d="M-38 -70 H38 M-38 -82 H38" stroke="#8a7b5f" stroke-width="1" />
        <text x="0" y="-74" text-anchor="middle" font-family={SERIF_SC} font-size="9" fill={INK_SOFT}>"squirrel · No. 3"</text>
    </g>)
}

/// The cushion and its stand, the cushion's centre top at (cx, cy).
fn cushion(cx: f32, cy: f32, t: f32) -> Svgr<'static> {
    let top = blob(&[(cx - 112.0, cy + 18.0), (cx - 60.0, cy + 26.0), (cx, cy + 28.0), (cx + 60.0, cy + 26.0), (cx + 112.0, cy + 18.0), (cx + 86.0, cy - 12.0), (cx, cy - 18.0), (cx - 86.0, cy - 12.0)]);
    let front = format!(
        "M{} {} C{} {} {} {} {} {} L{} {} C{} {} {} {} {} {} Z",
        n(cx - 112.0), n(cy + 18.0), n(cx - 60.0), n(cy + 30.0), n(cx + 60.0), n(cy + 30.0), n(cx + 112.0), n(cy + 18.0),
        n(cx + 106.0), n(cy + 44.0), n(cx + 60.0), n(cy + 56.0), n(cx - 60.0), n(cy + 56.0), n(cx - 106.0), n(cy + 44.0)
    );
    let swing = |k: f32| (t * 1.1 + k).sin() * 3.0;
    let tassel = |x: f32, y: f32, k: f32| {
        let s = swing(k);
        format!("M{} {} q{} 10 {} 16 l-7 22 h14 l-7 -22 ", n(x), n(y), n(s * 0.5), n(s), )
    };
    let tassels = format!("{}{}", tassel(cx - 110.0, cy + 20.0, 0.0), tassel(cx + 110.0, cy + 20.0, 1.3));
    svgr!(<g>
        <ellipse cx={cx} cy={cy + 118.0} rx="150" ry="20" fill="#000000" opacity="0.45" />
        <path d={format!("M{} {} C{} {} {} {} {} {} L{} {} C{} {} {} {} {} {} Z", n(cx - 70.0), n(cy + 60.0), n(cx - 40.0), n(cy + 80.0), n(cx - 54.0), n(cy + 96.0), n(cx - 80.0), n(cy + 112.0), n(cx + 80.0), n(cy + 112.0), n(cx + 54.0), n(cy + 96.0), n(cx + 40.0), n(cy + 80.0), n(cx + 70.0), n(cy + 60.0))} fill="#1c1214" stroke={INK} stroke-width="2" />
        <ellipse cx={cx} cy={cy + 112.0} rx="82" ry="12" fill="#2a1c1e" stroke={INK} stroke-width="2" />
        <path d={format!("M{} {} q10 22 4 46", n(cx - 30.0), n(cy + 64.0))} stroke="#6b5a5e" stroke-width="3" fill="none" opacity="0.6" />
        <ellipse cx={cx} cy={cy + 60.0} rx="96" ry="14" fill="#2a1c1e" stroke={INK} stroke-width="2" />
        <path d={front} fill="#5e1220" stroke={INK} stroke-width="2" />
        <path d={top.clone()} fill={CRIMSON} stroke={INK} stroke-width="2" />
        <path d={top} fill="url(#hatch-1)" opacity="0.2" />
        <path d={format!("M{} {} C{} {} {} {} {} {}", n(cx - 112.0), n(cy + 18.0), n(cx - 60.0), n(cy + 30.0), n(cx + 60.0), n(cy + 30.0), n(cx + 112.0), n(cy + 18.0))} stroke={GOLD} stroke-width="3" fill="none" />
        <ellipse cx={cx - 20.0} cy={cy - 4.0} rx="60" ry="9" fill="#c74a5c" opacity="0.35" />
        <path d={tassels} fill={GOLD} stroke={INK} stroke-width="1.3" />
    </g>)
}

/// The gilder's bench: gold leaf in its book, the knife, the size pot, the burnisher.
fn gilders_bench(t: f32, lift: f32) -> Svgr<'static> {
    let mut grain = String::new();
    let mut rng = Rng::new(601);
    for _ in 0..16 {
        let y = rng.range(500.0, 790.0);
        let w = rng.range(-14.0, 14.0);
        let _ = write!(grain, "M-10 {} C400 {} 900 {} 1630 {} ", n(y), n(y + w), n(y - w), n(y + w * 0.5));
    }
    // a leaf of gold lifting in the draught
    let curl = 8.0 + 10.0 * (t * 1.6).sin().abs() * (1.0 - lift);
    let leaf = format!("M372 612 L452 606 Q466 {} 470 {} L392 {} Q380 620 372 612 Z", n(600.0 - curl), n(590.0 - curl), n(596.0 - curl));
    let mut flakes = String::new();
    let mut rng = Rng::new(602);
    for _ in 0..14 {
        let x = rng.range(250.0, 1180.0);
        let y = rng.range(560.0, 760.0);
        let s = rng.range(3.0, 8.0);
        let _ = write!(flakes, "M{} {} l{} -2 l2 {} l{} 1 Z ", n(x), n(y), n(s), n(s * 0.7), n(-s));
    }
    svgr!(<g>
        <rect x="-10" y="470" width="1640" height="332" fill={MAHOGANY} />
        <path d={grain} fill="none" stroke="#2a120b" stroke-width="2" opacity="0.6" />
        <rect x="-10" y="470" width="1640" height="10" fill="#6e3a26" />
        <rect x="-10" y="470" width="1640" height="332" fill="url(#hatch-h)" opacity="0.12" />
        <ellipse cx="560" cy="560" rx="520" ry="90" fill="#ffcf7a" opacity="0.12" />
        // the book of gold leaf, open, its rouge tissue between the leaves
        <path d="M300 632 L520 612 L540 664 L310 690 Z" fill="#2b1a12" opacity="0.5" />
        <path d="M296 622 L410 612 L418 660 L300 676 Z" fill="#c76b5c" stroke={INK} stroke-width="1.6" />
        <path d="M410 612 L512 602 L530 648 L418 660 Z" fill="#cf7a6a" stroke={INK} stroke-width="1.6" />
        <path d="M304 628 L400 620 L406 652 L308 664 Z" fill={GOLD} stroke={GOLD_DEEP} stroke-width="1" />
        <path d={leaf} fill="#f0c75a" stroke={GOLD_DEEP} stroke-width="1" />
        <path d="M410 612 L418 660" stroke={INK} stroke-width="2" />
        // the knife
        <path d="M232 726 L602 690 L604 698 L238 738 Z" fill="#cfd3d6" stroke={INK} stroke-width="1.5" />
        <path d="M602 690 L700 680 L704 694 L604 698 Z" fill="#3a2418" stroke={INK} stroke-width="1.5" />
        <path d="M250 728 L590 694" stroke="#ffffff" stroke-width="1" opacity="0.6" />
        // the pot of size, its brush
        <path d="M1010 528 L1016 512 L1106 512 L1112 528 C1120 560 1112 590 1100 600 L1022 600 C1010 590 1002 560 1010 528 Z" fill="#6c7a5a" stroke={INK} stroke-width="2" />
        <ellipse cx="1061" cy="512" rx="46" ry="9" fill="#3b3a2a" stroke={INK} stroke-width="2" />
        <path d="M1046 512 L1018 418 L1028 416 L1058 510 Z" fill="#8a5a34" stroke={INK} stroke-width="1.5" />
        <path d="M1020 560 q30 8 80 0" stroke="#9aa88a" stroke-width="3" fill="none" opacity="0.6" />
        // the agate burnisher
        <path d="M1150 712 L1330 676 L1334 688 L1154 724 Z" fill="#6a3c22" stroke={INK} stroke-width="1.5" />
        <path d="M1330 676 L1352 672 L1356 684 L1334 688 Z" fill={GILT} stroke={INK} stroke-width="1.2" />
        <path d="M1352 672 C1380 664 1398 672 1394 682 C1388 690 1370 688 1356 684 Z" fill="#c8a079" stroke={INK} stroke-width="1.5" />
        <path d={flakes} fill={GOLD} stroke={GOLD_DEEP} stroke-width="0.6" />
    </g>)
}

/// Shot A: a little grey pellet on a velvet cushion, gilded by a gilder's brush in a hand in
/// a mustard sleeve; the gilder himself too tall for the plate.
fn gilding(t: f32, a: &Art) -> Svgr<'static> {
    let b0 = a.beat(0);
    let enter = ease_out(progress(t, b0 + 1.3, 1.1));
    let sweep = ease_in_out(progress(t, b0 + 2.3, 1.9));
    let leave = ease_in(progress(t, b0 + 4.4, 1.2));
    let (pcx, pcy, prx) = (812.0, 452.0, 46.0);
    // where the brush's hairs touch: in from the upper right, across the pellet, away again
    let rest = (1080.0, 250.0);
    let (x0, x1, y) = (pcx - prx - 10.0, pcx + prx + 14.0, pcy - 4.0);
    let mut c = (lerp(rest.0, x0, enter), lerp(rest.1, y, enter));
    c = (lerp(c.0, x1, sweep), c.1 - 5.0 * (sweep * PI).sin());
    let contact = (lerp(c.0, rest.0 + 80.0, leave), lerp(c.1, rest.1 - 60.0, leave));
    let tilt = 30.0 - 8.0 * sweep + 10.0 * leave;
    let handle = (tilt.to_radians().sin() * 104.0, -tilt.to_radians().cos() * 104.0);
    let grip = (contact.0 + handle.0, contact.1 + handle.1);

    // Mr. Glister, too big for the plate, leaning in from the right
    let scale = 6.2;
    let mut pose = rig::stand();
    pose.lean = 26.0 + 2.0 * sweep;
    pose.head = 14.0;
    pose.smile = 0.6;
    pose.far_arm = Arm { shoulder: 6.0, elbow: 14.0, wrist: 0.0, hand: Hand::Relaxed };
    pose.near_arm = Arm { shoulder: 40.0, elbow: 40.0, wrist: -6.0, hand: Hand::Grip };
    let pose = rig::alive(pose, t, 7);
    let sh = shoulder_of(&GLISTER, &pose);
    let shoulder_at = (1250.0 + 30.0 * (1.0 - enter), 118.0);
    let place = Place::new(shoulder_at.0 + sh.0 * scale, shoulder_at.1 - sh.1 * scale, scale).flip(true);
    let mut pose = pose;
    pose.near_arm = GLISTER.reach(place, &pose, true, grip_target(&GLISTER, place, &pose, grip));
    let hand = GLISTER.hand_at(place, &pose, true);
    let tip_at = (hand.0 - handle.0, hand.1 - handle.1);
    // the gold follows the brush across the pellet
    let reveal = lerp(pcx - prx - 8.0, pcx + prx + 10.0, sweep);
    let figure = GLISTER.draw(place, &pose, t);

    let sparkle_on = ramp(t, b0 + 3.0, 1.0);
    let mut rng = Rng::new(611);
    let spots: Vec<(f32, f32)> = (0..12).map(|_| (rng.range(pcx - prx, (reveal).min(pcx + prx)), rng.range(pcy - 14.0, pcy + 18.0))).collect();
    let sparkles = twinkles(&spots, t, 16.0, 3);
    // flakes of gold leaf drifting down through the lamplight
    let mut flakes = String::new();
    let mut rng = Rng::new(612);
    for _ in 0..22 {
        let x0 = rng.range(420.0, 1180.0);
        let speed = rng.range(12.0, 26.0);
        let y = (rng.f() * 500.0 + t * speed).rem_euclid(560.0) - 20.0;
        let x = x0 + (t * 1.3 + x0).sin() * 18.0;
        let w = 7.0 * (t * 2.0 + x0).cos().abs() + 1.0;
        let _ = write!(flakes, "M{} {} h{} l2 7 h-{} Z ", n(x), n(y), n(w), n(w));
    }
    let flake_on = ramp(t, b0 + 2.0, 1.5);
    svgr!(<g>
        <defs>
            <clipPath id="ch06-gild"><rect x="-10" y="-10" width={reveal + 10.0} height="812" /></clipPath>
            <radialGradient id="ch06-dark" cx="0.42" cy="0.55" r="0.75">
                <stop offset="0.45" stop-color="#0b0410" stop-opacity="0" />
                <stop offset="1" stop-color="#0b0410" stop-opacity="0.8" />
            </radialGradient>
        </defs>
        {velvet(-10.0, 1630.0, -10.0, 480.0, VELVET, 15, t, 9)}
        <circle cx="330" cy="150" r="560" fill="url(#glow-lamp)" opacity="0.35" />
        {gilders_bench(t, sweep)}
        {cushion(pcx, pcy + 4.0, t)}
        {pellet(pcx, pcy, prx, "#8f908c", "#6f706c")}
        <g clip-path="url(#ch06-gild)">
            {pellet(pcx, pcy, prx, "#f0c75a", GOLD_DEEP)}
            <ellipse cx={pcx - 12.0} cy={pcy - 4.0} rx="22" ry="5" fill="#fff4c8" opacity="0.8" />
        </g>
        <path d={sparkles} fill="#fff6d6" opacity={sparkle_on} />
        {gilders_tip(tip_at.0, tip_at.1, tilt, sweep)}
        {figure}
        <path d={flakes} fill={GOLD} stroke={GOLD_DEEP} stroke-width="0.6" opacity={0.85 * flake_on} />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#ch06-dark)" />
    </g>)
}

// -------------------------------------------------------------------- shot B: the stage

/// A gear wheel of `teeth` teeth.
fn gear(cx: f32, cy: f32, r: f32, teeth: usize, angle: f32) -> String {
    let mut pts = Vec::new();
    for i in 0..teeth * 2 {
        let a0 = (angle + i as f32 * 180.0 / teeth as f32).to_radians();
        let a1 = (angle + (i as f32 + 1.0) * 180.0 / teeth as f32).to_radians();
        let rr = if i % 2 == 0 { r } else { r * 0.8 };
        pts.push((cx + rr * a0.cos(), cy + rr * a0.sin()));
        pts.push((cx + rr * a1.cos(), cy + rr * a1.sin()));
    }
    poly(&pts)
}

/// A jagged electric arc from `a` to `b`, re-struck every few frames.
fn bolt(a: (f32, f32), b: (f32, f32), t: f32, seed: u32, amp: f32) -> String {
    let steps = 12;
    let tick = (t * 15.0).floor();
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let mut pts = Vec::new();
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let off = if i == 0 || i == steps { 0.0 } else { noise(tick * 7.31 + i as f32 * 1.91, seed) * amp * (u * PI).sin() };
        pts.push((lerp(a.0, b.0, u) - dy / len * off, lerp(a.1, b.1, u) + dx / len * off));
    }
    polyline(&pts)
}

/// A jagged arc that leaps from `a` to `b` by way of a high curve through `via`.
fn bolt_via(a: (f32, f32), via: (f32, f32), b: (f32, f32), t: f32, seed: u32, amp: f32) -> String {
    let steps = 18;
    let tick = (t * 15.0).floor();
    let mut pts = Vec::new();
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let (x, y) = ((1.0 - u) * (1.0 - u) * a.0 + 2.0 * u * (1.0 - u) * via.0 + u * u * b.0, (1.0 - u) * (1.0 - u) * a.1 + 2.0 * u * (1.0 - u) * via.1 + u * u * b.1);
        let off = if i == 0 || i == steps { 0.0 } else { amp * (u * PI).sin() };
        pts.push((x + noise(tick * 5.7 + i as f32 * 2.3, seed) * off, y + noise(tick * 3.1 + i as f32 * 1.7, seed + 9) * off));
    }
    polyline(&pts)
}

/// The theatre's painted backdrop: a sunburst behind the pellet, stars, a gilded city.
fn backdrop(t: f32) -> Svgr<'static> {
    let mut rays = String::new();
    let (cx, cy) = (880.0, 330.0);
    for i in 0..28 {
        let a0 = (i as f32 * 360.0 / 28.0 + t * 1.5).to_radians();
        let a1 = a0 + (360.0f32 / 56.0).to_radians();
        let _ = write!(rays, "M{} {} L{} {} L{} {} Z ", n(cx), n(cy), n(cx + 1400.0 * a0.cos()), n(cy + 1400.0 * a0.sin()), n(cx + 1400.0 * a1.cos()), n(cy + 1400.0 * a1.sin()));
    }
    let mut rng = Rng::new(620);
    let stars: Vec<(f32, f32)> = (0..26).map(|_| (rng.range(160.0, 1460.0), rng.range(110.0, 400.0))).collect();
    let mut city = String::from("M100 560 ");
    let mut windows = String::new();
    let mut x = 100.0;
    let mut rng = Rng::new(621);
    while x < 1530.0 {
        let w = rng.range(40.0, 90.0);
        let h = rng.range(40.0, 120.0);
        let dome = rng.f() < 0.15;
        if dome {
            let _ = write!(city, "L{} {} Q{} {} {} {} ", n(x), n(560.0 - h), n(x + w * 0.5), n(560.0 - h - w * 0.7), n(x + w), n(560.0 - h));
        } else {
            let _ = write!(city, "L{} {} L{} {} ", n(x), n(560.0 - h), n(x + w), n(560.0 - h));
        }
        for k in 0..3 {
            if rng.f() < 0.6 {
                let _ = write!(windows, "M{} {} h5 v7 h-5 Z ", n(x + 8.0 + k as f32 * 14.0), n(560.0 - h + 14.0 + rng.range(0.0, h * 0.5)));
            }
        }
        x += w;
    }
    city.push_str("L1530 560 Z");
    svgr!(<g>
        <rect x="60" y="40" width="1500" height="560" fill="#2a1636" />
        <path d={rays} fill={GOLD} opacity="0.11" />
        <circle cx={cx} cy={cy} r="300" fill="url(#glow-gold)" opacity="0.4" />
        <path d={twinkles(&stars, t, 9.0, 1)} fill="#e8c46a" opacity="0.8" />
        <path d={city} fill="#1d0f26" stroke="#5b3d6a" stroke-width="1.5" />
        <path d={windows} fill={GOLD} opacity="0.75" />
        <rect x="60" y="40" width="1500" height="560" fill="url(#hatch-1)" opacity="0.12" />
    </g>)
}

/// The boards of the stage, from the backdrop's foot to the footlights.
fn stage_floor() -> Svgr<'static> {
    let mut boards = String::new();
    for i in 0..=26 {
        let u = i as f32 / 26.0;
        let _ = write!(boards, "M{} 560 L{} 660 ", n(lerp(80.0, 1540.0, u)), n(lerp(-120.0, 1740.0, u)));
    }
    let _ = write!(boards, "M40 586 H1580 M20 616 H1600");
    svgr!(<g>
        <path d="M60 560 L1560 560 L1640 662 L-20 662 Z" fill="#5b3420" />
        <path d={boards} stroke="#2a160c" stroke-width="1.6" fill="none" opacity="0.7" />
        <path d="M60 560 L1560 560 L1640 662 L-20 662 Z" fill="url(#hatch-h)" opacity="0.15" />
        <rect x="60" y="556" width="1500" height="6" fill="#1a0c08" opacity="0.6" />
    </g>)
}

/// Mr. Glister's Oracle: a mahogany cabinet of dials, a brass neck, and a great glass eye
/// whose brass lids open (`open`), looking toward `gaze` (-1 left .. 1 right).
fn oracle(t: f32, open: f32, gaze: (f32, f32), hum: f32) -> Svgr<'static> {
    let (ex, ey, er) = (1255.0, 300.0, 76.0);
    let lid = open * (er - 4.0);
    let mut dials = String::new();
    let mut needles = String::new();
    for (i, x) in [1182.0f32, 1255.0, 1328.0].into_iter().enumerate() {
        let _ = write!(dials, "M{} 526 m-24 0 a24 24 0 1 0 48 0 a24 24 0 1 0 -48 0 ", n(x));
        let a = (-60.0 + 120.0 * (0.5 + 0.5 * noise(t * (2.0 + i as f32) * (0.3 + hum), 40 + i as u32))).to_radians();
        let _ = write!(needles, "M{} 532 L{} {} ", n(x), n(x + 19.0 * a.sin()), n(532.0 - 19.0 * a.cos()));
    }
    let mut ticks = String::new();
    for x in [1182.0f32, 1255.0, 1328.0] {
        for k in 0..7 {
            let a = (-60.0 + k as f32 * 20.0f32).to_radians();
            let _ = write!(ticks, "M{} {} L{} {} ", n(x + 20.0 * a.sin()), n(532.0 - 20.0 * a.cos()), n(x + 15.0 * a.sin()), n(532.0 - 15.0 * a.cos()));
        }
    }
    let mut iris = String::new();
    let (px, py) = (ex + gaze.0 * 14.0, ey + gaze.1 * 10.0);
    for k in 0..24 {
        let a = (k as f32 * 15.0).to_radians();
        let _ = write!(iris, "M{} {} L{} {} ", n(px + 13.0 * a.cos()), n(py + 13.0 * a.sin()), n(px + 36.0 * a.cos()), n(py + 36.0 * a.sin()));
    }
    let spin = t * 40.0;
    let crank = (t * 1.6).to_radians() * 60.0;
    let valve = |x: f32| {
        svgr!(<g>
            <path d={format!("M{} 470 L{} 434 Q{} 414 {} 434 L{} 470 Z", n(x - 10.0), n(x - 10.0), n(x), n(x + 10.0), n(x + 10.0))} fill="#e9d6b0" stroke={INK} stroke-width="1.5" opacity="0.9" />
            <circle cx={x} cy="446" r="16" fill="url(#glow-lamp)" opacity={0.4 + 0.5 * hum} />
            <path d={format!("M{} 456 v-14 l4 -4 l4 4 v14", n(x - 4.0))} stroke="#c0421f" stroke-width="1.4" fill="none" />
        </g>)
    };
    svgr!(<g>
        <ellipse cx="1255" cy="606" rx="170" ry="14" fill="#000000" opacity="0.45" />
        // the cabinet
        <rect x="1130" y="470" width="250" height="134" fill="#5a2a1a" stroke={INK} stroke-width="2.5" />
        <rect x="1130" y="470" width="250" height="134" fill="url(#hatch-2)" opacity="0.18" />
        <rect x="1142" y="482" width="226" height="110" fill="none" stroke="#2a120b" stroke-width="2" />
        <path d="M1130 470 l18 0 l-18 18 Z M1380 470 l-18 0 l18 18 Z M1130 604 l18 0 l-18 -18 Z M1380 604 l-18 0 l18 -18 Z" fill={GILT} stroke={INK} stroke-width="1" />
        <path d={dials} fill="#efe6cf" stroke={INK} stroke-width="2" />
        <path d={ticks} stroke={INK} stroke-width="1.2" />
        <path d={needles} stroke={RED_INK} stroke-width="2" stroke-linecap="round" />
        <rect x="1203" y="566" width="104" height="22" fill={GILT} stroke={INK} stroke-width="1.5" />
        <text x="1255" y="582" text-anchor="middle" font-family={SERIF_SC} font-size="14" fill={INK}>"The Oracle"</text>
        // the crank and its gear
        <path d={gear(1398.0, 536.0, 26.0, 12, spin)} fill="#b08d57" stroke={INK} stroke-width="1.5" />
        <circle cx="1398" cy="536" r="7" fill="#6b4a22" stroke={INK} stroke-width="1.2" />
        <path d={format!("M1398 536 L{} {}", n(1398.0 + 30.0 * crank.cos()), n(536.0 + 30.0 * crank.sin()))} stroke={INK} stroke-width="4" stroke-linecap="round" />
        // valves
        {valve(1162.0)}
        {valve(1348.0)}
        // insulators and copper spheres
        <path d="M1150 470 L1150 352 M1360 470 L1360 352" stroke="#bcd6d8" stroke-width="9" opacity="0.8" />
        <path d="M1150 470 L1150 352 M1360 470 L1360 352" stroke={INK} stroke-width="1.2" stroke-dasharray="3 6" />
        <circle cx="1150" cy="334" r="22" fill="#b5652c" stroke={INK} stroke-width="2" />
        <circle cx="1360" cy="334" r="22" fill="#b5652c" stroke={INK} stroke-width="2" />
        <circle cx="1143" cy="326" r="7" fill="#f3c39a" opacity="0.8" />
        <circle cx="1353" cy="326" r="7" fill="#f3c39a" opacity="0.8" />
        // the brass neck
        <path d="M1232 470 L1238 378 L1272 378 L1278 470 Z" fill="#b08d57" stroke={INK} stroke-width="2" />
        <path d="M1228 452 H1282 M1232 420 H1278 M1236 394 H1274" stroke={INK} stroke-width="3" />
        // the eye
        <circle cx={ex} cy={ey} r={er + 12.0} fill={GILT} stroke={INK} stroke-width="2.5" />
        <circle cx={ex} cy={ey} r={er + 12.0} fill="url(#hatch-1)" opacity="0.2" />
        <path d={(0..16).map(|k| { let a = (k as f32 * 22.5f32).to_radians(); format!("M{} {} L{} {} ", n(ex + (er + 2.0) * a.cos()), n(ey + (er + 2.0) * a.sin()), n(ex + (er + 11.0) * a.cos()), n(ey + (er + 11.0) * a.sin())) }).collect::<String>()} stroke={INK} stroke-width="2" />
        <circle cx={ex} cy={ey} r={er} fill="#0d1416" stroke={INK} stroke-width="2" />
        <g clip-path="url(#ch06-eye)">
            <circle cx={px} cy={py} r="38" fill="#3f7f5a" />
            <path d={iris} stroke="#c9e6a0" stroke-width="2" opacity="0.8" />
            <circle cx={px} cy={py} r="38" fill="url(#glow-green)" opacity={0.25 + 0.5 * hum} />
            <circle cx={px} cy={py} r={13.0 - 4.0 * hum} fill="#050808" />
            <circle cx={px - 9.0} cy={py - 11.0} r="6" fill="#ffffff" opacity="0.85" />
            <path d={format!("M{} {} H{} V{} H{} Z", n(ex - er), n(ey - er), n(ex + er), n(ey - lid), n(ex - er))} fill="#9c7a3c" stroke={INK} stroke-width="2" />
            <path d={format!("M{} {} H{} V{} H{} Z", n(ex - er), n(ey + er), n(ex + er), n(ey + lid), n(ex - er))} fill="#8a6a30" stroke={INK} stroke-width="2" />
            <path d={format!("M{} {} H{} M{} {} H{}", n(ex - er), n(ey - lid - 10.0), n(ex + er), n(ex - er), n(ey + lid + 10.0), n(ex + er))} stroke={INK} stroke-width="1.2" opacity="0.6" />
        </g>
        <ellipse cx={ex - 30.0} cy={ey - 34.0} rx="26" ry="12" fill="#ffffff" opacity="0.25" transform={format!("rotate(-30 {} {})", n(ex - 30.0), n(ey - 34.0))} />
    </g>)
}

/// The marble pedestal with its magnet dish, and the pellet floating above it.
fn pedestal(t: f32, glow: f32) -> Svgr<'static> {
    let bob = 5.0 * (t * 1.8).sin();
    let py = 420.0 + bob;
    let mut coil = String::new();
    for k in 0..7 {
        let _ = write!(coil, "M{} 470 q4 8 0 16 ", n(856.0 + k as f32 * 8.0));
    }
    svgr!(<g>
        <ellipse cx="880" cy="604" rx="78" ry="10" fill="#000000" opacity="0.4" />
        <path d="M836 604 L846 584 L914 584 L924 604 Z" fill="#d9d2c4" stroke={INK} stroke-width="2" />
        <path d="M852 584 L858 500 L902 500 L908 584 Z" fill="#e8e1d2" stroke={INK} stroke-width="2" />
        <path d="M864 584 L866 500 M880 584 V500 M894 584 L894 500" stroke="#b9ae9a" stroke-width="1.5" />
        <path d="M870 520 q10 18 -2 40 M898 530 q-6 20 4 34" stroke="#8a8f99" stroke-width="1" fill="none" opacity="0.7" />
        <path d="M842 500 L918 500 L912 488 L848 488 Z" fill="#d9d2c4" stroke={INK} stroke-width="2" />
        <ellipse cx="880" cy="484" rx="52" ry="10" fill="#b08d57" stroke={INK} stroke-width="2" />
        <path d={coil} stroke="#b5652c" stroke-width="2.5" fill="none" />
        <ellipse cx="880" cy="472" rx="44" ry="8" fill="#7a6a5a" stroke={INK} stroke-width="1.5" />
        <circle cx="880" cy={py} r={70.0 + 30.0 * glow} fill="url(#glow-white)" opacity={0.25 + 0.55 * glow} />
        <ellipse cx="880" cy="472" rx={26.0 - bob} ry="4" fill="#000000" opacity="0.3" />
        {pellet(880.0, py, 24.0, "#8f908c", "#6f706c")}
    </g>)
}

/// An electric lamp on a brass standard, its filament lit by `lit`.
fn bulb(x: f32, lit: f32, t: f32) -> Svgr<'static> {
    let flick = lit * (0.85 + 0.15 * noise(t * 13.0, 5));
    svgr!(<g>
        <ellipse cx={x} cy="604" rx="44" ry="8" fill="#000000" opacity="0.4" />
        <path d={format!("M{} 604 L{} 592 L{} 592 L{} 604 Z M{} 592 L{} 410 L{} 410 L{} 592 Z", n(x - 34.0), n(x - 24.0), n(x + 24.0), n(x + 34.0), n(x - 5.0), n(x - 4.0), n(x + 4.0), n(x + 5.0))} fill="#b08d57" stroke={INK} stroke-width="2" />
        <rect x={x - 14.0} y="392" width="28" height="22" fill="#9c7a3c" stroke={INK} stroke-width="2" />
        <path d={format!("M{} 392 C{} 380 {} 360 {} 340 C{} 300 {} 300 {} 340 C{} 360 {} 380 {} 392 Z", n(x - 12.0), n(x - 12.0), n(x - 36.0), n(x - 36.0), n(x - 36.0), n(x + 36.0), n(x + 36.0), n(x + 36.0), n(x + 12.0), n(x + 12.0))} fill="#e9eef0" fill-opacity={0.25 + 0.5 * flick} stroke={INK} stroke-width="2" />
        <circle cx={x} cy="344" r={60.0 + 90.0 * flick} fill="url(#glow-lamp)" opacity={flick} />
        <path d={format!("M{} 384 L{} 350 l6 -8 l6 8 l6 -8 l6 8 l6 -8 L{} 384", n(x - 6.0), n(x - 15.0), n(x + 6.0))} stroke={if lit > 0.3 { "#fff3c8" } else { "#5a4a3a" }} stroke-width="2" fill="none" />
        <ellipse cx={x - 14.0} cy="334" rx="7" ry="14" fill="#ffffff" opacity="0.5" />
    </g>)
}

/// The red curtains at either side, tied back, and the swagged valance with its fringe.
fn curtains(t: f32) -> Svgr<'static> {
    let side = |flip: bool| {
        let fx = |x: f32| if flip { 1620.0 - x } else { x };
        let inner = |y: f32| -> f32 {
            if y < 470.0 {
                lerp(250.0, 140.0, (y.max(0.0) / 470.0).powf(1.4))
            } else {
                lerp(140.0, 236.0, ((y - 470.0) / 192.0).clamp(0.0, 1.0).powf(0.8))
            }
        };
        let mut outline = format!("M{} -10 ", n(fx(-20.0)));
        for k in 0..=24 {
            let y = -10.0 + k as f32 * 28.0;
            let _ = write!(outline, "L{} {} ", n(fx(inner(y))), n(y));
        }
        let _ = write!(outline, "L{} 672 Z", n(fx(-20.0)));
        let mut folds = String::new();
        for f in 0..7 {
            let u = (f as f32 + 0.5) / 7.0;
            let mut d = String::new();
            for k in 0..=24 {
                let y = -10.0 + k as f32 * 28.0;
                let x = lerp(-20.0, inner(y), u) + noise(y * 0.01 + f as f32, 30) * 3.0 + (t * 0.4 + f as f32).sin() * 1.5;
                let _ = write!(d, "{}{} {} ", if k == 0 { "M" } else { "L" }, n(fx(x)), n(y));
            }
            folds.push_str(&d);
        }
        let tie = (fx(150.0), 470.0);
        svgr!(<g>
            <path d={outline.clone()} fill={CRIMSON} stroke={INK} stroke-width="2.5" />
            <path d={folds} fill="none" stroke="#4a0a14" stroke-width="14" opacity="0.55" stroke-linecap="round" />
            <path d={outline} fill="url(#hatch-2)" opacity="0.2" />
            <path d={format!("M{} {} Q{} {} {} {}", n(fx(-20.0)), n(tie.1 - 10.0), n(fx(70.0)), n(tie.1 + 18.0), n(tie.0), n(tie.1))} stroke={GOLD} stroke-width="7" fill="none" />
            <path d={format!("M{} {} l-8 34 h16 Z", n(tie.0), n(tie.1))} fill={GOLD} stroke={INK} stroke-width="1.5" />
            <circle cx={tie.0} cy={tie.1} r="8" fill={GOLD} stroke={INK} stroke-width="1.5" />
        </g>)
    };
    let mut swags = String::new();
    let mut fringe = String::new();
    for k in 0..5 {
        let x0 = 40.0 + k as f32 * 308.0;
        let _ = write!(swags, "M{} 0 L{} 64 Q{} 128 {} 64 L{} 0 Z ", n(x0), n(x0), n(x0 + 154.0), n(x0 + 308.0), n(x0 + 308.0));
        for i in 0..22 {
            let u = i as f32 / 21.0;
            let x = x0 + u * 308.0;
            let y = 64.0 + 64.0 * (1.0 - (2.0 * u - 1.0).powi(2)) * 0.98;
            let _ = write!(fringe, "M{} {} v12 ", n(x), n(y));
        }
    }
    svgr!(<g>
        {side(false)}
        {side(true)}
        <rect x="-10" y="-10" width="1640" height="44" fill="#5e1220" stroke={INK} stroke-width="2" />
        <path d={swags.clone()} fill={CRIMSON} stroke={INK} stroke-width="2.5" />
        <path d={swags} fill="url(#hatch-1)" opacity="0.25" />
        <path d={fringe} stroke={GOLD} stroke-width="2.5" />
        <path d="M-10 34 H1630" stroke={GOLD} stroke-width="5" />
        <ellipse cx="810" cy="30" rx="70" ry="40" fill={GILT} stroke={INK} stroke-width="2.5" />
        <ellipse cx="810" cy="30" rx="56" ry="30" fill="#3b1f4a" stroke={INK} stroke-width="1.5" />
        <text x="810" y="44" text-anchor="middle" font-family={SCRIPT} font-size="38" fill={GOLD}>"Q.G."</text>
    </g>)
}

/// Gas footlights in their tin hoods along the front of the stage.
fn footlights(t: f32) -> Svgr<'static> {
    let mut hoods = String::new();
    let mut glows = Vec::new();
    for k in 0..10 {
        let x = 200.0 + k as f32 * 135.0;
        let _ = write!(hoods, "M{} 664 C{} 640 {} 640 {} 664 Z ", n(x - 34.0), n(x - 30.0), n(x + 30.0), n(x + 34.0));
        let f = 0.8 + 0.2 * noise(t * 6.0 + k as f32 * 3.0, 70);
        glows.push(svgr!(<ellipse cx={x} cy="640" rx={90.0 * f} ry={46.0 * f} fill="url(#glow-lamp)" opacity="0.75" />));
    }
    svgr!(<g>
        {glows}
        <path d={hoods} fill="#3a3a36" stroke={INK} stroke-width="2" />
        <rect x="-10" y="662" width="1640" height="20" fill={GILT} stroke={INK} stroke-width="2" />
        <path d="M-10 668 H1630 M-10 676 H1630" stroke={GOLD_DEEP} stroke-width="1.5" />
    </g>)
}

/// The front rows: hats, bonnets and the backs of heads, rimmed with footlight.
fn pit(t: f32, cheer: f32) -> Svgr<'static> {
    let mut heads = String::new();
    let mut rims = String::new();
    let mut rng = Rng::new(630);
    let mut x = 300.0;
    while x < 1330.0 {
        let bob = cheer * 6.0 * (t * 5.0 + x).sin().abs();
        let y = rng.range(730.0, 752.0) - bob;
        let r = rng.range(16.0, 19.0);
        let top = y - 37.0 - r;
        // shoulders and the back of the head
        let _ = write!(heads, "M{} {} q42 -30 84 0 v60 h-84 Z ", n(x - 42.0), n(y + 14.0));
        let _ = write!(heads, "M{} {} a{} {} 0 1 0 {} 0 a{} {} 0 1 0 {} 0 Z ", n(x - r), n(y - 37.0), n(r), n(r * 1.05), n(2.0 * r), n(r), n(r * 1.05), n(-2.0 * r));
        match (rng.f() * 4.0) as u32 {
            0 => {
                let _ = write!(heads, "M{} {} h24 v-38 h-24 Z M{} {} h42 v6 h-42 Z ", n(x - 12.0), n(top + 4.0), n(x - 21.0), n(top + 4.0));
                let _ = write!(rims, "M{} {} h24 M{} {} h42 ", n(x - 12.0), n(top - 34.0), n(x - 21.0), n(top + 4.0));
            }
            1 => {
                let _ = write!(heads, "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z ", n(x - r - 6.0), n(y - 26.0), n(x - r - 8.0), n(top - 6.0), n(x - 4.0), n(top - 12.0), n(x + 6.0), n(top - 8.0), n(x + r + 6.0), n(top - 2.0), n(x + r + 8.0), n(y - 30.0), n(x + r + 4.0), n(y - 24.0));
                let _ = write!(rims, "M{} {} C{} {} {} {} {} {} ", n(x - r - 6.0), n(y - 26.0), n(x - r - 8.0), n(top - 6.0), n(x - 4.0), n(top - 12.0), n(x + 6.0), n(top - 8.0));
            }
            2 => {
                let _ = write!(heads, "M{} {} q16 -34 32 0 Z M{} {} h44 v5 h-44 Z ", n(x - 16.0), n(top + 8.0), n(x - 22.0), n(top + 6.0));
                let _ = write!(rims, "M{} {} q16 -34 32 0 ", n(x - 16.0), n(top + 8.0));
            }
            _ => {
                let _ = write!(rims, "M{} {} a{} {} 0 0 1 {} 0 ", n(x - r), n(y - 37.0), n(r), n(r), n(2.0 * r));
            }
        }
        x += rng.range(58.0, 84.0);
    }
    svgr!(<g>
        <rect x="-10" y="682" width="1640" height="130" fill="#0f0910" />
        <path d={heads} fill="#1d1219" />
        <path d={rims} fill="none" stroke={GOLD} stroke-width="2.5" opacity="0.5" />
    </g>)
}

/// Gold coins raining down from `start`, each spinning as it falls.
fn coin_shower(t: f32, start: f32, count: usize, x0: f32, x1: f32, seed: u64) -> Svgr<'static> {
    let mut faces = String::new();
    let mut glints = String::new();
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let t0 = start + rng.range(0.0, 1.3);
        let x = rng.range(x0, x1);
        let vx = rng.range(-30.0, 30.0);
        let spin0 = rng.range(0.0, 6.0);
        let spin_rate = rng.range(6.0, 12.0);
        let dt = t - t0;
        if dt <= 0.0 {
            continue;
        }
        let y = -30.0 + 120.0 * dt + 0.5 * 760.0 * dt * dt;
        if y > 840.0 {
            continue;
        }
        let x = x + vx * dt;
        let s = (spin0 + dt * spin_rate).cos();
        let rx = (12.0 * s.abs()).max(1.5);
        let _ = write!(faces, "M{} {} a{} 12 0 1 0 {} 0 a{} 12 0 1 0 {} 0 ", n(x - rx), n(y), n(rx), n(2.0 * rx), n(rx), n(-2.0 * rx));
        if s.abs() > 0.8 {
            let _ = write!(glints, "M{} {} l3 -3 ", n(x - 4.0), n(y - 2.0));
        }
    }
    svgr!(<g>
        <path d={faces} fill={GOLD} stroke={INK} stroke-width="1.4" />
        <path d={glints} stroke="#fff6d6" stroke-width="2.5" stroke-linecap="round" />
    </g>)
}

/// Shot B: Mr. Glister's theatre: he walks on, tips his hat, shows his coat, his Oracle and
/// his floating pellet; the Oracle's arcs light a lamp through the pellet; a banner; coins.
fn stage(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let b2 = a.beat(2);
    let coat = b1 + 4.5;
    let oracle_at = b1 + 7.1;
    let pellet_at = b1 + 9.4;
    let rich = b2 + 6.9;
    let scale = 1.85;
    let ground = 612.0;
    let walk_u = ease_out(progress(t, b1 - 0.4, 3.4));
    let gx = lerp(110.0, 560.0, walk_u);
    let walking = 1.0 - ramp(t, b1 + 2.6, 0.6);
    let phase = (gx - 110.0) / (75.0 * scale) * PI;
    let place = Place::new(gx, ground, scale);
    let stand = Pose {
        lean: -3.0,
        head: -4.0,
        smile: 0.55,
        brow: 0.35,
        far_arm: Arm { shoulder: -25.0, elbow: 75.0, wrist: 10.0, hand: Hand::Fist },
        ..rig::stand()
    };
    let mut walk = rig::walk(phase, 0.85);
    walk.smile = 0.5;
    walk.head = -3.0;
    let mut pose = blend(&stand, &walk, walking);
    // he tips his hat
    let mut hat = pose;
    hat.lean = 6.0;
    hat.head = 6.0;
    hat.near_arm = GLISTER.reach(place, &hat, true, place.to_plate((14.0, -176.0)));
    hat.near_arm.hand = Hand::Open;
    hat.near_arm.wrist = -30.0;
    pose = blend(&pose, &hat, window(t, b1 + 3.2, b1 + 5.0, 0.45));
    // "a coat the colour of ambition": a hand on his lapel, chin up
    let mut lapel = stand;
    lapel.head = -9.0;
    lapel.smile = 0.85;
    lapel.near_arm = GLISTER.reach(place, &lapel, true, place.to_plate((14.0, -146.0)));
    lapel.near_arm.hand = Hand::Grip;
    lapel.near_arm.wrist = -20.0;
    pose = blend(&pose, &lapel, window(t, coat - 0.2, oracle_at - 0.3, 0.5));
    // the Oracle: he points at it
    let mut point = stand;
    point.near_arm = Arm { shoulder: 96.0, elbow: 2.0, wrist: 0.0, hand: Hand::Point };
    point.brow = 0.6;
    pose = blend(&pose, &point, window(t, oracle_at - 0.3, pellet_at - 0.2, 0.45));
    // the pellet: an open palm beneath it
    let mut present = stand;
    present.lean = 4.0;
    present.near_arm = Arm { shoulder: 72.0, elbow: 18.0, wrist: -26.0, hand: Hand::Open };
    present.look = -0.3;
    pose = blend(&pose, &present, ramp(t, pellet_at - 0.2, 0.5));
    // "It would carry electricity without the smallest loss": arms wide
    let mut wide = stand;
    wide.lean = -6.0;
    wide.head = -8.0;
    wide.smile = 0.7;
    wide.near_arm = Arm { shoulder: 128.0, elbow: 22.0, wrist: -10.0, hand: Hand::Open };
    wide.far_arm = Arm { shoulder: 112.0, elbow: 26.0, wrist: -10.0, hand: Hand::Open };
    pose = blend(&pose, &wide, ramp(t, b2 - 0.2, 0.6));
    let mut rich_pose = wide;
    rich_pose.near_arm = Arm { shoulder: 162.0, elbow: 10.0, wrist: -10.0, hand: Hand::Open };
    rich_pose.far_arm = Arm { shoulder: 150.0, elbow: 14.0, wrist: -10.0, hand: Hand::Open };
    rich_pose.smile = 1.0;
    rich_pose.head = -12.0;
    pose = blend(&pose, &rich_pose, ramp(t, rich - 0.4, 0.6));
    pose.mouth = (talk(t, oracle_at - 0.4, b1 + 12.6, 17) + talk(t, b2 - 0.1, b2 + 8.8, 19)).min(1.0);
    let pose = rig::alive(pose, t, 7);
    let glister = GLISTER.draw(place, &pose, t);
    // his shadow on the backdrop, thrown up by the footlights
    let shadow_place = Place::new(gx + 60.0, ground - 40.0, scale * 1.22);
    let shadow = GLISTER.draw(shadow_place, &pose, t);

    let eye = ramp(t, oracle_at - 0.1, 0.8);
    let roam = (-0.2 + 0.6 * noise(t * 0.6, 3), 0.3 * noise(t * 0.8, 4));
    let fix = ramp(t, pellet_at - 0.4, 0.6);
    let gaze = (lerp(roam.0, -0.9, fix), lerp(roam.1, 0.5, fix));
    let arcs_on = window(t, b2 + 0.2, b2 + 8.7, 0.15);
    let hum = ramp(t, oracle_at, 1.0) * 0.4 + arcs_on * 0.6;
    let glow = ramp(t, pellet_at - 0.2, 0.8) * 0.6 + arcs_on * 0.4;
    let lamp_lit = ramp(t, b2 + 0.5, 0.3);
    let py = 420.0 + 5.0 * (t * 1.8).sin();
    let arcs = if arcs_on > 0.0 {
        let d1 = bolt((1150.0, 334.0), (902.0, py), t, 1, 26.0);
        let d2 = bolt_via((858.0, py), (600.0, 150.0), (330.0, 352.0), t, 2, 30.0);
        let d3 = bolt((1360.0, 334.0), (1150.0, 334.0), t, 3, 18.0);
        let d = format!("{d1} {d2} {d3}");
        svgr!(<g opacity={arcs_on}>
            <path d={d.clone()} stroke={CRYSTAL} stroke-width="9" fill="none" opacity="0.35" stroke-linejoin="round" />
            <path d={d} stroke="#ffffff" stroke-width="2.4" fill="none" stroke-linejoin="round" />
        </g>)
    } else {
        Svgr::default()
    };
    // the banner unrolls from the valance
    let unroll = ease_out(progress(t, b2 + 0.6, 1.6));
    let banner = if unroll > 0.0 {
        svgr!(<g transform={format!("translate(0 96) scale(1 {:.3}) translate(0 -96)", unroll.max(0.01))}>
            <path d="M380 96 L1240 96 L1240 170 L1218 156 L1196 170 L1196 176 L424 176 L424 170 L402 156 L380 170 Z" fill="#000000" opacity="0.3" transform="translate(8 8)" />
            <path d="M380 96 L1240 96 L1240 170 L1218 156 L1196 170 L424 170 L402 156 L380 170 Z" fill="#efe3c4" stroke={INK} stroke-width="2.5" />
            <path d="M392 104 H1228 M392 162 H1228" stroke={GOLD} stroke-width="3" />
            <text x="810" y="145" text-anchor="middle" font-family={DISPLAY_SC} font-size="34" letter-spacing="1" fill={CRIMSON}>"Glisterium · Lossless at Room Temperature"</text>
        </g>)
    } else {
        Svgr::default()
    };
    // two of the audience, close, looking up
    let cheer = ramp(t, rich - 0.2, 0.6);
    let woman = londoner(13, true, Hat::Bonnet);
    let wp = Place::new(96.0, 1096.0, 2.45);
    let mut wpose = rig::stand();
    wpose.head = -16.0;
    wpose.look = 0.8;
    wpose.mouth = 0.25 * ramp(t, b1 + 9.0, 1.0) + 0.4 * cheer;
    wpose.smile = 0.3 + 0.5 * cheer;
    wpose.near_arm = Arm { shoulder: lerp(20.0, 150.0, cheer), elbow: lerp(100.0, 20.0, cheer), wrist: 0.0, hand: Hand::Open };
    let wpose = rig::alive(wpose, t, 21);
    let man = londoner(52, false, Hat::Top);
    let mp = Place::new(1530.0, 1112.0, 2.55).flip(true);
    let mut mpose = rig::stand();
    mpose.head = -14.0;
    mpose.look = 0.7;
    mpose.brow = 0.6;
    mpose.mouth = 0.2 + 0.4 * cheer;
    mpose.smile = 0.6 * cheer;
    mpose.near_arm = Arm { shoulder: lerp(10.0, 160.0, cheer), elbow: lerp(30.0, 10.0, cheer), wrist: 0.0, hand: Hand::Open };
    let mpose = rig::alive(mpose, t, 23);

    let (z, cx, cy) = track(t, &[
        (0.0, 0.0, 1.0, 810.0, 396.0),
        (coat - 0.3, 1.4, 2.25, 600.0, 400.0),
        (oracle_at - 0.2, 1.3, 1.5, 1080.0, 380.0),
        (pellet_at - 0.2, 1.3, 2.3, 820.0, 430.0),
        (b1 + 12.2, 1.6, 1.45, 760.0, 390.0),
        (b2 - 0.2, 1.8, 1.08, 810.0, 380.0),
        (rich - 0.5, 1.4, 1.0, 810.0, 396.0),
    ]);
    svgr!(<g>
        <defs>
            <clipPath id="ch06-eye"><circle cx="1255" cy="300" r="76" /></clipPath>
            <filter id="ch06-flat" x="-20%" y="-20%" width="140%" height="140%">
                <feFlood flood-color="#12060e" />
                <feComposite in2="SourceGraphic" operator="in" />
            </filter>
        </defs>
        <rect x="-10" y="-10" width="1640" height="812" fill="#0f0910" />
        <g transform={view(z, cx, cy)}>
            {backdrop(t)}
            <g filter="url(#ch06-flat)" opacity="0.4">{shadow}</g>
            {stage_floor()}
            <ellipse cx="880" cy="640" rx="540" ry="60" fill="url(#glow-lamp)" opacity="0.25" />
            {bulb(330.0, lamp_lit, t)}
            {pedestal(t, glow)}
            {oracle(t, eye, gaze, hum)}
            <ellipse cx={gx + 10.0} cy={ground + 2.0} rx="70" ry="9" fill="#000000" opacity="0.45" />
            {glister}
            {arcs}
            {curtains(t)}
            {banner}
            {footlights(t)}
            {pit(t, cheer)}
            {woman.draw(wp, &wpose, t)}
            {man.draw(mp, &mpose, t)}
            {coin_shower(t, rich, 46, 140.0, 1480.0, 640)}
        </g>
    </g>)
}

// ------------------------------------------------------------------- shot C: the shares

/// A share certificate, held at its bottom centre (x, y), tilted by `angle`.
fn certificate(x: f32, y: f32, angle: f32, s: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {}) rotate({}) scale({:.3})", n(x), n(y), n(angle), s)}>
        <rect x="-34" y="-50" width="68" height="50" fill="#f1e8d0" stroke={INK} stroke-width="1.4" />
        <rect x="-30" y="-46" width="60" height="42" fill="none" stroke={GOLD} stroke-width="2.2" />
        <path d="M-20 -30 H20 M-22 -22 H22 M-22 -16 H14" stroke={INK_SOFT} stroke-width="1.2" />
        <text x="0" y="-36" text-anchor="middle" font-family={SERIF_SC} font-size="7.5" fill={CRIMSON}>"Glisterium"</text>
        <circle cx="18" cy="-11" r="5" fill={RED_INK} stroke={INK} stroke-width="0.8" />
    </g>)
}

/// A drawstring purse of blue cloth, its mouth tipped by `tip` (0 upright .. 1 pouring).
fn purse(x: f32, y: f32, tip: f32) -> Svgr<'static> {
    let angle = -150.0 * tip;
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x), n(y), n(angle))}>
        <path d="M-6 -2 C-18 4 -20 24 -10 30 C-4 34 6 34 12 30 C22 24 18 4 6 -2 Z" fill="#46597a" stroke={INK} stroke-width="1.6" />
        <path d="M-7 -2 Q0 4 7 -2" fill="none" stroke="#d9cfb8" stroke-width="2" />
        <path d="M-10 14 q6 4 14 2 M-4 22 q4 2 8 0" stroke="#2c3a52" stroke-width="1.2" fill="none" />
    </g>)
}

/// The theatre's portico in the evening: balustrade, columns, playbills, bunting and gas.
fn portico(t: f32) -> Svgr<'static> {
    let mut rustic = String::new();
    for k in 0..12 {
        let _ = write!(rustic, "M-10 {} H1630 ", n(214.0 + k as f32 * 38.0));
    }
    let mut dentils = String::new();
    for k in 0..82 {
        let _ = write!(dentils, "M{} 176 h10 v10 h-10 Z ", n(k as f32 * 20.0));
    }
    let mut balusters = String::new();
    for k in 0..64 {
        let x = k as f32 * 26.0;
        let _ = write!(balusters, "M{} 98 C{} 88 {} 80 {} 74 L{} 74 C{} 80 {} 88 {} 98 Z ", n(x + 4.0), n(x), n(x + 10.0), n(x + 6.0), n(x + 14.0), n(x + 10.0), n(x + 20.0), n(x + 16.0));
    }
    let column = |x: f32| {
        let mut flutes = String::new();
        for k in 0..5 {
            let _ = write!(flutes, "M{} 220 V610 ", n(x - 20.0 + k as f32 * 10.0));
        }
        svgr!(<g>
            <rect x={x - 32.0} y="204" width="64" height="412" fill="#e3d3b0" stroke={INK} stroke-width="2" />
            <rect x={x - 32.0} y="204" width="22" height="412" fill="url(#hatch-2)" opacity="0.25" />
            <path d={flutes} stroke="#a8956c" stroke-width="2" />
            <path d={format!("M{} 204 C{} 184 {} 184 {} 196 L{} 196 C{} 184 {} 184 {} 204 Z", n(x - 46.0), n(x - 50.0), n(x - 26.0), n(x - 20.0), n(x + 20.0), n(x + 26.0), n(x + 50.0), n(x + 46.0))} fill="#e3d3b0" stroke={INK} stroke-width="2" />
            <circle cx={x - 38.0} cy="194" r="6" fill="none" stroke={INK} stroke-width="1.5" />
            <circle cx={x + 38.0} cy="194" r="6" fill="none" stroke={INK} stroke-width="1.5" />
            <rect x={x - 42.0} y="612" width="84" height="20" fill="#d6c49e" stroke={INK} stroke-width="2" />
        </g>)
    };
    let bill = |x: f32, y: f32, w: f32, h: f32, title: &'static str, line: &'static str, paper: &'static str| {
        svgr!(<g>
            <rect x={x} y={y} width={w} height={h} fill={paper} stroke={INK} stroke-width="2" />
            <rect x={x + 6.0} y={y + 6.0} width={w - 12.0} height={h - 12.0} fill="none" stroke={CRIMSON} stroke-width="1.5" />
            <text x={x + w / 2.0} y={y + 38.0} text-anchor="middle" font-family={DISPLAY_SC} font-size="26" fill={CRIMSON}>{title}</text>
            <text x={x + w / 2.0} y={y + 62.0} text-anchor="middle" font-family={SERIF} font-style="italic" font-size="15" fill={INK}>{line}</text>
            <circle cx={x + w / 2.0} cy={y + h - 52.0} r="30" fill="url(#glow-gold)" />
            <ellipse cx={x + w / 2.0} cy={y + h - 52.0} rx="16" ry="6" fill="#8f908c" stroke={INK} stroke-width="1.2" />
            <path d={format!("M{} {} h-40 M{} {} h40", n(x + w / 2.0 - 22.0), n(y + h - 52.0), n(x + w / 2.0 + 22.0), n(y + h - 52.0))} stroke={GOLD_DEEP} stroke-width="1.5" />
            <text x={x + w / 2.0} y={y + h - 14.0} text-anchor="middle" font-family={SERIF_SC} font-size="12" fill={INK_SOFT}>"Nightly at Eight"</text>
        </g>)
    };
    let mut bunting = String::new();
    let mut bunting2 = String::new();
    for k in 0..26 {
        let x = -10.0 + k as f32 * 46.0;
        let y = 214.0 + 18.0 * ((x / 1150.0 * PI).sin());
        let flutter = (t * 3.0 + k as f32).sin() * 3.0;
        let d = format!("M{} {} L{} {} L{} {} Z ", n(x), n(y), n(x + 40.0), n(y + 1.5), n(x + 20.0 + flutter), n(y + 30.0));
        if k % 2 == 0 {
            bunting.push_str(&d);
        } else {
            bunting2.push_str(&d);
        }
    }
    let gas = |x: f32| {
        let f = 0.85 + 0.15 * noise(t * 7.0 + x, 9);
        svgr!(<g>
            <circle cx={x + 30.0} cy="318" r={80.0 * f} fill="url(#glow-lamp)" opacity="0.8" />
            <path d={format!("M{} 336 h26 v-14", n(x + 30.0 - 30.0))} stroke={INK} stroke-width="3" fill="none" />
            <path d={format!("M{} 306 C{} 288 {} 288 {} 306 L{} 334 L{} 334 Z", n(x + 18.0), n(x + 16.0), n(x + 44.0), n(x + 42.0), n(x + 36.0), n(x + 24.0))} fill="#fff1c4" stroke={INK} stroke-width="1.5" />
            <path d={format!("M{} 306 h28 M{} 288 l4 -8 l4 8", n(x + 16.0), n(x + 26.0))} stroke={INK} stroke-width="1.5" fill="none" />
        </g>)
    };
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="140" fill="url(#sky-dusk)" />
        <path d="M-10 70 L60 70 L60 54 L74 54 L74 70 L420 70 L420 30 L470 30 L470 70 L1300 70 L1300 40 L1340 40 L1340 70 L1630 70 L1630 110 L-10 110 Z" fill="#2c2026" opacity="0.6" />
        <rect x="-10" y="68" width="1640" height="8" fill="#cbb78c" stroke={INK} stroke-width="1.5" />
        <path d={balusters} fill="#d9c79f" stroke={INK} stroke-width="1.2" />
        <rect x="-10" y="98" width="1640" height="14" fill="#cbb78c" stroke={INK} stroke-width="1.5" />
        <rect x="-10" y="112" width="1640" height="540" fill="#cdb98f" />
        <path d={rustic} stroke="#a8956c" stroke-width="2" />
        <rect x="-10" y="112" width="1640" height="74" fill="#d9c79f" stroke={INK} stroke-width="2" />
        <path d={dentils} fill="#bfa877" stroke={INK} stroke-width="1" />
        <text x="580" y="162" text-anchor="middle" font-family={SERIF_SC} font-size="34" letter-spacing="4" fill={INK}>"The Alhambra · Q. Glister presents The Oracle"</text>
        // a lit doorway and the playbills between the columns
        <rect x="150" y="330" width="180" height="290" fill="#e9b85c" stroke={INK} stroke-width="2.5" />
        <path d="M240 330 V620 M150 420 H330" stroke={INK} stroke-width="3" />
        <rect x="150" y="330" width="180" height="290" fill="url(#glow-lamp)" opacity="0.6" />
        {bill(436.0, 262.0, 190.0, 250.0, "Glisterium!", "The Wonder of the Age", "#f0dc8c")}
        {bill(756.0, 270.0, 180.0, 240.0, "The Oracle", "sees what the eye cannot", "#e9d3b9")}
        {column(70.0)}
        {column(380.0)}
        {column(690.0)}
        {column(1000.0)}
        {gas(380.0)}
        {gas(690.0)}
        <path d="M-10 214 Q575 250 1160 214" stroke={INK} stroke-width="1.5" fill="none" />
        <path d={bunting} fill={GOLD} stroke={INK} stroke-width="1.2" />
        <path d={bunting2} fill={CRIMSON} stroke={INK} stroke-width="1.2" />
    </g>)
}

/// The pavement in front of the theatre: flagstones.
fn flagstones(y0: f32) -> Svgr<'static> {
    let mut joints = String::new();
    let mut rng = Rng::new(650);
    for r in 0..4 {
        let y = y0 + r as f32 * 42.0;
        let _ = write!(joints, "M-10 {} H1630 ", n(y));
        let mut x = rng.range(-60.0, 0.0);
        while x < 1630.0 {
            let _ = write!(joints, "M{} {} v42 ", n(x), n(y));
            x += rng.range(120.0, 200.0);
        }
    }
    svgr!(<g>
        <rect x="-10" y={y0} width="1640" height={812.0 - y0} fill="#9d927e" />
        <path d={joints} stroke="#5e5547" stroke-width="2" />
        <rect x="-10" y={y0} width="1640" height={812.0 - y0} fill="url(#stipple)" opacity="0.15" />
    </g>)
}

/// The counter top of the share booth.
const COUNTER: f32 = 596.0;

/// The share booth: a kiosk under a striped awning, the clerk's pigeon-holes behind.
fn booth_back(t: f32) -> Svgr<'static> {
    let mut stripes = String::new();
    for k in 0..10 {
        let x = 1120.0 + k as f32 * 52.0;
        let _ = write!(stripes, "M{} 236 L{} 236 L{} 300 L{} 300 Z ", n(x), n(x + 26.0), n(x + 30.0), n(x + 4.0));
    }
    let mut scallops = String::new();
    for k in 0..10 {
        let x = 1120.0 + k as f32 * 52.0;
        let _ = write!(scallops, "M{} 300 q26 24 52 0 ", n(x));
    }
    let sway = (t * 1.2).sin() * 2.0;
    svgr!(<g>
        <rect x="1130" y="236" width="490" height="420" fill="#3a1d22" stroke={INK} stroke-width="2.5" />
        <rect x="1150" y="320" width="450" height="280" fill="#2a1418" />
        <rect x="1150" y="320" width="450" height="280" fill="url(#hatch-2)" opacity="0.3" />
        <circle cx="1300" cy="360" r="120" fill="url(#glow-lamp)" opacity="0.35" />
        <path d="M1470 340 V560 M1530 340 V560 M1470 384 H1600 M1470 428 H1600 M1470 472 H1600 M1470 516 H1600" stroke="#6b4a2a" stroke-width="4" />
        <path d="M1480 372 h40 v-14 h-40 Z M1540 416 h40 v-14 h-40 Z M1480 460 h40 v-14 h-40 Z M1540 504 h40 v-14 h-40 Z M1540 372 h40 v-12 h-40 Z M1480 548 h40 v-14 h-40 Z" fill="#f1e8d0" stroke={INK} stroke-width="1" />
        <rect x="1100" y="200" width="540" height="40" fill="#1d0f14" stroke={INK} stroke-width="2" />
        <text x="1370" y="230" text-anchor="middle" font-family={SERIF_SC} font-size="24" letter-spacing="3" fill={GOLD}>"Glisterium Shares"</text>
        <g transform={format!("translate(0 {})", n(sway * 0.2))}>
            <path d={stripes} fill={CRIMSON} />
            <path d="M1110 236 H1640 V300 H1110 Z" fill="none" stroke={INK} stroke-width="2" />
            <path d={scallops} fill="#e9dcc0" stroke={INK} stroke-width="2" />
        </g>
    </g>)
}

/// The counter in front of the clerk: the brass tray the coins fall into, his ledger.
fn booth_front(coins: usize) -> Svgr<'static> {
    let c = COUNTER;
    let mut pile = String::new();
    for k in 0..coins {
        let (x, y) = (1214.0 + (k % 3) as f32 * 10.0, c - 8.0 - (k / 3) as f32 * 4.0);
        let _ = write!(pile, "M{} {} a9 4 0 1 0 18 0 a9 4 0 1 0 -18 0 ", n(x - 9.0), n(y));
    }
    svgr!(<g>
        <rect x="1110" y={c} width="520" height="22" fill="#6b3a22" stroke={INK} stroke-width="2.5" />
        <rect x="1124" y={c + 22.0} width="500" height="200" fill="#5e1220" stroke={INK} stroke-width="2.5" />
        <rect x="1144" y={c + 38.0} width="460" height="160" fill="none" stroke={GOLD} stroke-width="3" />
        <text x="1374" y={c + 104.0} text-anchor="middle" font-family={DISPLAY_SC} font-size="44" fill={GOLD}>"One Guinea"</text>
        <text x="1374" y={c + 142.0} text-anchor="middle" font-family={SERIF} font-style="italic" font-size="21" fill="#e9dcc0">"the Share · payable in coin of the realm"</text>
        <rect x="1124" y={c + 22.0} width="500" height="200" fill="url(#hatch-1)" opacity="0.15" />
        <path d={format!("M1186 {} L1194 {} L1262 {} L1270 {} Z", n(c), n(c - 12.0), n(c - 12.0), n(c))} fill="#b08d57" stroke={INK} stroke-width="2" />
        <path d={pile} fill={GOLD} stroke={INK} stroke-width="1.2" />
        // the clerk's ledger, open in front of him
        <path d={format!("M1292 {} L1304 {} L1404 {} L1416 {} Z", n(c), n(c - 14.0), n(c - 14.0), n(c))} fill="#efe6cf" stroke={INK} stroke-width="1.5" />
        <path d={format!("M1354 {} V{} M1312 {} h34 M1312 {} h30 M1362 {} h34", n(c - 14.0), n(c), n(c - 9.0), n(c - 5.0), n(c - 9.0))} stroke={INK} stroke-width="1.1" />
        <path d={format!("M1440 {} h26 v-12 h-26 Z", n(c))} fill="#3a2418" stroke={INK} stroke-width="1.5" />
    </g>)
}

/// Shot C: half the city queueing for shares under the theatre's portico; Selenium at the
/// counter, emptying her savings into the clerk's tray.
fn shares(t: f32, a: &Art) -> Svgr<'static> {
    let b3 = a.beat(3);
    let b4 = a.beat(4);
    let cue2 = CH06.lines[3].cues.get(1).map_or(b3 + 5.2, |c| c.start);
    let focus = ramp(t, b3 + 3.6, 1.2);
    let pour_from = cue2 + 0.15;
    // Selenium: the purse held to her breast, then held out over the tray and emptied
    let sel_place = Place::new(1040.0, 786.0, 2.02);
    let mut sel = rig::stand();
    sel.head = 4.0;
    sel.look = -0.1;
    sel.smile = 0.15 + 0.25 * focus;
    sel.brow = 0.25;
    sel.near_arm = SELENIUM_YOUNG.reach(sel_place, &sel, true, sel_place.to_plate((13.0, -112.0)));
    sel.near_arm.hand = Hand::Grip;
    sel.far_arm = SELENIUM_YOUNG.reach(sel_place, &sel, false, sel_place.to_plate((11.0, -104.0)));
    sel.far_arm.hand = Hand::Relaxed;
    let mut give = sel;
    give.lean = 9.0;
    give.head = 14.0;
    give.look = -0.6;
    give.smile = 0.3;
    give.near_arm = SELENIUM_YOUNG.reach(sel_place, &give, true, (1208.0, COUNTER - 58.0));
    give.near_arm.hand = Hand::Grip;
    give.near_arm.wrist = -20.0;
    give.far_arm = Arm { shoulder: 6.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    let reach_u = ramp(t, cue2 - 0.75, 0.7);
    let sel_pose = rig::alive(blend(&sel, &give, reach_u), t, 31);
    let hand = SELENIUM_YOUNG.hand_at(sel_place, &sel_pose, true);
    let tip = ramp(t, pour_from - 0.3, 0.3) * (1.0 - 0.5 * ramp(t, pour_from + 1.9, 0.5));
    let mut falling = String::new();
    let mut landed = 0;
    for i in 0..7 {
        let t0 = pour_from + i as f32 * 0.24;
        let u = (t - t0) / 0.45;
        if u >= 1.0 {
            landed += 1;
        } else if u > 0.0 {
            let target = (1223.0 + (i % 3) as f32 * 10.0, COUNTER - 8.0 - (i / 3) as f32 * 4.0);
            let start = (hand.0 - 2.0, hand.1 + 16.0);
            let (x, y) = (lerp(start.0, target.0, u), lerp(start.1, target.1, u * u));
            let rx = 8.0 * ((t * 14.0 + i as f32).cos()).abs().max(0.2);
            let _ = write!(falling, "M{} {} a{} 8 0 1 0 {} 0 a{} 8 0 1 0 {} 0 ", n(x - rx), n(y), n(rx), n(2.0 * rx), n(rx), n(-2.0 * rx));
        }
    }
    // the clerk behind his counter, pen in hand, a certificate ready for her
    let clerk_place = Place::new(1430.0, 800.0, 2.0).flip(true);
    let mut clerk = rig::stand();
    clerk.lean = 8.0;
    clerk.head = 8.0 + 10.0 * ramp(t, pour_from, 0.4);
    clerk.look = -0.4;
    clerk.smile = 0.35;
    clerk.mouth = talk(t, b3 + 4.0, b3 + 5.0, 9) * 0.5;
    clerk.near_arm = CLERK.reach(clerk_place, &clerk, true, (1338.0, COUNTER - 18.0));
    clerk.near_arm.hand = Hand::Grip;
    clerk.far_arm = CLERK.reach(clerk_place, &clerk, false, (1300.0, COUNTER - 70.0));
    clerk.far_arm.hand = Hand::Grip;
    let clerk_pose = rig::alive(clerk, t, 33);
    let pen_at = CLERK.hand_at(clerk_place, &clerk_pose, true);
    let cert_at = CLERK.hand_at(clerk_place, &clerk_pose, false);

    // the queue behind her, and those going home with their paper
    let mut people_svg = Vec::new();
    let queue: [(u64, bool, Hat, f32, bool); 5] = [
        (25, true, Hat::Bonnet, 878.0, false),
        (41, false, Hat::Top, 730.0, true),
        (69, true, Hat::None, 590.0, false),
        (20, false, Hat::Bowler, 446.0, true),
        (32, false, Hat::Cap, 300.0, false),
    ];
    for (k, (seed, woman, hat, x, coin)) in queue.into_iter().enumerate() {
        let c = londoner(seed, woman, hat);
        let p = Place::new(x, 790.0 - (k % 2) as f32 * 6.0, 1.98);
        let mut pose = rig::stand();
        pose.head = -2.0 + 6.0 * noise(t * 0.4, seed as u32);
        pose.smile = 0.4;
        pose.look = 0.1;
        pose.mouth = talk(t, b3 + k as f32 * 0.7, b3 + 2.5 + k as f32 * 0.8, seed as u32) * 0.6;
        if coin {
            pose.near_arm = c.reach(p, &pose, true, p.to_plate((24.0, -118.0)));
            pose.near_arm.hand = Hand::Grip;
        }
        let pose = rig::alive(pose, t, seed as u32);
        let extra = if coin {
            let h = c.hand_at(p, &pose, true);
            svgr!(<g><circle cx={h.0} cy={h.1 - 4.0} r="7" fill={GOLD} stroke={INK} stroke-width="1.2" /><circle cx={h.0 + 3.0} cy={h.1 - 8.0} r="7" fill={GOLD} stroke={INK} stroke-width="1.2" /></g>)
        } else {
            Svgr::default()
        };
        people_svg.push(svgr!(<g>{c.draw(p, &pose, t)}{extra}</g>));
    }
    let leavers: [(u64, bool, Hat, f32, f32); 2] = [(9, false, Hat::Bowler, 160.0, 0.0), (67, true, Hat::Bonnet, 40.0, 1.6)];
    for (seed, woman, hat, x0, phase0) in leavers {
        let c = londoner(seed, woman, hat);
        let x = x0 - (t - b3) * 22.0;
        let p = Place::new(x, 796.0, 1.98).flip(true);
        let mut pose = rig::walk(phase0 + (t - b3) * 3.2, 0.55);
        pose.head = -12.0;
        pose.look = 0.6;
        pose.smile = 0.8;
        pose.near_arm = Arm { shoulder: 120.0, elbow: 20.0, wrist: -10.0, hand: Hand::Grip };
        let pose = rig::alive(pose, t, seed as u32);
        let h = c.hand_at(p, &pose, true);
        people_svg.push(svgr!(<g>{c.draw(p, &pose, t)}{certificate(h.0, h.1 + 6.0, 10.0, 1.1)}</g>));
    }
    // a boy waving a certificate above the crowd
    let boy = people::child(21);
    let bp = Place::new(214.0, 800.0, 1.95).flip(true);
    let mut bpose = rig::stand();
    bpose.head = -10.0;
    bpose.smile = 0.9;
    bpose.mouth = 0.4;
    bpose.near_arm = Arm { shoulder: 150.0 + 14.0 * (t * 6.0).sin(), elbow: 10.0, wrist: 0.0, hand: Hand::Grip };
    let bpose = rig::alive(bpose, t, 41);
    let bh = boy.hand_at(bp, &bpose, true);

    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.0, 810.0, 396.0), (b3 + 3.4, 1.9, 1.6, 1160.0, 500.0), (b4 - 1.4, 1.4, 1.72, 1170.0, 512.0)]);
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2a1d1a" />
        <g transform={view(z, cx, cy)}>
            {portico(t)}
            {flagstones(640.0)}
            {booth_back(t)}
            {CLERK.draw(clerk_place, &clerk_pose, t)}
            <path d={format!("M{} {} l-16 22", n(pen_at.0), n(pen_at.1 - 6.0))} stroke={INK} stroke-width="3" stroke-linecap="round" />
            {certificate(cert_at.0, cert_at.1 + 8.0, -8.0, 1.2)}
            {booth_front(landed)}
            <ellipse cx="1040" cy="560" rx={160.0 + 40.0 * focus} ry="300" fill="url(#glow-gold)" opacity={0.35 * focus} />
            {people_svg}
            {boy.draw(bp, &bpose, t)}
            {certificate(bh.0, bh.1 + 4.0, -14.0 + 10.0 * (t * 6.0).sin(), 1.0)}
            {SELENIUM_YOUNG.draw(sel_place, &sel_pose, t)}
            {purse(hand.0, hand.1, tip)}
            <path d={falling} fill={GOLD} stroke={INK} stroke-width="1.2" />
        </g>
    </g>)
}

// ------------------------------------------------------------------- shot D: the shadow

/// The Assayer's seal: red wax on a ribbon, hung below the shop's hanging sign.
fn assayers_seal(x: f32, y: f32, glow: f32, t: f32) -> Svgr<'static> {
    let sway = (t * 1.3).sin() * 2.0;
    let mut rim = String::new();
    for k in 0..14 {
        let a = (k as f32 * 360.0 / 14.0).to_radians();
        let r = if k % 2 == 0 { 21.0 } else { 18.5 };
        let _ = write!(rim, "{}{} {} ", if k == 0 { "M" } else { "L" }, n(x + sway + r * a.cos()), n(y + r * a.sin()));
    }
    rim.push('Z');
    svgr!(<g>
        <circle cx={x + sway} cy={y} r={30.0 + 50.0 * glow} fill="url(#glow-red)" opacity={0.9 * glow} />
        <path d={format!("M{} {} L{} {} M{} {} l-8 34 l7 -5 l4 8 Z M{} {} l8 34 l-7 -5 l-4 8 Z", n(x), n(y - 46.0), n(x + sway), n(y - 18.0), n(x + sway - 4.0), n(y + 6.0), n(x + sway + 4.0), n(y + 6.0))} stroke={INK} stroke-width="1.4" fill="#2f4a6a" />
        <path d={rim} fill={mix("#8e1a14", "#ff5a3a", glow * 0.6)} stroke={INK} stroke-width="1.6" />
        <circle cx={x + sway} cy={y} r="13" fill="none" stroke="#5a0e0a" stroke-width="1.5" />
        <text x={x + sway} y={y + 4.5} text-anchor="middle" font-family={SERIF_SC} font-size="11" fill="#f2c2a8">"A.T."</text>
    </g>)
}

/// Shot D: at sunset Mr. Glister stands before Mr. Thrum's shop in Lime Street, quite
/// still, while his long shadow reaches across its front for the Assayer's seal.
fn shadow(t: f32, a: &Art) -> Svgr<'static> {
    use crate::sets::shop::{self, Exterior, FRONT};
    let b4 = a.beat(4);
    let m = Exterior::Glister2048;
    let reach = ease_in_out(progress(t, b4 - 0.6, 3.4));
    let seal = ramp(t, b4 + 2.2, 0.6);
    // he stands in the road, nearer than the shop, and his shadow falls toward it
    let scale = 1.4;
    let feet = (600.0, 782.0);
    let place = Place::new(feet.0, feet.1, scale);
    // he stands still, his cane planted, and looks up at the shop
    let mut pose = rig::stand();
    pose.near_arm = Arm { shoulder: -20.0, elbow: 80.0, wrist: 10.0, hand: Hand::Fist };
    pose.far_arm = Arm { shoulder: 24.0, elbow: 14.0, wrist: 0.0, hand: Hand::Grip };
    pose.head = -4.0 - 6.0 * reach;
    pose.look = 0.3 + 0.4 * reach;
    pose.smile = 0.3 + 0.4 * seal;
    let pose = rig::alive(pose, t, 7);
    let cane_hand = GLISTER.hand_at(place, &pose, false);
    // his shadow is the same man, but its arm rises and reaches for the seal on the door
    let mut shade = pose;
    shade.near_arm = Arm {
        shoulder: lerp(-20.0, 76.0, reach),
        elbow: lerp(80.0, 4.0, reach),
        wrist: lerp(10.0, -16.0, reach),
        hand: if reach > 0.45 { Hand::Open } else { Hand::Fist },
    };
    let origin = Place::new(0.0, 0.0, scale);
    let shade_cane = people::cane(GLISTER.hand_at(origin, &shade, false), 0.0, scale, 0.06);
    let shade_fig = GLISTER.draw(origin, &shade, t);
    let seal_at = (FRONT.door.cx() + 2.0, FRONT.door.y + 24.0);
    let (z, cx, cy) = track(t, &[(0.0, 0.0, 1.2, 860.0, 450.0), (0.0, a.timing.length, 1.36, 880.0, 494.0)]);
    svgr!(<g>
        <defs>
            <filter id="ch06-flat2" x="-30%" y="-30%" width="160%" height="160%">
                <feFlood flood-color="#2a1008" />
                <feComposite in2="SourceGraphic" operator="in" />
            </filter>
        </defs>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3a2418" />
        <g transform={view(z, cx, cy)}>
            {shop::exterior(m, t)}
            <g transform={format!("translate({} {}) matrix(1.6 0 -1.42 1.6 0 0)", n(feet.0), n(feet.1))} filter="url(#ch06-flat2)" opacity="0.62">
                {shade_cane}
                {shade_fig}
            </g>
            {assayers_seal(seal_at.0, seal_at.1, seal, t)}
            <ellipse cx={feet.0 + 6.0} cy={feet.1 + 1.0} rx="50" ry="7" fill="#000000" opacity="0.4" />
            {people::cane(cane_hand, feet.1, scale, 0.06)}
            {GLISTER.draw(place, &pose, t)}
            {shop::exterior_front(m, t)}
        </g>
    </g>)
}
