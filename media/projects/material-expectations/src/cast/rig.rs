//! The skeleton of every character: proportions, a pose of joint angles, forward
//! kinematics, two-bone reach, ground contact and a walk cycle.
//!
//! Characters stand in profile facing right with the soles of their feet on y = 0; x points
//! forward and y down, in "body units" (an adult man is about 180 units tall). Angles are in
//! degrees: 0 hangs straight down, positive swings forward (toward +x). Knees flex backward,
//! elbows forward.

/// Lengths of a body, in body units.
#[derive(Debug, Clone, Copy)]
pub struct Build {
    pub thigh: f32,
    pub shin: f32,
    /// Height of the ankle joint above the sole.
    pub ankle: f32,
    /// Hip joint to shoulder joint.
    pub torso: f32,
    pub neck: f32,
    /// Chin to crown; the face is drawn at `head / 31` of its design size.
    pub head: f32,
    pub upper_arm: f32,
    pub forearm: f32,
    pub hand: f32,
    /// Depth of the chest, front to back.
    pub chest: f32,
    /// How far the belly comes forward of the chest line.
    pub belly: f32,
    /// Limb thickness multiplier.
    pub limb: f32,
    /// Forward curve of the upper spine, 0 upright .. 1 bent with age.
    pub stoop: f32,
    /// Foot length multiplier.
    pub foot: f32,
}

impl Build {
    pub const MAN: Build = Build {
        thigh: 45.0,
        shin: 43.0,
        ankle: 7.0,
        torso: 56.0,
        neck: 6.0,
        head: 31.0,
        upper_arm: 33.0,
        forearm: 29.0,
        hand: 17.0,
        chest: 28.0,
        belly: 0.0,
        limb: 1.0,
        stoop: 0.0,
        foot: 1.0,
    };

    pub const WOMAN: Build = Build {
        thigh: 42.0,
        shin: 40.0,
        ankle: 6.5,
        torso: 52.0,
        neck: 6.5,
        head: 29.5,
        upper_arm: 30.0,
        forearm: 26.0,
        hand: 15.5,
        chest: 25.0,
        belly: 0.0,
        limb: 0.88,
        stoop: 0.0,
        foot: 0.88,
    };

    /// A child of about nine or ten.
    pub const CHILD: Build = Build {
        thigh: 30.0,
        shin: 29.0,
        ankle: 5.0,
        torso: 39.0,
        neck: 4.0,
        head: 27.0,
        upper_arm: 22.0,
        forearm: 19.0,
        hand: 12.0,
        chest: 19.0,
        belly: 1.0,
        limb: 0.72,
        stoop: 0.0,
        foot: 0.7,
    };

    pub fn hip_height(&self) -> f32 {
        self.thigh + self.shin + self.ankle
    }

    pub fn height(&self) -> f32 {
        self.hip_height() + self.torso + self.neck + self.head
    }
}

/// Hand shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hand {
    #[default]
    Relaxed,
    Open,
    Point,
    /// A loose fist round something: a cane, a pen, a ladle.
    Grip,
    Fist,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Arm {
    /// Forward swing of the upper arm from hanging straight down (absolute, not relative to
    /// the torso's lean).
    pub shoulder: f32,
    /// Forward bend of the forearm at the elbow.
    pub elbow: f32,
    /// Forward bend of the hand at the wrist.
    pub wrist: f32,
    pub hand: Hand,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Leg {
    /// Forward swing of the thigh from hanging.
    pub hip: f32,
    /// Backward bend of the shin at the knee.
    pub knee: f32,
    /// Toe up (positive) or down; 0 keeps the sole level.
    pub ankle: f32,
}

/// Where the figure is placed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    /// The lower sole rests on y = 0.
    #[default]
    Feet,
    /// The hip joint sits at (0, 0), for sitting on something.
    Hip,
}

/// Everything that moves.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pose {
    /// Torso tilt forward from upright.
    pub lean: f32,
    /// Head nod forward (down) from level; negative looks up.
    pub head: f32,
    pub near_arm: Arm,
    pub far_arm: Arm,
    pub near_leg: Leg,
    pub far_leg: Leg,
    /// 0 eyes open .. 1 closed.
    pub blink: f32,
    /// 0 closed .. 1 open (speaking, singing).
    pub mouth: f32,
    /// -1 frown .. 1 raised brows.
    pub brow: f32,
    /// -1 looking down .. 1 looking up (the eye in its socket).
    pub look: f32,
    /// 0 neutral .. 1 smiling.
    pub smile: f32,
    pub anchor: Anchor,
    /// Breathing and other small life, added on top.
    pub breath: f32,
}

pub fn dir(angle: f32) -> (f32, f32) {
    let a = angle.to_radians();
    (a.sin(), a.cos())
}

fn add(p: (f32, f32), d: (f32, f32), len: f32) -> (f32, f32) {
    (p.0 + d.0 * len, p.1 + d.1 * len)
}

/// Rotates a torso-local point (x forward, up negative) by the lean about the hip: a
/// forward lean is a clockwise turn on screen, SVG `rotate(lean)`.
pub fn lean_point(p: (f32, f32), lean: f32) -> (f32, f32) {
    let a = lean.to_radians();
    let (s, c) = a.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

/// Joint positions of a posed body, in figure coordinates before ground placement.
#[derive(Debug, Clone, Copy)]
pub struct Joints {
    pub hip: (f32, f32),
    pub near_knee: (f32, f32),
    pub near_ankle: (f32, f32),
    pub far_knee: (f32, f32),
    pub far_ankle: (f32, f32),
    pub shoulder: (f32, f32),
    pub neck: (f32, f32),
    pub near_elbow: (f32, f32),
    pub near_wrist: (f32, f32),
    pub far_elbow: (f32, f32),
    pub far_wrist: (f32, f32),
    /// The figure's vertical shift so that it stands on the ground (or hangs from the hip).
    pub lift: f32,
}

/// Shoulder joint in torso coordinates (hip at the origin, up negative).
pub fn shoulder_local(b: &Build) -> (f32, f32) {
    (2.0 + b.stoop * 10.0, -b.torso * (1.0 - 0.06 * b.stoop))
}

/// Base of the neck in torso coordinates.
pub fn neck_local(b: &Build) -> (f32, f32) {
    let s = shoulder_local(b);
    (s.0 + 2.8 + b.stoop * 6.0, s.1 - b.neck * 0.1 - b.stoop * 1.0)
}

pub fn solve(b: &Build, p: &Pose) -> Joints {
    let hip = (0.0, -b.hip_height());
    let leg = |l: &Leg| {
        let knee = add(hip, dir(l.hip), b.thigh);
        let ankle = add(knee, dir(l.hip - l.knee), b.shin);
        (knee, ankle)
    };
    let (near_knee, near_ankle) = leg(&p.near_leg);
    let (far_knee, far_ankle) = leg(&p.far_leg);
    let s = lean_point(shoulder_local(b), p.lean);
    let shoulder = (hip.0 + s.0, hip.1 + s.1);
    let nk = lean_point(neck_local(b), p.lean);
    let neck = (hip.0 + nk.0, hip.1 + nk.1);
    // arm angles are absolute (from straight down), not relative to the torso's lean
    let arm = |a: &Arm| {
        let elbow = add(shoulder, dir(a.shoulder), b.upper_arm);
        let wrist = add(elbow, dir(a.shoulder + a.elbow), b.forearm);
        (elbow, wrist)
    };
    let (near_elbow, near_wrist) = arm(&p.near_arm);
    let (far_elbow, far_wrist) = arm(&p.far_arm);
    let lift = match p.anchor {
        Anchor::Feet => {
            // the sole of each foot is `ankle` below its ankle joint
            let sole = (near_ankle.1 + b.ankle).max(far_ankle.1 + b.ankle);
            -sole
        }
        Anchor::Hip => -hip.1,
    };
    Joints {
        hip,
        near_knee,
        near_ankle,
        far_knee,
        far_ankle,
        shoulder,
        neck,
        near_elbow,
        near_wrist,
        far_elbow,
        far_wrist,
        lift,
    }
}

/// Two-bone reach: the shoulder and elbow angles that put the wrist at `target` (figure
/// coordinates, as `hand_point` reports them), the elbow bending forward and down.
pub fn reach(b: &Build, p: &Pose, near: bool, target: (f32, f32)) -> Arm {
    let j = solve(b, p);
    // targets are given in placed coordinates; undo the lift
    let target = (target.0, target.1 - j.lift);
    let (sx, sy) = j.shoulder;
    let (dx, dy) = (target.0 - sx, target.1 - sy);
    let dist = (dx * dx + dy * dy).sqrt().clamp(1.0, b.upper_arm + b.forearm - 0.01);
    let (l1, l2) = (b.upper_arm, b.forearm);
    // angle of the target from straight down, forward positive
    let base = dx.atan2(dy).to_degrees();
    let cos_inner = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    let inner = cos_inner.acos().to_degrees();
    let cos_elbow = ((l1 * l1 + l2 * l2 - dist * dist) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
    let elbow = 180.0 - cos_elbow.acos().to_degrees();
    let old = if near { p.near_arm } else { p.far_arm };
    Arm { shoulder: base - inner, elbow, wrist: old.wrist, hand: old.hand }
}

/// Where a wrist is, in placed figure coordinates (feet on the ground at y = 0).
pub fn hand_point(b: &Build, p: &Pose, near: bool) -> (f32, f32) {
    let j = solve(b, p);
    let w = if near { j.near_wrist } else { j.far_wrist };
    let arm = if near { p.near_arm } else { p.far_arm };
    let d = dir(arm.shoulder + arm.elbow + arm.wrist);
    (w.0 + d.0 * b.hand * 0.55, w.1 + d.1 * b.hand * 0.55 + j.lift)
}

/// Standing at ease.
pub fn stand() -> Pose {
    Pose {
        near_arm: Arm { shoulder: 4.0, elbow: 10.0, wrist: 4.0, hand: Hand::Relaxed },
        far_arm: Arm { shoulder: -4.0, elbow: 8.0, wrist: 2.0, hand: Hand::Relaxed },
        near_leg: Leg { hip: 3.0, knee: 2.0, ankle: 0.0 },
        far_leg: Leg { hip: -3.0, knee: 1.0, ankle: 0.0 },
        ..Pose::default()
    }
}

/// A walk cycle at `phase` (radians; one stride per 2π).
pub fn walk(phase: f32, stride: f32) -> Pose {
    let s = phase.sin();
    let c = phase.cos();
    let leg = |sw: f32, cw: f32| Leg {
        hip: 22.0 * stride * sw,
        // the knee bends as the leg swings through, and a little on landing
        knee: (8.0 + 26.0 * stride * (0.5 - 0.5 * cw).powf(1.6) * (if sw > 0.0 { 1.0 } else { 0.35 })).max(2.0),
        ankle: if sw < -0.4 { -16.0 * stride * (-sw - 0.4) } else { 4.0 * stride * sw.max(0.0) },
    };
    Pose {
        lean: 3.0 * stride,
        head: -1.0,
        near_leg: leg(s, c),
        far_leg: leg(-s, -c),
        near_arm: Arm { shoulder: -18.0 * stride * s, elbow: 14.0 + 8.0 * stride * (-s).max(0.0), wrist: 4.0, hand: Hand::Relaxed },
        far_arm: Arm { shoulder: 18.0 * stride * s, elbow: 14.0 + 8.0 * stride * s.max(0.0), wrist: 4.0, hand: Hand::Relaxed },
        ..Pose::default()
    }
}

/// Sitting on a seat at hip height (anchor the figure at the seat).
pub fn sit() -> Pose {
    Pose {
        anchor: Anchor::Hip,
        lean: 6.0,
        near_leg: Leg { hip: 86.0, knee: 92.0, ankle: 0.0 },
        far_leg: Leg { hip: 80.0, knee: 86.0, ankle: 0.0 },
        near_arm: Arm { shoulder: 18.0, elbow: 50.0, wrist: 0.0, hand: Hand::Relaxed },
        far_arm: Arm { shoulder: 12.0, elbow: 46.0, wrist: 0.0, hand: Hand::Relaxed },
        ..Pose::default()
    }
}

/// Small life for any pose: breathing, a blink every few seconds, a little sway.
pub fn alive(mut p: Pose, t: f32, seed: u32) -> Pose {
    let k = seed as f32 * 1.37;
    p.breath = (t * 1.5 + k).sin();
    p.lean += 0.6 * (t * 0.7 + k).sin();
    p.head += 0.8 * (t * 0.53 + k * 2.0).sin();
    // a blink lasting 0.15 s roughly every 3.6 s
    let period = 3.6 + (seed % 5) as f32 * 0.35;
    let ph = (t + k).rem_euclid(period);
    if ph < 0.15 {
        p.blink = p.blink.max(1.0 - ((ph / 0.15) * 2.0 - 1.0).abs());
    }
    p
}

/// Crouching low, as the cell-larks pick at the Heap: knees bent, leaning in.
pub fn crouch() -> Pose {
    Pose {
        lean: 34.0,
        head: 18.0,
        near_leg: Leg { hip: 62.0, knee: 118.0, ankle: 0.0 },
        far_leg: Leg { hip: 40.0, knee: 96.0, ankle: -10.0 },
        near_arm: Arm { shoulder: 46.0, elbow: 40.0, wrist: 10.0, hand: Hand::Grip },
        far_arm: Arm { shoulder: 30.0, elbow: 50.0, wrist: 0.0, hand: Hand::Relaxed },
        ..Pose::default()
    }
}

/// Kneeling on the near knee.
pub fn kneel() -> Pose {
    Pose {
        lean: 8.0,
        near_leg: Leg { hip: -6.0, knee: 92.0, ankle: -40.0 },
        far_leg: Leg { hip: 80.0, knee: 84.0, ankle: 0.0 },
        near_arm: Arm { shoulder: 20.0, elbow: 30.0, wrist: 0.0, hand: Hand::Relaxed },
        far_arm: Arm { shoulder: 10.0, elbow: 40.0, wrist: 0.0, hand: Hand::Relaxed },
        ..Pose::default()
    }
}

/// Polishing spectacles at the chest, both hands together; `t` rubs the cloth.
pub fn polish(t: f32) -> Pose {
    let rub = (t * 6.0).sin() * 6.0;
    Pose {
        lean: 4.0,
        head: 16.0,
        look: -0.6,
        near_arm: Arm { shoulder: 14.0 + rub * 0.25, elbow: 122.0 + rub, wrist: -20.0, hand: Hand::Grip },
        far_arm: Arm { shoulder: 10.0, elbow: 128.0, wrist: -16.0, hand: Hand::Grip },
        near_leg: Leg { hip: 3.0, knee: 2.0, ankle: 0.0 },
        far_leg: Leg { hip: -3.0, knee: 1.0, ankle: 0.0 },
        ..Pose::default()
    }
}

/// Writing at a desk at hip height while standing; `t` moves the pen hand.
pub fn write(t: f32) -> Pose {
    let stroke = (t * 5.0).sin() * 3.0;
    Pose {
        lean: 22.0,
        head: 22.0,
        look: -0.8,
        near_arm: Arm { shoulder: 54.0 + stroke * 0.4, elbow: 56.0 - stroke, wrist: 10.0, hand: Hand::Grip },
        far_arm: Arm { shoulder: 44.0, elbow: 50.0, wrist: 0.0, hand: Hand::Open },
        near_leg: Leg { hip: 6.0, knee: 4.0, ankle: 0.0 },
        far_leg: Leg { hip: -6.0, knee: 2.0, ankle: 0.0 },
        ..Pose::default()
    }
}
