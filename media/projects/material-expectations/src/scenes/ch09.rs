//! Section nine: Ten Thousand Honest Failures.
//! The Oracle sold for scrap; a terrace of lamplit windows, a patient person writing in
//! each; the tally marks of many hands until a crystal shows through them; a pellet
//! floating in an ordinary room while two assayers watch; wires that sing to a child on a
//! stile; a train above its rails by a clean river, an old man fishing; and children with a
//! kite below the Heap, where a forest grows.
use super::cut;
use crate::cast::face::{Beard, Hair, Hat};
use crate::cast::people::{self, Character, Place, TALLY_MAN};
use crate::cast::rig::{self, Arm, Hand, Leg, Pose};
use crate::cast::wear::{self, Coat};
use crate::sets::land::{self, Sky};
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

pub fn art(a: &Art) -> Svgr<'static> {
    let shots: [(f32, fn(f32, &Art) -> Svgr<'static>); 7] = [
        (0.0, oracle),
        (cue(a, 0, 1) - 0.2, windows),
        (cue(a, 0, 1) + 3.4, tallies),
        (a.beat(1) - 0.3, levitation),
        (cue(a, 1, 1) - 0.2, wires),
        (a.beat(2) - 0.3, river),
        (a.beat(3) - 0.3, forest),
    ];
    cut(a.t, &shots, 1.1, a)
}

/// Start (scene seconds) of caption cue `c` of narration line `line`.
fn cue(a: &Art, line: usize, c: usize) -> f32 {
    a.timing.lines.get(line).and_then(|l| l.cues.get(c)).map_or(a.timing.length, |cue| cue.start)
}

/// A filled circle as a path fragment.
fn dot(d: &mut String, x: f32, y: f32, r: f32) {
    let _ = write!(d, "M{} {} m-{r:.1} 0 a{r:.1} {r:.1} 0 1 0 {:.1} 0 a{r:.1} {r:.1} 0 1 0 -{:.1} 0 ", n(x), n(y), r * 2.0, r * 2.0);
}

/// A plate point near a character's face: (`dx`, `dy`) from the base of the neck, turned
/// with the head (in body units, forward positive, up negative).
fn face_point(c: &Character, at: Place, pose: &Pose, dx: f32, dy: f32) -> (f32, f32) {
    let j = rig::solve(&c.build, pose);
    let (s, co) = (pose.lean * 0.55 + pose.head).to_radians().sin_cos();
    at.to_plate((j.neck.0 + dx * co - dy * s, j.neck.1 + dx * s + dy * co + j.lift))
}

fn blend(a: Arm, b: Arm, k: f32) -> Arm {
    Arm {
        shoulder: lerp(a.shoulder, b.shoulder, k),
        elbow: lerp(a.elbow, b.elbow, k),
        wrist: lerp(a.wrist, b.wrist, k),
        hand: if k < 0.5 { a.hand } else { b.hand },
    }
}

/// Grass blades from `y0` to `y1` across the plate, stirring with `t`.
fn grass(seed: u64, count: usize, y0: f32, y1: f32, h0: f32, h1: f32, t: f32) -> String {
    let mut rng = Rng::new(seed);
    let mut d = String::new();
    for _ in 0..count {
        let x = rng.range(-20.0, 1640.0);
        let y = rng.range(y0, y1);
        let h = rng.range(h0, h1) * (0.6 + 0.6 * (y - y0) / (y1 - y0).max(1.0));
        let lean = (t * 1.1 + x * 0.013).sin() * 3.0 + rng.range(-3.0, 3.0);
        let _ = write!(d, "M{} {} q{} {} {} {} ", n(x), n(y), n(lean * 0.4), n(-h * 0.55), n(lean), n(-h));
    }
    d
}

/// Tally at thirty: the same spectacles, no grey yet, no beard.
fn tally_thirty() -> Character {
    let mut c = TALLY_MAN;
    c.name = "Tally, thirty";
    c.face.age = 0.15;
    c.face.hair_color = "#5d3c22";
    c.face.hair_shade = "#36230f";
    c.face.brow_color = "#4a311c";
    c.face.beard = Beard::None;
    c.outfit.coat = Coat::Waistcoat;
    c.outfit.shirt = "#ece3cf";
    c.outfit.waistcoat = "#5f4731";
    c.outfit.extra = "#8b5b33";
    c
}

/// The assayer of 2061 who measured it first: spectacles, a white coat, her hair up.
fn assayer() -> Character {
    let mut c = people::SELENIUM_GROWN;
    c.name = "the assayer of 2061";
    c.face.skin = "#c99a76";
    c.face.shade = "#a07150";
    c.face.lip = "#9c5a50";
    c.face.iris = "#3a2a1c";
    c.face.hair_color = "#1b1715";
    c.face.hair_shade = "#000000";
    c.face.brow_color = "#1b1715";
    c.face.nose = 0.2;
    c.face.age = 0.3;
    c.face.freckles = 0.0;
    c.face.spectacles = true;
    c.outfit.coat_color = "#e8e3d7";
    c.outfit.skirt = "#4b4f5c";
    c.outfit.neck = "#3e5c7c";
    c.outfit.buttons = "#8a8a8a";
    c
}

// ------------------------------------------------------------------------- the Oracle

/// A rusted gear, centre (x, y), radius r, `teeth` teeth.
fn gear(x: f32, y: f32, r: f32, teeth: usize, angle: f32, fill: &str) -> Svgr<'static> {
    let mut d = String::new();
    for i in 0..teeth * 2 {
        let a0 = angle + i as f32 / (teeth * 2) as f32 * std::f32::consts::TAU;
        let rr = if i % 2 == 0 { r } else { r * 0.84 };
        let a1 = a0 + std::f32::consts::TAU / (teeth * 2) as f32;
        let _ = write!(d, "{}{} {} L{} {} ", if i == 0 { "M" } else { "L" }, n(x + rr * a0.cos()), n(y + rr * a0.sin()), n(x + rr * a1.cos()), n(y + rr * a1.sin()));
    }
    d.push('Z');
    svgr!(<g>
        <path d={d} fill={fill.to_owned()} stroke={INK} stroke-width="2" />
        <circle cx={x} cy={y} r={r * 0.55} fill={wear::dark(fill, 0.25)} stroke={INK} stroke-width="1.5" />
        <circle cx={x} cy={y} r={r * 0.16} fill={INK} />
    </g>)
}

/// The Oracle, out of fashion: brass gone brown, its great glass eye cracked, a dust sheet
/// half pulled off it.
fn oracle_machine(t: f32) -> Svgr<'static> {
    let mut rivets = String::new();
    for i in 0..9 {
        let y = 360.0 + i as f32 * 34.0;
        dot(&mut rivets, 632.0 + (y - 330.0) * -0.1, y, 3.2);
        dot(&mut rivets, 868.0 - (y - 330.0) * -0.1, y, 3.2);
    }
    let webs = "M880 170 Q860 230 820 262 M880 170 Q900 240 900 320 M880 170 Q820 160 780 150 M866 196 Q846 204 830 190 M872 222 Q848 236 824 220";
    let crack = "M750 255 L716 214 L700 206 M750 255 L800 222 L812 190 L826 182 M750 255 L768 312 L760 342 M750 255 L700 280 L676 276 M750 255 L758 200 M716 214 L728 196";
    let drape = "M704 316 C684 312 652 316 632 330 C612 344 600 380 596 430 C590 500 584 580 572 640 C560 680 520 690 486 694 C464 698 458 712 480 716 L642 716 C636 690 630 660 632 620 C636 540 646 460 660 400 C670 360 690 334 704 316 Z";
    let folds = "M612 362 C606 440 600 540 590 640 M640 342 C628 420 618 520 612 646 M500 706 C540 702 580 706 626 710 M652 380 C644 460 638 560 640 690";
    let flicker = 0.15 + 0.1 * noise(t * 3.0, 41).abs();
    svgr!(<g>
        <ellipse cx="750" cy="706" rx="260" ry="22" fill="#000000" opacity="0.35" />
        <path d="M560 700 L560 652 L940 652 L940 700 Z" fill="#4a3a22" stroke={INK} stroke-width="3" />
        <path d="M560 668 H940" stroke="#2e2414" stroke-width="2" />
        <path d="M592 652 L622 330 L878 330 L908 652 Z" fill="#6e5428" stroke={INK} stroke-width="3" />
        <path d="M592 652 L622 330 L878 330 L908 652 Z" fill="url(#hatch-2)" opacity="0.45" />
        <path d="M800 652 L820 330 L878 330 L908 652 Z" fill="#2a1d10" opacity="0.25" />
        <path d="M612 640 L638 350 L862 350 L888 640 Z" fill="none" stroke="#a5843f" stroke-width="2" opacity="0.6" />
        <path d={rivets} fill="#a5843f" stroke={INK} stroke-width="0.8" />
        <rect x="666" y="400" width="168" height="44" fill="#3e2f18" stroke={INK} stroke-width="2" />
        <text x="750" y="429" text-anchor="middle" font-family={SERIF_SC} font-size="21" letter-spacing="3" fill="#a5843f">"The Oracle"</text>
        <circle cx="700" cy="514" r="30" fill="#d8cfb8" stroke={INK} stroke-width="3" />
        <circle cx="800" cy="514" r="30" fill="#d8cfb8" stroke={INK} stroke-width="3" />
        <path d="M700 514 L716 492 M800 514 L788 536 M684 500 L718 530 M790 496 L812 530" stroke={INK} stroke-width="1.6" />
        <circle cx="750" cy="600" r="16" fill="#2e2414" stroke={INK} stroke-width="2" />
        <path d="M650 330 Q750 300 850 330 L850 300 Q750 270 650 300 Z" fill="#5a4420" stroke={INK} stroke-width="2.5" />
        <circle cx="750" cy="250" r="124" fill="#5a4420" stroke={INK} stroke-width="3" />
        <circle cx="750" cy="250" r="112" fill="#8a6a2e" stroke={INK} stroke-width="2" />
        <circle cx="750" cy="250" r="96" fill="#1c2226" stroke={INK} stroke-width="2.5" />
        <circle cx="758" cy="256" r="58" fill="#3a2e44" />
        <circle cx="764" cy="260" r="26" fill="#120f14" />
        <circle cx="750" cy="250" r="96" fill="url(#glow-blue)" opacity={flicker} />
        <path d="M690 200 Q720 176 760 178" stroke="#ffffff" stroke-width="5" fill="none" opacity="0.18" />
        <path d={crack} stroke="#d6dde0" stroke-width="1.8" fill="none" opacity="0.8" />
        <path d="M750 126 L750 94" stroke={INK} stroke-width="5" />
        <circle cx="750" cy="86" r="12" fill="#8a6a2e" stroke={INK} stroke-width="2.5" />
        <path d={webs} stroke="#e6e0d2" stroke-width="1" fill="none" opacity="0.5" />
        <path d={drape} fill="#cfc4ac" stroke={INK} stroke-width="2" />
        <path d={drape} fill="url(#hatch-1)" opacity="0.35" />
        <path d={folds} stroke="#8f8574" stroke-width="1.8" fill="none" />
        <path d="M640 334 L566 384" stroke="#8a7a5a" stroke-width="2" />
        <g transform="translate(470 380) rotate(-9)">
            <rect x="0" y="0" width="124" height="62" fill="#ece3cb" stroke={INK} stroke-width="2" />
            <circle cx="112" cy="12" r="4" fill="none" stroke={INK} stroke-width="1.5" />
            <text x="58" y="26" text-anchor="middle" font-family={SERIF_SC} font-size="17" fill={INK}>"Lot 41"</text>
            <text x="58" y="50" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="16" fill={RED_INK}>"no reserve"</text>
        </g>
    </g>)
}

/// Shelves of other lots against the back wall: a gramophone, a birdcage, glass slates
/// that used to think, jars, a clock and crates.
fn junk_shelves() -> Svgr<'static> {
    let bars: String = (0..6).map(|i| format!("M{} 250 V{} ", 252 + i * 14, 168 + (i as i32 - 2).abs() * 5)).collect();
    let mut tags = String::new();
    for (x, y) in [(156.0, 256.0), (300.0, 256.0), (404.0, 256.0), (92.0, 426.0), (262.0, 426.0), (380.0, 426.0)] {
        let _ = write!(tags, "M{} {} h24 v13 h-24 Z ", n(x), n(y));
    }
    svgr!(<g>
        <path d="M44 110 V700 M452 110 V700" stroke="#3a2a1c" stroke-width="10" />
        <rect x="36" y="250" width="424" height="10" fill="#5a4030" stroke={INK} stroke-width="1.5" />
        <rect x="36" y="420" width="424" height="10" fill="#5a4030" stroke={INK} stroke-width="1.5" />
        <rect x="36" y="250" width="424" height="40" fill="#000000" opacity="0.18" />
        <rect x="70" y="208" width="84" height="42" fill="#5a3a22" stroke={INK} stroke-width="1.8" />
        <path d="M74 222 H150" stroke="#3a2414" stroke-width="1.5" />
        <path d="M112 208 V196 C118 170 150 136 196 112 C214 104 228 116 220 134 C200 168 160 190 120 200 Z" fill="#b08a3e" stroke={INK} stroke-width="1.8" />
        <path d="M130 186 C150 160 180 136 208 122" stroke="#e6c98a" stroke-width="2" fill="none" opacity="0.6" />
        <path d={bars} stroke="#9a8a5a" stroke-width="1.5" />
        <path d="M244 250 H330 M246 176 C246 136 328 136 328 176 Z" fill="none" stroke="#9a8a5a" stroke-width="2.5" />
        <circle cx="287" cy="132" r="5" fill="none" stroke="#9a8a5a" stroke-width="2" />
        <path d="M262 214 h50" stroke="#9a8a5a" stroke-width="1.5" />
        <rect x="350" y="230" width="94" height="20" rx="3" fill="#1c2226" stroke={INK} stroke-width="1.5" />
        <rect x="356" y="212" width="86" height="18" rx="3" fill="#232a30" stroke={INK} stroke-width="1.5" />
        <rect x="346" y="192" width="90" height="20" rx="3" fill="#1a1f24" stroke={INK} stroke-width="1.5" />
        <path d="M352 196 L382 208 M360 216 L384 226" stroke="#c9d3d8" stroke-width="1" opacity="0.5" />
        <path d="M66 420 V372 Q66 364 74 364 H100 Q108 364 108 372 V420 Z M118 420 V384 Q118 378 124 378 H142 Q148 378 148 384 V420 Z M156 420 V390 Q156 386 160 386 H176 Q180 386 180 390 V420 Z" fill="#9fb3a0" fill-opacity="0.55" stroke={INK} stroke-width="1.5" />
        <path d="M66 396 H108 M118 402 H148 M156 404 H180" stroke="#6f8a74" stroke-width="2" />
        <path d="M226 420 V352 C226 326 296 326 296 352 V420 Z" fill="#4a3020" stroke={INK} stroke-width="1.8" />
        <circle cx="261" cy="368" r="22" fill="#efe6cf" stroke={INK} stroke-width="1.6" />
        <path d="M261 368 L261 352 M261 368 L272 374" stroke={INK} stroke-width="1.8" />
        <path d="M316 420 V404 H446 V420 Z M322 404 V392 H436 V404 Z M330 392 V380 H420 V392 Z" fill="#6b3e2a" stroke={INK} stroke-width="1.4" />
        <path d={tags} fill="#ece3cb" stroke={INK} stroke-width="1" />
        <rect x="60" y="560" width="200" height="140" fill="#6b4a2e" stroke={INK} stroke-width="2.5" />
        <rect x="60" y="560" width="200" height="140" fill="url(#hatch-2)" opacity="0.3" />
        <path d="M60 606 H260 M60 652 H260" stroke={INK} stroke-width="1.5" />
        <text x="160" y="640" text-anchor="middle" font-family={MONO} font-size="16" fill="#d8c8a8" opacity="0.7">"SPARES"</text>
        <rect x="110" y="470" width="150" height="90" fill="#5a3f28" stroke={INK} stroke-width="2.5" />
        <path d="M116 470 L124 452 L140 470 M150 470 L160 448 L172 470 M200 470 L214 456 L224 470" stroke="#c9b06a" stroke-width="2" fill="none" />
        <path d="M290 700 L320 590 L400 590 L410 700 M320 590 L312 520 L402 520 L400 590" stroke="#3a2a1c" stroke-width="7" fill="none" />
    </g>)
}

fn oracle(t: f32, a: &Art) -> Svgr<'static> {
    let push = 1.0 + 0.1 * ease_in_out(progress(t, 0.0, cue(a, 0, 1) + 1.0));
    // the dealer chalks the lot number on the cabinet, then steps back to look at it
    let chalk = ease_in_out(progress(t, 1.4, 2.4));
    let done = ramp(t, 4.0, 0.9);
    let (cx0, cy0) = (760.0, 386.0);
    let chalk_x = cx0 + 100.0 * chalk;
    let chalk_y = cy0 - 10.0 + (chalk * 40.0).sin() * 4.0;
    let dealer = {
        let mut c = people::townsperson(4141);
        c.face.hat = Hat::Cap;
        c.face.hat_color = "#5a5448";
        c.face.hair = Hair::Short;
        c.face.beard = Beard::Whiskers;
        c.face.age = 0.6;
        c.build = rig::Build { belly: 6.0, chest: 29.0, ..rig::Build::MAN };
        c.outfit.coat = Coat::Waistcoat;
        c.outfit.shirt = "#d9cdb3";
        c.outfit.waistcoat = "#4a3a2a";
        c.outfit.extra = "#6b5a46";
        c.outfit.neck = "#7c2b25";
        c
    };
    let at = Place::new(906.0, 772.0, 2.25).flip(true);
    let mut pose = rig::stand();
    pose.lean = 12.0 - 8.0 * done;
    pose.head = 8.0 - 22.0 * done;
    pose.look = -0.2 + 0.7 * done;
    pose.brow = 0.3 * done;
    pose.near_arm.hand = Hand::Grip;
    pose.near_arm.wrist = -14.0;
    let writing = dealer.reach(at, &pose, true, (chalk_x + 6.0, chalk_y + 8.0));
    pose.near_arm = blend(writing, Arm { shoulder: 8.0, elbow: 24.0, wrist: 0.0, hand: Hand::Grip }, done);
    pose.far_arm = Arm { shoulder: -6.0, elbow: 26.0, wrist: 4.0, hand: Hand::Relaxed };
    let pose = rig::alive(pose, t, 9);
    let mut motes = String::new();
    let mut rng = Rng::new(909);
    for i in 0..70 {
        let u = rng.f();
        let v = rng.f();
        let x = lerp(1240.0, 560.0, v) + u * lerp(140.0, 420.0, v) + noise(t * 0.3 + i as f32, 3) * 18.0;
        let y = (lerp(60.0, 700.0, v) - t * rng.range(2.0, 7.0)).rem_euclid(660.0) + 50.0;
        dot(&mut motes, x, y, rng.range(0.8, 2.2));
    }
    let mut boards = String::new();
    for i in 0..14 {
        let x = -100.0 + i as f32 * 140.0;
        let _ = write!(boards, "M{} 700 L{} 812 ", n(x), n(810.0 + (x - 810.0) * 1.6));
    }
    let chalk_w = format!("{}", n(4.0 + 108.0 * chalk));
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#2b2119" />
        <rect x="-10" y="-10" width="1640" height="720" fill="url(#bricks)" opacity="0.25" />
        <rect x="-10" y="-10" width="1640" height="720" fill="url(#hatch-3)" opacity="0.45" />
        <g transform={camera(push, 760.0, 420.0)}>
            <path d="M1160 40 h200 v150 h-200 Z" fill="#cfd6d0" stroke={INK} stroke-width="5" />
            <path d="M1260 40 V190 M1160 115 H1360" stroke={INK} stroke-width="4" />
            <path d="M1160 190 L560 700 L1020 700 L1360 190 Z" fill="#f6e5bd" opacity="0.12" />
            <rect x="-10" y="700" width="1640" height="112" fill="#3b2d20" />
            <path d={boards} stroke={INK} stroke-width="1.5" opacity="0.6" />
            <path d="M-10 700 H1640" stroke={INK} stroke-width="2" />
            <rect x="1440" y="300" width="180" height="400" fill="#3a2a1c" stroke={INK} stroke-width="2" />
            <path d="M1440 420 H1620 M1440 540 H1620" stroke={INK} stroke-width="2" />
            <circle cx="1530" cy="380" r="26" fill="#6b5a3a" stroke={INK} stroke-width="1.5" />
            <rect x="1468" y="470" width="120" height="66" fill="#4a5a5a" stroke={INK} stroke-width="1.5" />
            {junk_shelves()}
            {gear(384.0, 680.0, 26.0, 9, 1.2, "#6e5128")}
            {gear(434.0, 690.0, 18.0, 8, 0.4, "#5a4420")}
            {oracle_machine(t)}
            <clipPath id="ch09-chalk"><rect x={cx0 - 4.0} y="356" width={chalk_w} height="40" /></clipPath>
            <text x={cx0} y={cy0} font-family={SERIF_SC} font-size="25" letter-spacing="2" fill="#efeae0" opacity="0.85" clip-path="url(#ch09-chalk)">"Lot 41"</text>
            {dealer.draw(at, &pose, t)}
        </g>
        <path d={motes} fill="#f6ecd0" opacity="0.55" />
    </g>)
}

// ---------------------------------------------------------------------- the windows

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sitter {
    Writing,
    Asleep,
    Standing,
}

const WIN_W: f32 = 300.0;
const WIN_H: f32 = 176.0;

/// One lit window with somebody at work inside; the window's top-left at (x, y).
fn window_scene(k: usize, x: f32, y: f32, who: &Character, kind: Sitter, t: f32) -> Svgr<'static> {
    let (w, h) = (WIN_W, WIN_H);
    let mut rng = Rng::new(k as u64 * 31 + 7);
    let flip = k % 2 == 0;
    let toward = if flip { -1.0 } else { 1.0 };
    let desk_y = y + h * 0.70;
    let fx = if flip { x + w * 0.66 } else { x + w * 0.34 };
    let scale = 0.95;
    let seed = k as u32 + 1;
    let (at, pose) = match kind {
        Sitter::Standing => {
            let at = Place::new(fx, desk_y + 92.0 * scale, scale).flip(flip);
            let mut p = rig::write(t + k as f32);
            p.near_arm = who.reach(at, &p, true, (fx + toward * (40.0 + (t * 5.0).sin() * 3.0), desk_y - 2.0));
            p.near_arm.hand = Hand::Grip;
            p.far_arm = who.reach(at, &p, false, (fx + toward * 30.0, desk_y - 1.0));
            p.far_arm.hand = Hand::Open;
            (at, rig::alive(p, t, seed))
        }
        Sitter::Asleep => {
            let at = Place::new(fx, desk_y + 14.0, scale).flip(flip);
            let mut p = rig::sit();
            p.lean = 52.0;
            p.head = 30.0;
            p.blink = 1.0;
            p.near_arm = who.reach(at, &p, true, (fx + toward * 54.0, desk_y - 3.0));
            p.far_arm = who.reach(at, &p, false, (fx + toward * 46.0, desk_y - 2.0));
            p.breath = (t * 0.9).sin();
            (at, p)
        }
        Sitter::Writing => {
            let at = Place::new(fx, desk_y + 14.0, scale).flip(flip);
            let mut p = rig::sit();
            p.lean = 16.0 + 3.0 * (t * 0.5 + k as f32).sin();
            p.head = 18.0;
            p.look = -0.8;
            let stroke = (t * 4.0 + k as f32).sin() * 4.0;
            p.near_arm = who.reach(at, &p, true, (fx + toward * (36.0 + stroke), desk_y - 3.0));
            p.near_arm.hand = Hand::Grip;
            p.far_arm = who.reach(at, &p, false, (fx + toward * 28.0, desk_y - 2.0));
            p.far_arm.hand = Hand::Open;
            (at, rig::alive(p, t, seed))
        }
    };
    let pen = if kind == Sitter::Asleep {
        Svgr::default()
    } else {
        let p = who.hand_at(at, &pose, true);
        svgr!(<path d={format!("M{} {} l{} -15", n(p.0 + toward * 2.0), n(p.1 + 3.0), n(-toward * 7.0))} stroke="#efe6d0" stroke-width="1.6" />)
    };
    let lamp_x = if flip { x + w * 0.16 } else { x + w * 0.84 };
    let flick = 0.92 + 0.08 * noise(t * 5.0 + k as f32, seed);
    let mut books = String::new();
    let mut bx = x + 6.0;
    while bx < x + w - 8.0 {
        let bw = rng.range(5.0, 10.0);
        let bh = rng.range(14.0, 22.0);
        let _ = write!(books, "M{} {} h{} v{} h{} Z ", n(bx), n(y + 36.0), n(bw), n(-bh), n(-bw));
        bx += bw + rng.range(0.4, 2.0);
    }
    let stripes: String = (0..26).map(|i| format!("M{} {} V{} ", n(x + 6.0 + i as f32 * 12.0), n(y + 40.0), n(desk_y))).collect();
    let curtain = *rng.pick(&["#8a3a2a", "#3e5c4a", "#6b4a6a", "#8f6d2e"]);
    let wall = *rng.pick(&["#d9a65a", "#cf9e5e", "#d2a868", "#c99a58"]);
    let curtain_l = format!("M{} {} C{} {} {} {} {} {} L{} {} Z", n(x), n(y), n(x + 34.0), n(y + h * 0.4), n(x + 12.0), n(y + h * 0.7), n(x + 28.0), n(y + h), n(x), n(y + h));
    let curtain_r = format!("M{} {} C{} {} {} {} {} {} L{} {} Z", n(x + w), n(y), n(x + w - 34.0), n(y + h * 0.4), n(x + w - 12.0), n(y + h * 0.7), n(x + w - 28.0), n(y + h), n(x + w), n(y + h));
    let ledger = format!("M{} {} l{} 0 l{} -5 l{} 0 Z", n(fx + toward * 18.0), n(desk_y), n(toward * 62.0), n(toward * 4.0), n(-toward * 60.0));
    let stack_x = if flip { x + w * 0.30 } else { x + w * 0.70 };
    let stack = format!("M{0} {1} h34 v-7 h-34 Z M{2} {3} h30 v-6 h-30 Z M{4} {5} h32 v-7 h-32 Z", n(stack_x - 17.0), n(desk_y), n(stack_x - 15.0), n(desk_y - 7.0), n(stack_x - 16.0), n(desk_y - 13.0));
    let lamp = format!(
        "M{0} {1} m-10 0 h20 l-3 -4 h-14 Z M{0} {2} m-7 0 a7 7 0 1 0 14 0 a7 7 0 1 0 -14 0 Z",
        n(lamp_x), n(desk_y), n(desk_y - 11.0)
    );
    let chimney = format!("M{0} {1} m-4 0 c-2 -6 -1 -10 1 -14 h6 c2 4 3 8 1 14 Z", n(lamp_x), n(desk_y - 17.0));
    let id = format!("ch09-win-{k}");
    svgr!(<g>
        <clipPath id={id.clone()}><rect x={x} y={y} width={w} height={h} /></clipPath>
        <g clip-path={format!("url(#{id})")}>
            <rect x={x} y={y} width={w} height={h} fill={wall.to_owned()} />
            <path d={stripes} stroke="#9a6a32" stroke-width="2" opacity="0.25" />
            <rect x={x} y={y} width={w} height="40" fill="#5a3a22" />
            <path d={books} fill={rng.pick(&["#5a3a2a", "#3e4a5a", "#6b5a3a", "#5a2a2a"]).to_string()} stroke={INK} stroke-width="0.6" />
            <rect x={x} y={y + 36.0} width={w} height="5" fill="#3a2414" />
            <circle cx={lamp_x} cy={desk_y - 26.0} r={150.0 * flick} fill="url(#glow-lamp)" opacity="0.85" />
            {who.draw(at, &pose, t)}
            {pen}
            <rect x={x} y={desk_y} width={w} height={y + h - desk_y} fill="#5a3a22" stroke={INK} stroke-width="1.5" />
            <rect x={x} y={desk_y} width={w} height="5" fill="#7a5232" />
            <path d={format!("M{} {} H{}", n(x), n(desk_y + 22.0), n(x + w))} stroke="#3a2414" stroke-width="1.2" />
            <path d={ledger} fill="#f3e9d2" stroke={INK} stroke-width="1" />
            <path d={stack} fill="#7a3a2a" stroke={INK} stroke-width="0.9" />
            <path d={lamp} fill="#b08a3e" stroke={INK} stroke-width="1" />
            <path d={chimney} fill="#fff4d6" opacity="0.85" stroke={INK} stroke-width="0.8" />
            <ellipse cx={lamp_x} cy={desk_y - 24.0} rx="2.4" ry={4.0 * flick} fill="#ffd27a" />
            <path d={curtain_l} fill={curtain.to_owned()} stroke={INK} stroke-width="1.2" />
            <path d={curtain_r} fill={curtain.to_owned()} stroke={INK} stroke-width="1.2" />
            <path d={format!("M{} {} V{} M{} {} H{}", n(x + w * 0.5), n(y), n(y + h * 0.2), n(x), n(y + h * 0.2), n(x + w))} stroke="#3a2a1c" stroke-width="5" />
            <path d={format!("M{} {} L{} {}", n(x + w * 0.08), n(y + h * 0.3), n(x + w * 0.2), n(y + h * 0.6))} stroke="#ffffff" stroke-width="4" opacity="0.12" />
        </g>
        <rect x={x - 6.0} y={y - 6.0} width={w + 12.0} height={h + 12.0} fill="none" stroke="#c9b48a" stroke-width="10" />
        <rect x={x - 14.0} y={y + h + 4.0} width={w + 28.0} height="14" fill="#cfc0a0" stroke={INK} stroke-width="1.5" />
        <rect x={x - 14.0} y={y - 28.0} width={w + 28.0} height="18" fill="#cfc0a0" stroke={INK} stroke-width="1.5" />
        <path d={format!("M{} {} h{}", n(x - 14.0), n(y + h + 18.0), n(w + 28.0))} stroke="#000000" stroke-width="6" opacity="0.2" />
    </g>)
}

fn windows(t: f32, a: &Art) -> Svgr<'static> {
    let start = cue(a, 0, 1) - 1.3;
    // close on Tally's window, then pull back to the whole terrace
    let back = ease_in_out(progress(t, start + 0.6, 3.4));
    let zoom = lerp(2.05, 1.0, back);
    let cam = camera(zoom, 810.0, 392.0);
    let cols = [250.0, 660.0, 1070.0];
    let rows = [60.0, 300.0, 540.0];
    let mut panes = Vec::new();
    for (ri, ry) in rows.iter().enumerate() {
        for (ci, cx) in cols.iter().enumerate() {
            let k = ri * 3 + ci;
            let mut who = people::townsperson(900 + k as u64 * 17);
            who.face.hat = Hat::None;
            if matches!(who.outfit.coat, Coat::Great | Coat::Frock) {
                who.outfit.coat = Coat::Jacket;
            }
            let kind = match k {
                2 => Sitter::Standing,
                6 => Sitter::Asleep,
                _ => Sitter::Writing,
            };
            // the middle window is Tally himself, writing up the day's failures
            let who = if k == 4 { tally_thirty() } else { who };
            panes.push(window_scene(k, *cx, *ry, &who, kind, t));
        }
    }
    // the next houses along, their windows lighting one by one
    let mut lit = String::new();
    let mut dark_w = String::new();
    let mut rng = Rng::new(61);
    let on = progress(t, start + 1.0, 4.0);
    for x in [18.0_f32, 84.0, 1488.0, 1554.0] {
        for row in 0..7 {
            let y = 40.0 + row as f32 * 108.0;
            let target = if rng.f() < 0.25 + 0.65 * on { &mut lit } else { &mut dark_w };
            let _ = write!(target, "M{} {} h44 v66 h-44 Z ", n(x), n(y));
        }
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#121821" />
        <g transform={cam}>
            <rect x="-400" y="-60" width="560" height="900" fill="#2a2620" stroke={INK} stroke-width="2" />
            <rect x="1460" y="-60" width="560" height="900" fill="#2e2822" stroke={INK} stroke-width="2" />
            <rect x="-400" y="-60" width="560" height="900" fill="url(#bricks)" opacity="0.2" />
            <rect x="1460" y="-60" width="560" height="900" fill="url(#bricks)" opacity="0.2" />
            <path d={dark_w} fill="#273244" stroke="#4a4038" stroke-width="4" />
            <path d={lit} fill={LAMP} stroke="#4a4038" stroke-width="4" />
            <rect x="160" y="-60" width="1300" height="900" fill="#6e4232" stroke={INK} stroke-width="3" />
            <rect x="160" y="-60" width="1300" height="900" fill="url(#bricks)" opacity="0.45" />
            <rect x="160" y="-60" width="1300" height="900" fill="url(#hatch-2)" opacity="0.3" />
            <path d="M160 -60 V860 M1460 -60 V860" stroke="#8a5a44" stroke-width="16" />
            <path d="M160 268 H1460 M160 508 H1460" stroke="#a08060" stroke-width="8" opacity="0.6" />
            {panes}
        </g>
    </g>)
}

// ----------------------------------------------------------------------- the tallies

/// The lattice the tally marks reveal: an isometric cube of 3 x 3 x 3 atoms.
fn lattice_points() -> (Vec<(f32, f32)>, Vec<((f32, f32), (f32, f32))>) {
    let s = 150.0;
    let ex = (0.866 * s, 0.5 * s);
    let ez = (-0.866 * s, 0.5 * s);
    let at = |i: i32, j: i32, k: i32| (810.0 + i as f32 * ex.0 + k as f32 * ez.0, 400.0 + i as f32 * ex.1 + k as f32 * ez.1 - j as f32 * s);
    let mut nodes = Vec::new();
    let mut bonds = Vec::new();
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                nodes.push(at(i, j, k));
                if i < 1 {
                    bonds.push((at(i, j, k), at(i + 1, j, k)));
                }
                if j < 1 {
                    bonds.push((at(i, j, k), at(i, j + 1, k)));
                }
                if k < 1 {
                    bonds.push((at(i, j, k), at(i, j, k + 1)));
                }
            }
        }
    }
    (nodes, bonds)
}

fn segment_distance(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let u = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0);
    let (qx, qy) = (a.0 + u * dx - p.0, a.1 + u * dy - p.1);
    (qx * qx + qy * qy).sqrt()
}

/// A hand writing on the page, reaching in from off it: the pencil's point at (x, y), the
/// arm running away along `dir` (degrees; 0 = from below, 90 = from the left), at size `k`.
#[allow(clippy::too_many_arguments)]
fn writing_hand(x: f32, y: f32, dir: f32, sleeve: &str, cuff: &str, skin: &str, k: f32, t: f32, seed: u32) -> Svgr<'static> {
    let wiggle = ((t * 7.0 + seed as f32).sin() * 2.0, (t * 5.3 + seed as f32 * 2.0).cos() * 1.4);
    let wrist = 18.0 * k;
    let pencil_len = 30.0 * k;
    let pencil = format!(
        "M0 0 L{0} {1} L{0} {2} L-{0} {2} L-{0} {1} Z",
        n(0.8 * k), n(2.6 * k), n(pencil_len)
    );
    let lead = format!("M0 0 L{0} {1} L-{0} {1} Z", n(0.4 * k), n(1.3 * k));
    let sleeve_d = format!(
        "M-{0} {1} L{0} {1} L{2} {3} L-{2} {3} Z",
        n(6.4 * k), n(wrist + 3.0 * k), n(8.6 * k), n(wrist + 90.0 * k)
    );
    let cuff_d = format!("M-{0} {1} L{0} {1} L{2} {3} L-{2} {3} Z", n(4.6 * k), n(wrist - 1.0 * k), n(5.4 * k), n(wrist + 4.0 * k));
    let folds = format!(
        "M-{0} {1} q{2} {3} {4} {5} M{6} {7} q-{2} {3} -{4} {8}",
        n(5.0 * k), n(wrist + 12.0 * k), n(4.0 * k), n(3.0 * k), n(8.0 * k), n(1.0 * k), n(6.0 * k), n(wrist + 24.0 * k), n(-1.0 * k)
    );
    svgr!(<g transform={format!("translate({} {}) rotate({})", n(x + wiggle.0), n(y + wiggle.1), n(dir))}>
        <g transform="rotate(22)">
            <path d={pencil} fill="#c99a48" stroke={INK} stroke-width="1.4" />
            <path d={lead} fill="#2a2a2a" />
        </g>
        <g transform={format!("translate(0 {}) rotate(180) scale({})", n(wrist), k)}>{wear::hand(Hand::Grip, skin, 17.0, None)}</g>
        <path d={sleeve_d} fill={sleeve.to_owned()} stroke={INK} stroke-width="2.2" />
        <path d={folds} stroke={wear::dark(sleeve, 0.4)} stroke-width="2" fill="none" />
        <path d={cuff_d} fill={cuff.to_owned()} stroke={INK} stroke-width="1.6" />
    </g>)
}

fn tallies(t: f32, a: &Art) -> Svgr<'static> {
    let c1 = cue(a, 0, 1);
    let c2 = cue(a, 0, 2);
    let marks_p = progress(t, c1 + 2.4, c2 - c1 - 1.8);
    let pattern = ramp(t, c2 - 0.2, 1.8);
    let withdraw = ease_in_out(progress(t, c2 + 0.1, 1.4));
    let (nodes, bonds) = lattice_points();
    let mut faint = String::new();
    let mut strong = String::new();
    let cols = 54;
    let rows = 28;
    let total = cols * rows;
    let shown = (total as f32 * marks_p.powf(1.2)) as usize;
    let mut order = Rng::new(10_000);
    let mut ranks: Vec<(u64, usize)> = (0..total).map(|i| (order.next_u64(), i)).collect();
    ranks.sort_unstable();
    let mut visible = vec![false; total];
    for (_, i) in ranks.iter().take(shown) {
        visible[*i] = true;
    }
    let mut jitter = Rng::new(5);
    for (i, seen) in visible.iter().enumerate() {
        let (jx, jy, ja) = (jitter.range(-2.0, 2.0), jitter.range(-2.0, 2.0), jitter.range(-0.08, 0.08));
        if !seen {
            continue;
        }
        let gx = 110.0 + (i % cols) as f32 * 26.0 + jx;
        let gy = 74.0 + (i / cols) as f32 * 23.5 + jy;
        let center = (gx + 8.0, gy + 8.0);
        let node = nodes.iter().map(|p| ((p.0 - center.0).powi(2) + (p.1 - center.1).powi(2)).sqrt()).fold(f32::MAX, f32::min);
        let bond = bonds.iter().map(|(p, q)| segment_distance(center, *p, *q)).fold(f32::MAX, f32::min);
        let dense = node < 30.0 || bond < 10.0;
        let target = if dense { &mut strong } else { &mut faint };
        let (s, c) = ja.sin_cos();
        let mut stroke = |x0: f32, y0: f32, x1: f32, y1: f32| {
            let _ = write!(target, "M{} {} L{} {} ", n(gx + x0 * c - y0 * s), n(gy + x0 * s + y0 * c), n(gx + x1 * c - y1 * s), n(gy + x1 * s + y1 * c));
        };
        for k in 0..4 {
            let x = k as f32 * 4.0;
            stroke(x, 0.0, x + 0.6, 15.0);
        }
        stroke(-2.0, 12.0, 15.0, 2.0);
    }
    let mut glow = Vec::new();
    if pattern > 0.01 {
        let mut d = String::new();
        for (p, q) in &bonds {
            let _ = write!(d, "M{} {} L{} {} ", n(p.0), n(p.1), n(q.0), n(q.1));
        }
        glow.push(svgr!(<path d={d} stroke={CRYSTAL_DEEP} stroke-width="3" fill="none" opacity={0.55 * pattern} />));
        for (k, p) in nodes.iter().enumerate() {
            let pulse = 0.8 + 0.2 * (t * 2.0 + k as f32).sin();
            glow.push(svgr!(<circle cx={p.0} cy={p.1} r={48.0 * pattern * pulse} fill="url(#glow-blue)" opacity={0.85 * pattern} />));
        }
    }
    // the hands of many patient people, each writing in its own corner of the page
    let hands: [(f32, f32, f32, &str, &str, &str); 5] = [
        (330.0, 230.0, 118.0, "#3e4a5a", "#ece3cf", "#e9c7a6"),
        (1290.0, 214.0, -122.0, "#6b4a2e", "#e2d9c4", "#c99a76"),
        (300.0, 620.0, 52.0, "#2f3e56", "#f1ead8", "#ecc9a8"),
        (1320.0, 610.0, -50.0, "#5d4b62", "#e8e0cc", "#a87656"),
        (940.0, 650.0, -8.0, "#46503f", "#efe6d2", "#efd1b3"),
    ];
    let mut hand_svgs = Vec::new();
    for (i, (hx, hy, dir, sleeve, cuff, skin)) in hands.iter().enumerate() {
        let wander = (noise(t * 0.8 + i as f32 * 3.0, 70 + i as u32) * 50.0, noise(t * 0.7 + i as f32 * 5.0, 90 + i as u32) * 34.0);
        let appear = ease_out(progress(t, c1 + 2.0 + i as f32 * 0.22, 0.8));
        let off = (1.0 - appear) * 640.0 + withdraw * 640.0;
        let (ox, oy) = (-(dir.to_radians()).sin() * off, (dir.to_radians()).cos() * off);
        if appear > 0.0 && withdraw < 1.0 {
            hand_svgs.push(writing_hand(hx + wander.0 + ox, hy + wander.1 + oy, *dir, sleeve, cuff, skin, 5.6, t, i as u32));
        }
    }
    let rules: String = (0..30).map(|i| format!("M60 {} H770 M850 {} H1560 ", 70 + i * 24, 70 + i * 24)).collect();
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#3b2a1c" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#hatch-3)" opacity="0.4" />
        <path d="M34 38 Q420 18 806 42 L806 788 Q420 768 34 792 Z" fill="#cfc0a0" />
        <path d="M40 30 Q420 10 806 34 L806 780 Q420 760 40 784 Z" fill="#f1e6cb" stroke={INK} stroke-width="2" />
        <path d="M814 34 Q1200 10 1580 30 L1580 784 Q1200 760 814 780 Z" fill="#f3e9cf" stroke={INK} stroke-width="2" />
        <path d="M760 34 L806 34 L806 780 L760 780 Z" fill="url(#hatch-1)" opacity="0.3" />
        <path d="M814 34 L852 34 L852 780 L814 780 Z" fill="url(#hatch-1)" opacity="0.26" />
        <path d={rules} stroke="#a9b8be" stroke-width="1" opacity="0.5" />
        <path d="M100 30 V784 M880 32 V780" stroke="#c98a8a" stroke-width="1.2" opacity="0.6" />
        <text x="420" y="62" text-anchor="middle" font-family={SCRIPT} font-size="28" fill={INK_SOFT}>"Trials that came to nothing"</text>
        <text x="1200" y="62" text-anchor="middle" font-family={SCRIPT} font-size="28" fill={INK_SOFT}>"continued"</text>
        <text x="70" y="770" font-family={SERIF} font-size="18" fill={INK_SOFT}>"1,204"</text>
        <text x="1550" y="768" text-anchor="end" font-family={SERIF} font-size="18" fill={INK_SOFT}>"1,205"</text>
        <path d={faint} stroke={mix(INK_SOFT, "#8f8473", pattern)} stroke-width="1.1" fill="none" opacity={0.8 - 0.35 * pattern} />
        <path d={strong} stroke={mix(INK, "#14304a", pattern)} stroke-width={1.3 + 0.9 * pattern} fill="none" />
        <circle cx="1460" cy="700" r="9" fill={INK} opacity="0.7" />
        <circle cx="1474" cy="708" r="3" fill={INK} opacity="0.7" />
        <path d="M806 34 L818 34 L822 812 L800 812 Z" fill="#8a2a22" stroke={INK} stroke-width="1" />
        {glow}
        {hand_svgs}
    </g>)
}

// -------------------------------------------------------------------- the levitation

fn levitation(t: f32, a: &Art) -> Svgr<'static> {
    let b1 = a.beat(1);
    let push = 1.0 + 0.06 * ease_in_out(progress(t, b1 - 0.5, 6.5));
    let rise = ease_out(progress(t, b1 - 0.6, 1.6));
    let bench = 585.0;
    let float_y = lerp(bench - 52.0, 404.0, rise) + (t * 1.4).sin() * 3.0 * rise;
    let card = ramp(t, b1 + 2.5, 0.8);
    let mut field = String::new();
    for k in 0..6 {
        let kf = k as f32;
        for side in [-1.0_f32, 1.0] {
            let x0 = 810.0 + side * (34.0 + kf * 14.0);
            let x1 = 810.0 + side * (140.0 + kf * 30.0);
            let top = float_y - 30.0 - kf * 16.0;
            let _ = write!(
                field,
                "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} ",
                n(x0), n(bench - 30.0), n(x0 + side * 10.0), n(float_y + 60.0), n(810.0 + side * (60.0 + kf * 20.0)), n(float_y + 24.0),
                n(810.0 + side * (72.0 + kf * 24.0)), n(top + 30.0), n(810.0 + side * (100.0 + kf * 30.0)), n(top - 40.0),
                n(x1 + side * 36.0), n(top + 40.0), n(x1), n(bench - 12.0)
            );
        }
    }
    let steam: Vec<Svgr> = (0..3)
        .map(|i| {
            let fi = i as f32;
            let pts: Vec<(f32, f32)> = (0..9)
                .map(|k| {
                    let kf = k as f32;
                    (1452.0 + fi * 10.0 + (kf * 0.7 + t * 2.0 + fi).sin() * 5.0, bench - 60.0 - kf * 8.0)
                })
                .collect();
            svgr!(<path d={curve(&pts)} stroke="#ffffff" stroke-width="2.6" fill="none" opacity="0.45" />)
        })
        .collect();
    // two assayers watch: the woman who set the pellet down, and Tally
    let her = assayer();
    let her_at = Place::new(430.0, 812.0, 2.7);
    let mut hp = rig::stand();
    hp.lean = 14.0 - 6.0 * rise;
    hp.head = 8.0 - 10.0 * rise;
    hp.look = -0.3 + 0.5 * rise;
    hp.brow = 0.7 * rise;
    hp.mouth = 0.3 * ramp(t, b1 - 0.2, 0.4) * (1.0 - ramp(t, b1 + 2.6, 0.8));
    hp.smile = 0.5 * ramp(t, b1 + 2.6, 1.0);
    hp.near_arm.hand = Hand::Grip;
    let setting = her.reach(her_at, &hp, true, (680.0, bench - 44.0));
    hp.near_arm = blend(setting, Arm { shoulder: 64.0, elbow: 62.0, wrist: -16.0, hand: Hand::Open }, ease_in_out(progress(t, b1 - 0.7, 1.0)));
    hp.far_arm = her.reach(her_at, &hp, false, (566.0, bench - 4.0));
    hp.far_arm.hand = Hand::Open;
    let hp = rig::alive(hp, t, 21);
    let tweezer = her.hand_at(her_at, &hp, true);
    let him = tally_thirty();
    let him_at = Place::new(1250.0, 812.0, 2.65).flip(true);
    let mut tp = rig::stand();
    tp.lean = 8.0;
    tp.head = 2.0 - 8.0 * rise;
    tp.look = -0.2 + 0.5 * rise;
    tp.brow = 0.4 * rise;
    tp.smile = 0.7 * ramp(t, b1 + 1.6, 1.0);
    tp.far_arm = him.reach(him_at, &tp, false, (1118.0, bench - 4.0));
    tp.far_arm.hand = Hand::Open;
    tp.near_arm.wrist = -40.0;
    tp.near_arm.hand = Hand::Relaxed;
    let chin = face_point(&him, him_at, &tp, 7.0, 4.0);
    tp.near_arm = him.reach(him_at, &tp, true, chin);
    let thinking = tp.near_arm;
    tp.near_arm = blend(thinking, Arm { shoulder: 10.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed }, ramp(t, b1 + 2.2, 0.8));
    let tp = rig::alive(tp, t, 22);
    let mut stripes = String::new();
    for i in 0..60 {
        let x = -10.0 + i as f32 * 28.0;
        let _ = write!(stripes, "M{} -10 V{} ", n(x), n(bench));
    }
    let mut jars = String::new();
    for (i, x) in [1350.0_f32, 1400.0, 1460.0, 1520.0, 1570.0].iter().enumerate() {
        let hgt = 34.0 + (i % 3) as f32 * 10.0;
        let _ = write!(jars, "M{} 440 v-{} q0 -6 6 -6 h22 q6 0 6 6 v{} Z ", n(*x), n(hgt), n(hgt));
    }
    svgr!(<g>
        <rect x="-10" y="-10" width="1640" height="812" fill="#ddd0b2" />
        <path d={stripes} stroke="#cdb98e" stroke-width="10" opacity="0.5" />
        <rect x="-10" y="-10" width="1640" height="812" fill="url(#stipple)" opacity="0.14" />
        <g transform={camera(push, 810.0, 420.0)}>
            <clipPath id="ch09-day"><rect x="90" y="70" width="300" height="360" /></clipPath>
            <g clip-path="url(#ch09-day)">
                {land::sky(Sky::Day, t)}
                {land::clouds(Sky::Day, t, 23, 90.0, 200.0, 3, 0.6)}
                {land::city(land::Era::Mended, Sky::Day, t, 14, 330.0, 0.55, false)}
            </g>
            <path d="M240 70 V430 M90 250 H390" stroke="#6b5127" stroke-width="8" />
            <rect x="84" y="64" width="312" height="372" fill="none" stroke="#6b5127" stroke-width="12" />
            <rect x="70" y="436" width="340" height="16" fill="#cfc0a0" stroke={INK} stroke-width="1.5" />
            <path d="M70 50 C120 190 90 340 120 452 L60 452 L60 50 Z" fill="#9b4a3a" stroke={INK} stroke-width="2" />
            <path d="M410 50 C360 190 390 340 360 452 L420 452 L420 50 Z" fill="#9b4a3a" stroke={INK} stroke-width="2" />
            <path d="M70 50 C120 190 90 340 120 452 L60 452 L60 50 Z" fill="url(#hatch-1)" opacity="0.3" />
            <path d="M810 -10 V92" stroke={INK} stroke-width="2.5" />
            <path d="M776 120 L790 92 H830 L844 120 Z" fill="#3e6b4a" stroke={INK} stroke-width="2" />
            <circle cx="810" cy="126" r="9" fill="#fff6d8" />
            <path d={format!("M776 120 L640 {0} H980 L844 120 Z", n(bench))} fill="#fff6d8" opacity="0.08" />
            <circle cx="1000" cy="170" r="50" fill="#efe6cf" stroke={INK} stroke-width="3" />
            <circle cx="1000" cy="170" r="42" fill="none" stroke="#8a7a5a" stroke-width="1" />
            <path d="M1000 170 L1000 140 M1000 170 L1022 178" stroke={INK} stroke-width="3" stroke-linecap="round" />
            <rect x="1400" y="110" width="170" height="210" fill="#f1eadb" stroke={INK} stroke-width="2" />
            <text x="1485" y="158" text-anchor="middle" font-family={SERIF_SC} font-size="24" letter-spacing="3" fill={INK}>"June"</text>
            <text x="1485" y="238" text-anchor="middle" font-family={CANON} font-size="66" fill={RED_INK}>"2061"</text>
            <path d="M1420 260 H1550 M1420 282 H1550" stroke="#93a5ad" stroke-width="1" />
            <rect x="1316" y="120" width="32" height="220" rx="16" fill="#f1eadb" stroke={INK} stroke-width="2" />
            <circle cx="1332" cy="318" r="15" fill={RED_INK} stroke={INK} stroke-width="1.5" />
            <rect x="1327" y="220" width="10" height="92" fill={RED_INK} />
            <path d="M1348 150 h8 M1348 180 h8 M1348 210 h8 M1348 240 h8 M1348 270 h8" stroke={INK} stroke-width="1.5" />
            <text x="1258" y="226" font-family={SERIF} font-style="italic" font-size="26" fill={INK}>"21°"</text>
            <rect x="1330" y="440" width="290" height="10" fill="#6e4a2b" stroke={INK} stroke-width="1.5" />
            <path d={jars} fill="#a9c3b0" fill-opacity="0.6" stroke={INK} stroke-width="1.4" />
            {her.draw(her_at, &hp, t)}
            <path d={format!("M{} {} L{} {}", n(tweezer.0), n(tweezer.1), n(tweezer.0 + 22.0), n(tweezer.1 + 14.0))} stroke="#9aa3ad" stroke-width="2.4" stroke-linecap="round" />
            {him.draw(him_at, &tp, t)}
            <rect x="300" y={bench} width="1240" height="22" fill="#8a603a" stroke={INK} stroke-width="2" />
            <rect x="320" y={bench + 22.0} width="1200" height="250" fill="#6e4a2b" stroke={INK} stroke-width="2" />
            <rect x="320" y={bench + 22.0} width="1200" height="250" fill="url(#hatch-2)" opacity="0.4" />
            <path d={format!("M320 {0} H1520 M720 {1} V812 M1120 {1} V812", n(bench + 112.0), n(bench + 22.0))} stroke={INK} stroke-width="1.5" />
            <path d={format!("M490 {0} h60 M890 {0} h60 M1290 {0} h60", n(bench + 66.0))} stroke={GOLD} stroke-width="5" stroke-linecap="round" />
            <path d={format!("M700 {0} L720 {1} L900 {1} L920 {0} Z", n(bench), n(bench - 34.0))} fill="#4a3a26" stroke={INK} stroke-width="2" />
            <ellipse cx="810" cy={bench - 28.0} rx="140" ry="32" fill="#6f7882" stroke={INK} stroke-width="2.5" />
            <ellipse cx="810" cy={bench - 34.0} rx="140" ry="32" fill="#9aa3ad" stroke={INK} stroke-width="2.5" />
            <ellipse cx="810" cy={bench - 34.0} rx="70" ry="15" fill="#4a5058" stroke={INK} stroke-width="2" />
            <path d={format!("M684 {0} C720 {1} 900 {1} 936 {0}", n(bench - 46.0), n(bench - 56.0))} stroke="#ffffff" stroke-width="3" opacity="0.35" fill="none" />
            <path d={field} stroke={CRYSTAL_DEEP} stroke-width="1.8" fill="none" stroke-dasharray="7 9" stroke-dashoffset={-t * 28.0} opacity={0.75 * rise} />
            <circle cx="810" cy={float_y} r="160" fill="url(#glow-blue)" opacity={0.15 + 0.45 * rise} />
            <ellipse cx="810" cy={float_y + 8.0} rx="52" ry="13" fill="#20262c" stroke={INK} stroke-width="2" />
            <ellipse cx="810" cy={float_y} rx="52" ry="13" fill="#3c4550" stroke={CRYSTAL} stroke-width="2.5" />
            <ellipse cx="797" cy={float_y - 3.0} rx="18" ry="3.5" fill="#ffffff" opacity="0.35" />
            <ellipse cx="810" cy={bench - 34.0} rx={56.0 - 18.0 * rise} ry="5" fill="#000000" opacity="0.22" />
            <path d={format!("M1410 {0} L1416 {1} L1486 {1} L1492 {0} Z", n(bench), n(bench - 54.0))} fill="#f4efe4" stroke={INK} stroke-width="2" />
            <path d={format!("M1492 {0} C1516 {0} 1516 {1} 1490 {2}", n(bench - 42.0), n(bench - 12.0), n(bench - 10.0))} stroke={INK} stroke-width="4" fill="none" />
            <ellipse cx="1452" cy={bench + 2.0} rx="62" ry="7" fill="#e8e0cc" stroke={INK} stroke-width="1.5" />
            {steam}
            <g opacity={card} transform={format!("translate(930 {}) rotate(-5)", n(bench - 78.0))}>
                <rect x="0" y="0" width="170" height="70" fill="#f3ecda" stroke={INK} stroke-width="2" />
                <text x="85" y="28" text-anchor="middle" font-family={SCRIPT} font-size="21" fill={INK}>"Assay No. 61,014"</text>
                <text x="85" y="58" text-anchor="middle" font-family={SCRIPT} font-size="30" fill="#2f7a2a">"true"</text>
            </g>
        </g>
    </g>)
}

// ------------------------------------------------------------------------- the wires

fn wires(t: f32, a: &Art) -> Svgr<'static> {
    let c = cue(a, 1, 1);
    let (vp, horizon) = (40.0, 372.0);
    let feet: Vec<(f32, f32, f32)> = (0..7)
        .map(|k| {
            let s = 1.0 / (1.0 + k as f32 * 0.72);
            (vp + (1280.0 - vp) * s, horizon + (700.0 - horizon) * s, s)
        })
        .collect();
    let mut pylons = Vec::new();
    let mut attach: Vec<Vec<(f32, f32)>> = Vec::new();
    for (k, (x, y, s)) in feet.iter().enumerate() {
        let (svg, pts) = land::pylon(*x, *y, 470.0 * s, Sky::Day, k as f32 / 7.0);
        pylons.push(svg);
        attach.push(pts);
    }
    pylons.reverse();
    let wires_n = attach.iter().map(Vec::len).min().unwrap_or(0);
    let mut lines = String::new();
    let mut spans: Vec<(usize, [(f32, f32); 3])> = Vec::new();
    for j in 0..wires_n {
        let a0 = attach[0][j];
        let _ = write!(lines, "M1700 {} Q1500 {} {} {} ", n(a0.1 + 20.0), n(a0.1 + 60.0), n(a0.0), n(a0.1));
        for k in 0..feet.len() - 1 {
            let (p, q) = (attach[k][j], attach[k + 1][j]);
            let sag = 40.0 * feet[k].2;
            let mid = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0 + sag);
            let _ = write!(lines, "Q{} {} {} {} ", n(mid.0), n(mid.1), n(q.0), n(q.1));
            spans.push((k, [p, mid, q]));
        }
    }
    let at = |span: &[(f32, f32); 3], u: f32| {
        (
            (1.0 - u).powi(2) * span[0].0 + 2.0 * u * (1.0 - u) * span[1].0 + u * u * span[2].0,
            (1.0 - u).powi(2) * span[0].1 + 2.0 * u * (1.0 - u) * span[1].1 + u * u * span[2].1,
        )
    };
    let hum = ramp(t, c + 1.4, 1.5);
    let mut notes = Vec::new();
    for (i, (k, span)) in spans.iter().enumerate() {
        if (i * 7 + k) % 3 != 0 {
            continue;
        }
        let u = (t * 0.32 + i as f32 * 0.29).rem_euclid(1.0);
        let p = at(span, u);
        let s = lerp(feet[*k].2, feet[*k + 1].2, u);
        let glow = (std::f32::consts::PI * u).sin() * (0.3 + 0.7 * hum);
        notes.push(svgr!(<g opacity={glow}>
            <circle cx={p.0} cy={p.1} r={46.0 * s} fill="url(#glow-blue)" />
            <ellipse cx={p.0} cy={p.1} rx={11.0 * s + 1.5} ry={7.5 * s + 1.0} fill="#f4fbff" stroke={CRYSTAL_DEEP} stroke-width="1.2" transform={format!("rotate(-20 {} {})", n(p.0), n(p.1))} />
        </g>));
    }
    let perch: [(usize, f32); 6] = [(1, 0.18), (3, 0.27), (1, 0.42), (5, 0.5), (3, 0.63), (5, 0.74)];
    let mut birds = String::new();
    for (i, (j, u)) in perch.iter().enumerate() {
        let span = &spans[(*j).min(wires_n.saturating_sub(1)) * (feet.len() - 1)].1;
        let p = at(span, *u);
        let hop = ((t * 1.7 + i as f32 * 2.1).sin() * 0.5 + 0.5).powf(30.0) * 6.0;
        let _ = write!(birds, "M{} {} c-4 -10 6 -16 12 -10 l6 -3 l-3 6 c2 8 -4 12 -12 10 Z M{} {} l-7 4 l2 -6 Z ", n(p.0 - 6.0), n(p.1 - 3.0 - hop), n(p.0 - 6.0), n(p.1 - 6.0 - hop));
    }
    // a girl on the stile, listening, and her father pointing out the hum
    let girl = {
        let mut c = people::child(611);
        c.build = people::SELENIUM_GIRL.build;
        c.outfit = people::SELENIUM_GIRL.outfit;
        c.face.hat = Hat::None;
        c.face.hair = Hair::Plait;
        c.face.soot = 0.0;
        c.face.freckles = 0.4;
        c.outfit.coat_color = "#3f6b8a";
        c.outfit.skirt = "#2f5a72";
        c.outfit.extra = "#e6dfcd";
        c.outfit.patches = false;
        c.worn = false;
        c
    };
    let rail = 600.0;
    let girl_at = Place::new(470.0, rail - 4.0, 2.5);
    let swing = (t * 2.2).sin();
    let mut gp = rig::sit();
    gp.lean = -2.0;
    gp.head = -16.0 - 6.0 * hum;
    gp.look = 0.7;
    gp.smile = 0.3 + 0.5 * hum;
    gp.mouth = 0.15 * hum;
    gp.near_leg = Leg { hip: 52.0 + 8.0 * swing, knee: 62.0 + 14.0 * swing, ankle: 0.0 };
    gp.far_leg = Leg { hip: 46.0 - 8.0 * swing, knee: 54.0 - 12.0 * swing, ankle: 0.0 };
    gp.near_arm = girl.reach(girl_at, &gp, true, (500.0, rail - 2.0));
    gp.far_arm = girl.reach(girl_at, &gp, false, (444.0, rail - 2.0));
    gp.near_arm.hand = Hand::Grip;
    gp.far_arm.hand = Hand::Grip;
    let gp = rig::alive(gp, t, 31);
    let dad = {
        let mut c = people::townsperson(3131);
        c.build = rig::Build { chest: 29.0, ..rig::Build::MAN };
        c.face.hat = Hat::Cap;
        c.face.hat_color = "#6f6a5c";
        c.face.hair = Hair::Short;
        c.face.beard = Beard::Short;
        c.face.age = 0.35;
        c.outfit.coat = Coat::Jacket;
        c.outfit.coat_color = "#4f5a44";
        c.outfit.neck = "#9c3b2a";
        c.worn = true;
        c
    };
    let dad_at = Place::new(268.0, 776.0, 2.3);
    let point = ease_in_out(progress(t, c + 0.8, 1.0));
    let mut dp = rig::stand();
    dp.lean = 4.0;
    dp.head = -18.0;
    dp.look = 0.6;
    dp.smile = 0.6;
    dp.near_arm = blend(Arm { shoulder: 10.0, elbow: 20.0, wrist: 0.0, hand: Hand::Relaxed }, Arm { shoulder: 140.0, elbow: 10.0, wrist: 0.0, hand: Hand::Point }, point);
    dp.far_arm = dad.reach(dad_at, &dp, false, (360.0, rail + 2.0));
    dp.far_arm.hand = Hand::Grip;
    let dp = rig::alive(dp, t, 32);
    let blades = grass(77, 300, 650.0, 800.0, 10.0, 24.0, t);
    svgr!(<g>
        {land::sky(Sky::Day, t)}
        {land::clouds(Sky::Day, t, 8, 40.0, 240.0, 6, 1.0)}
        {land::fields(Sky::Day, t, 2, 372.0)}
        {pylons}
        <path d={lines} stroke={INK} stroke-width="1.5" fill="none" />
        <path d={birds} fill={INK} />
        {notes}
        <path d="M-10 640 C300 610 700 650 1000 630 C1250 614 1450 640 1640 626 L1640 812 L-10 812 Z" fill={LEAF} stroke={INK} stroke-width="1.5" />
        <path d="M-10 640 C300 610 700 650 1000 630 C1250 614 1450 640 1640 626 L1640 812 L-10 812 Z" fill="url(#hatch-1)" opacity="0.2" />
        <path d="M600 812 C680 730 760 690 880 660 C1000 636 1140 630 1300 626 L1300 632 C1150 638 1020 648 910 672 C800 700 740 740 740 812 Z" fill="#c9b48a" opacity="0.75" />
        {dad.draw(dad_at, &dp, t)}
        <path d="M340 790 L346 560 M590 790 L584 560" stroke="#6b4a2e" stroke-width="16" stroke-linecap="round" />
        <path d="M330 600 H600 M332 660 H596 M334 720 H592" stroke="#7a5a3a" stroke-width="12" stroke-linecap="round" />
        <path d="M340 790 L346 560 M590 790 L584 560 M330 600 H600 M332 660 H596 M334 720 H592" stroke={INK} stroke-width="1.4" fill="none" opacity="0.6" />
        <path d="M420 760 h90 v-12 h-90 Z" fill="#8a6a44" stroke={INK} stroke-width="1.4" />
        {girl.draw(girl_at, &gp, t)}
        <path d={blades} stroke="#2f5a22" stroke-width="1.6" fill="none" />
    </g>)
}

// -------------------------------------------------------------------- the river

fn river(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Day;
    let b2 = a.beat(2);
    let nose = 360.0 + (t - (b2 - 1.2)) * 330.0;
    let fish_p = progress(t, b2 + 1.9, 0.9);
    let fish = if fish_p > 0.0 && fish_p < 1.0 {
        let fx = lerp(1000.0, 1110.0, fish_p);
        let fy = 640.0 - 130.0 * 4.0 * fish_p * (1.0 - fish_p);
        let ang = lerp(-50.0, 50.0, fish_p);
        svgr!(<g transform={format!("translate({} {}) rotate({})", n(fx), n(fy), n(ang))}>
            <path d="M-24 0 C-10 -11 12 -11 24 0 C12 11 -10 11 -24 0 Z M-24 0 L-37 -10 L-37 10 Z" fill="#c9d3d8" stroke={INK} stroke-width="1.5" />
            <path d="M-4 -8 C0 -3 0 3 -4 8" stroke={INK} stroke-width="1" fill="none" />
            <circle cx="15" cy="-2" r="2" fill={INK} />
        </g>)
    } else {
        Svgr::default()
    };
    let splash = ramp(t, b2 + 2.75, 0.1) * (1.0 - ramp(t, b2 + 2.9, 0.8));
    let ring = progress(t, b2 + 2.8, 1.6);
    let ring_on = if ring > 0.0 { (1.0 - ring) * 0.8 } else { 0.0 };
    // an old angler on the near bank, on his stool, who looks round when the fish jumps
    let angler = {
        let mut c = people::townsperson(5151);
        c.face.hat = Hat::Bowler;
        c.face.hat_color = "#4a4036";
        c.face.age = 0.85;
        c.face.beard = Beard::Short;
        c.face.hair = Hair::Short;
        c.face.hair_color = "#d8d2c6";
        c.face.hair_shade = "#9a948a";
        c.face.brow_color = "#c8c2b6";
        c.build = rig::Build { belly: 5.0, stoop: 0.3, ..rig::Build::MAN };
        c.outfit.coat = Coat::Great;
        c.outfit.coat_color = "#5a5a44";
        c.outfit.neck = "#8a3a2a";
        c.worn = true;
        c
    };
    let seat = (1360.0, 652.0);
    let angler_at = Place::new(seat.0, seat.1, 2.2).flip(true);
    let look = ramp(t, b2 + 2.0, 0.5);
    let mut ap = rig::sit();
    ap.lean = 14.0;
    ap.head = 10.0 - 12.0 * look;
    ap.look = -0.2 + 0.5 * look;
    ap.brow = 0.7 * look;
    ap.smile = 0.2 + 0.6 * ramp(t, b2 + 3.0, 0.8);
    ap.near_leg = Leg { hip: 70.0, knee: 80.0, ankle: 0.0 };
    ap.far_leg = Leg { hip: 64.0, knee: 70.0, ankle: 0.0 };
    ap.near_arm = Arm { shoulder: 44.0, elbow: 50.0, wrist: 10.0, hand: Hand::Grip };
    ap.far_arm = Arm { shoulder: 30.0, elbow: 70.0, wrist: 0.0, hand: Hand::Grip };
    let ap = rig::alive(ap, t, 41);
    let rod_hand = angler.hand_at(angler_at, &ap, true);
    let butt = angler.hand_at(angler_at, &ap, false);
    let dip = (t * 1.1).sin() * 6.0;
    let rod_tip = (rod_hand.0 - 330.0, rod_hand.1 - 200.0 + dip);
    let float = (1000.0 + (t * 0.8).sin() * 4.0, 652.0 + (t * 2.0).sin() * 2.0);
    svgr!(<g>
        {land::sky(sky, t)}
        {land::sun(1360.0, 100.0, 30.0, sky, t)}
        {land::clouds(sky, t, 6, 30.0, 200.0, 5, 1.0)}
        {land::city(land::Era::Mended, sky, t, 14, 300.0, 0.85, false)}
        {land::river(sky, t, 470.0, 812.0, 7)}
        {land::maglev(-20.0, 1640.0, 340.0, 470.0, 1.55, t, sky, nose)}
        {land::sailboat(420.0 + t * 8.0, 600.0, 1.2, t, sky)}
        <ellipse cx="1110" cy="646" rx={10.0 + 70.0 * ring} ry={3.0 + 14.0 * ring} fill="none" stroke="#ffffff" stroke-width="2" opacity={ring_on} />
        {fish}
        <path d="M1100 640 l-14 -22 M1110 636 l0 -26 M1120 640 l14 -22" stroke="#ffffff" stroke-width="3" opacity={splash} />
        <path d="M1150 812 C1170 720 1240 680 1640 668 L1640 812 Z" fill="#6f8a4a" stroke={INK} stroke-width="2" />
        <path d="M1150 812 C1170 720 1240 680 1640 668 L1640 812 Z" fill="url(#hatch-1)" opacity="0.25" />
        {land::reeds(1170.0, 1640.0, 760.0, 110.0, t, 31, sky, 0.5, 0.0)}
        <path d={format!("M{} {} L{} {}", n(butt.0), n(butt.1), n(rod_tip.0), n(rod_tip.1))} stroke="#5a3f28" stroke-width="4" stroke-linecap="round" />
        <path d={format!("M{} {} Q{} {} {} {}", n(rod_tip.0), n(rod_tip.1), n(rod_tip.0 - 30.0), n(560.0), n(float.0), n(float.1))} stroke="#e8e4dc" stroke-width="1.2" fill="none" opacity="0.85" />
        <path d={format!("M{} {} v-8", n(float.0), n(float.1))} stroke="#c94a32" stroke-width="4" stroke-linecap="round" />
        <path d="M1330 652 L1390 652 M1336 656 L1384 740 M1384 656 L1336 740" stroke="#4a3424" stroke-width="5" stroke-linecap="round" />
        {angler.draw(angler_at, &ap, t)}
        <path d="M1440 742 C1440 712 1500 712 1500 742 Z" fill="#7a6a4a" stroke={INK} stroke-width="1.8" />
        <path d="M1452 724 h36 M1446 734 h48" stroke="#5a4a30" stroke-width="1.2" />
        {land::flock(200.0, 60.0, 1000.0, 140.0, 5, 24.0, t, 2, land::Bird::Gull, sky)}
    </g>)
}

// -------------------------------------------------------------------- the forest

fn forest(t: f32, a: &Art) -> Svgr<'static> {
    let sky = Sky::Gold;
    let b3 = a.beat(3);
    // the Heap greens from its foot to its summit and a wood comes up over it: the green
    // Heap is revealed over the bare one by a soft front climbing the slope
    let climb = ease_in_out(progress(t, b3 - 0.6, 4.2));
    let front = lerp(830.0, -160.0, climb);
    // children in the foreground: a girl flying the kite, a boy pointing, a little one with
    // a daisy chain
    let girl = {
        let mut c = people::child(707);
        c.build = people::SELENIUM_GIRL.build;
        c.outfit = people::SELENIUM_GIRL.outfit;
        c.face.hat = Hat::None;
        c.face.hair = Hair::Plait;
        c.face.soot = 0.0;
        c.outfit.coat_color = "#b05a3a";
        c.outfit.skirt = "#8a4a32";
        c.outfit.extra = "#efe6d2";
        c.outfit.patches = false;
        c.worn = false;
        c
    };
    let boy = {
        let mut c = people::child(808);
        c.build = people::TALLY_BOY.build;
        c.outfit = people::TALLY_BOY.outfit;
        c.face.hat = Hat::Cap;
        c.face.hat_color = "#5a5a6a";
        c.face.hair = Hair::Tousled;
        c.face.soot = 0.0;
        c.outfit.coat = Coat::Jacket;
        c.outfit.coat_color = "#3e5c7c";
        c.outfit.patches = false;
        c.worn = false;
        c
    };
    let little = {
        let mut c = people::child(909);
        c.build = rig::Build { thigh: 24.0, shin: 23.0, torso: 33.0, head: 26.0, ..rig::Build::CHILD };
        c.face.hat = Hat::None;
        c.face.hair = Hair::Tousled;
        c.face.soot = 0.0;
        c.face.child = 1.0;
        c.outfit.coat = Coat::Jacket;
        c.outfit.coat_color = "#c9a14a";
        c.outfit.patches = false;
        c.worn = false;
        c
    };
    let kite_on = ramp(t, b3 + 0.4, 1.0);
    let girl_at = Place::new(1190.0, 770.0, 2.6);
    let tug = (t * 2.3).sin();
    let mut gp = rig::stand();
    gp.head = -20.0;
    gp.look = 0.9;
    gp.smile = 0.85;
    gp.lean = -6.0;
    gp.near_arm = Arm { shoulder: 128.0 + 6.0 * tug, elbow: 20.0, wrist: 0.0, hand: Hand::Grip };
    gp.far_arm = Arm { shoulder: 104.0 + 4.0 * tug, elbow: 30.0, wrist: 0.0, hand: Hand::Grip };
    gp.near_leg = Leg { hip: 12.0, knee: 4.0, ankle: 0.0 };
    gp.far_leg = Leg { hip: -14.0, knee: 2.0, ankle: 0.0 };
    let gp = rig::alive(gp, t, 51);
    let hand = girl.hand_at(girl_at, &gp, true);
    let boy_at = Place::new(980.0, 776.0, 2.5);
    let mut bp = rig::stand();
    bp.head = -18.0;
    bp.look = 0.8;
    bp.smile = 0.9;
    bp.mouth = 0.45;
    bp.lean = -4.0;
    bp.near_arm = Arm { shoulder: 150.0, elbow: 6.0, wrist: 0.0, hand: Hand::Point };
    bp.far_arm = Arm { shoulder: -10.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed };
    let bp = rig::alive(bp, t, 52);
    let little_at = Place::new(420.0, 742.0, 2.4);
    let mut lp = rig::sit();
    lp.lean = 10.0;
    lp.head = 14.0;
    lp.look = -0.6;
    lp.smile = 0.6;
    lp.near_leg = Leg { hip: 86.0, knee: 14.0, ankle: 6.0 };
    lp.far_leg = Leg { hip: 82.0, knee: 40.0, ankle: 0.0 };
    lp.near_arm = Arm { shoulder: 40.0, elbow: 60.0, wrist: 0.0, hand: Hand::Grip };
    lp.far_arm = Arm { shoulder: 34.0, elbow: 70.0, wrist: 0.0, hand: Hand::Grip };
    let lp = rig::alive(lp, t, 53);
    let lh = little.hand_at(little_at, &lp, true);
    let mut chain = String::new();
    for i in 0..9 {
        let fi = i as f32;
        dot(&mut chain, lh.0 - 30.0 + fi * 10.0, lh.1 + 10.0 + (fi * 0.7).sin() * 8.0 + fi * 2.0, 4.0);
    }
    let kite = (1430.0 + noise(t * 0.7, 5) * 30.0, 140.0 + noise(t * 0.9, 6) * 20.0);
    let tail = curve(&[
        (kite.0, kite.1 + 40.0),
        (kite.0 - 10.0 + (t * 3.0).sin() * 8.0, kite.1 + 80.0),
        (kite.0 + (t * 3.0 + 1.0).sin() * 10.0, kite.1 + 120.0),
        (kite.0 - 8.0 + (t * 3.0 + 2.0).sin() * 10.0, kite.1 + 160.0),
    ]);
    let blades = grass(919, 260, 690.0, 800.0, 10.0, 26.0, t);
    svgr!(<g>
        {land::sky(sky, t)}
        {land::sun(1330.0, 250.0, 40.0, sky, t)}
        {land::clouds(sky, t, 10, 40.0, 200.0, 5, 1.0)}
        {land::city(land::Era::Mended, sky, t, 15, 560.0, 0.7, false)}
        {land::river(sky, t, 600.0, 812.0, 8)}
        <linearGradient id="ch09-front" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#000000" />
            <stop offset="1" stop-color="#ffffff" />
        </linearGradient>
        <linearGradient id="ch09-behind" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stop-color="#ffffff" />
            <stop offset="1" stop-color="#000000" />
        </linearGradient>
        <mask id="ch09-bare">
            <rect x="-20" y="-600" width="1660" height={(front - 108.0 + 600.0).max(0.0)} fill="#ffffff" />
            <rect x="-20" y={front - 110.0} width="1660" height="110" fill="url(#ch09-behind)" />
        </mask>
        <g mask="url(#ch09-bare)">{if front > -150.0 { land::heap(740.0, 680.0, 1180.0, 500.0, t, sky, 3, 0.1) } else { Svgr::default() }}</g>
        <mask id="ch09-grow">
            <rect x="-20" y={front - 110.0} width="1660" height="110" fill="url(#ch09-front)" />
            <rect x="-20" y={front - 2.0} width="1660" height="900" fill="#ffffff" />
        </mask>
        <g mask="url(#ch09-grow)">{if climb > 0.0 { land::heap(740.0, 680.0, 1180.0, 500.0, t, sky, 3, 0.94) } else { Svgr::default() }}</g>
        <path d="M-10 700 C400 676 900 696 1640 678 L1640 812 L-10 812 Z" fill="#7fa060" stroke={INK} stroke-width="1.8" />
        <path d="M-10 700 C400 676 900 696 1640 678 L1640 812 L-10 812 Z" fill="url(#hatch-1)" opacity="0.18" />
        {land::flowers(-10.0, 1630.0, 700.0, 790.0, 70, 920)}
        <path d={blades} stroke="#3f6a2a" stroke-width="1.6" fill="none" />
        <g opacity={kite_on}>
            <path d={format!("M{} {} Q{} {} {} {}", n(hand.0), n(hand.1), n((hand.0 + kite.0) / 2.0), n((hand.1 + kite.1) / 2.0 + 50.0), n(kite.0), n(kite.1 + 40.0))} stroke={INK} stroke-width="1.2" fill="none" />
            <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(kite.0), n(kite.1 - 40.0), n(kite.0 + 28.0), n(kite.1), n(kite.0), n(kite.1 + 40.0), n(kite.0 - 28.0), n(kite.1))} fill="#c94a32" stroke={INK} stroke-width="2" />
            <path d={format!("M{} {} V{} M{} {} H{}", n(kite.0), n(kite.1 - 40.0), n(kite.1 + 40.0), n(kite.0 - 28.0), n(kite.1), n(kite.0 + 28.0))} stroke="#f2d36b" stroke-width="2" />
            <path d={tail} stroke="#f2d36b" stroke-width="2.5" fill="none" />
        </g>
        {little.draw(little_at, &lp, t)}
        <path d={chain} fill="#fff8e8" stroke="#c9a14a" stroke-width="1.2" />
        {boy.draw(boy_at, &bp, t)}
        {girl.draw(girl_at, &gp, t)}
        {land::flock(300.0, 60.0, 900.0, 160.0, 8, 14.0, t, 4, land::Bird::Sparrow, sky)}
    </g>)
}
