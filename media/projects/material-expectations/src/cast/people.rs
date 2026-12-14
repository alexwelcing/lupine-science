//! The people of the story, each a build, a face and an outfit, and the one function that
//! draws any of them in any pose.
#![allow(dead_code)]

use crate::cast::face::{self, Beard, Expression, Face, Hair, Hat};
use crate::cast::rig::{self, Build, Pose};
use crate::cast::wear::{self, Coat, Outfit};
use crate::style::*;
use fframes::{Svgr, svgr};

#[derive(Debug, Clone, Copy)]
pub struct Character {
    pub name: &'static str,
    pub build: Build,
    pub face: Face,
    pub outfit: Outfit,
    /// Scuffed, mended boots.
    pub worn: bool,
}

/// Where to put a character on the plate.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    /// The point between the feet on the ground (or the hip, for a hip-anchored pose).
    pub x: f32,
    pub y: f32,
    /// Plate pixels per body unit; an adult is about 180 units tall.
    pub scale: f32,
    /// Faces left when true.
    pub flip: bool,
}

impl Place {
    pub fn new(x: f32, y: f32, scale: f32) -> Self {
        Self { x, y, scale, flip: false }
    }

    pub fn flip(mut self, flip: bool) -> Self {
        self.flip = flip;
        self
    }

    /// A point in figure coordinates, on the plate.
    pub fn to_plate(&self, p: (f32, f32)) -> (f32, f32) {
        let sx = if self.flip { -self.scale } else { self.scale };
        (self.x + p.0 * sx, self.y + p.1 * self.scale)
    }

    /// A plate point, in figure coordinates (for `reach`).
    pub fn to_figure(&self, p: (f32, f32)) -> (f32, f32) {
        let sx = if self.flip { -self.scale } else { self.scale };
        ((p.0 - self.x) / sx, (p.1 - self.y) / self.scale)
    }
}

impl Character {
    /// Draws the character at `at` in `pose`. `t` drives hair, cloth and small life.
    pub fn draw(&self, at: Place, pose: &Pose, t: f32) -> Svgr<'static> {
        let b = &self.build;
        let o = &self.outfit;
        let j = rig::solve(b, pose);
        let skin = self.face.skin;
        let far_shoulder = (j.shoulder.0 - 3.0 * b.limb, j.shoulder.1 + 1.0);
        let far_arm = svgr!(<g transform={format!("translate({} {})", n(far_shoulder.0), n(far_shoulder.1))}>
            {wear::arm(b, o, &pose.far_arm, skin, true)}
        </g>);
        let near_arm = svgr!(<g transform={format!("translate({} {})", n(j.shoulder.0), n(j.shoulder.1))}>
            {wear::arm(b, o, &pose.near_arm, skin, false)}
        </g>);
        let legs = if o.skirted() {
            // only the boots show under a skirt; draw the legs anyway for the walk's feet
            svgr!(<g>
                <g transform={format!("translate({} {})", n(j.hip.0 - 2.0), n(j.hip.1))}>{wear::leg(b, o, &pose.far_leg, true, self.worn)}</g>
                <g transform={format!("translate({} {})", n(j.hip.0 + 1.0), n(j.hip.1))}>{wear::leg(b, o, &pose.near_leg, false, self.worn)}</g>
            </g>)
        } else {
            svgr!(<g>
                <g transform={format!("translate({} {})", n(j.hip.0 - 2.0), n(j.hip.1))}>{wear::leg(b, o, &pose.far_leg, true, self.worn)}</g>
                <g transform={format!("translate({} {})", n(j.hip.0 + 1.0), n(j.hip.1))}>{wear::leg(b, o, &pose.near_leg, false, self.worn)}</g>
            </g>)
        };
        let torso_t = format!("translate({} {}) rotate({})", n(j.hip.0), n(j.hip.1), n(pose.lean));
        let head_angle = pose.lean * 0.55 + pose.head;
        let expr = Expression { blink: pose.blink, mouth: pose.mouth, brow: pose.brow, look: pose.look, smile: pose.smile };
        let head = face::draw(&self.face, &expr, b.head / 31.0, t);
        let sx = if at.flip { -at.scale } else { at.scale };
        svgr!(<g transform={format!("translate({} {}) scale({} {}) translate(0 {})", n(at.x), n(at.y), sx, at.scale, n(j.lift))}>
            {far_arm}
            {legs}
            <g transform={torso_t.clone()}>{wear::torso(b, o, pose.breath)}</g>
            {wear::skirt(b, o, &j, pose.lean)}
            <g transform={format!("translate({} {}) rotate({})", n(j.neck.0), n(j.neck.1), n(head_angle))}>{head}</g>
            <g transform={torso_t}>{wear::neckwear(b, o)}</g>
            {near_arm}
        </g>)
    }

    /// A wrist position on the plate, for things held in the hand.
    pub fn hand_at(&self, at: Place, pose: &Pose, near: bool) -> (f32, f32) {
        at.to_plate(rig::hand_point(&self.build, pose, near))
    }

    /// The arm angles that put a hand on a plate point.
    pub fn reach(&self, at: Place, pose: &Pose, near: bool, plate_point: (f32, f32)) -> rig::Arm {
        rig::reach(&self.build, pose, near, at.to_figure(plate_point))
    }

    /// Height of the figure in plate pixels at `scale`.
    pub fn height(&self, scale: f32) -> f32 {
        self.build.height() * scale
    }
}

const SKIN_PALE: &str = "#ecc9a8";
const SKIN_FAIR: &str = "#efd1b3";
const SKIN_RUDDY: &str = "#e6b48f";
const SKIN_SALLOW: &str = "#e2c79c";

/// Mr. Ambrose Thrum, Assayer of Predicted Matter: old, stooped, kind, spectacled.
pub const THRUM: Character = Character {
    name: "Mr. Thrum",
    build: Build { thigh: 43.0, shin: 41.0, torso: 55.0, chest: 29.0, belly: 3.0, limb: 0.95, stoop: 0.55, ..Build::MAN },
    face: Face {
        skin: SKIN_PALE,
        shade: "#c19473",
        lip: "#a8645c",
        iris: "#5d7b8a",
        nose: 0.75,
        hook: 0.75,
        chin: 0.15,
        brow_ridge: 0.7,
        forehead: -0.1,
        lips: 0.2,
        age: 0.95,
        child: 0.0,
        hair: Hair::Fringe,
        hair_color: "#ebe7df",
        hair_shade: "#a8a299",
        beard: Beard::Whiskers,
        brows: 0.95,
        brow_color: "#e2ddd3",
        hat: Hat::None,
        hat_color: "#2a2622",
        hat_band: "#1a1714",
        spectacles: true,
        soot: 0.0,
        freckles: 0.0,
    },
    outfit: Outfit {
        coat: Coat::Frock,
        coat_color: "#46503f",
        waistcoat: "#8f6d2e",
        shirt: "#ede4cf",
        neck: "#7c2b25",
        trousers: "#5b564c",
        boots: "#30271f",
        buttons: "#2b2018",
        extra: "#000000",
        skirt: "#000000",
        patches: false,
        chain: true,
        mittens: Some("#6e5b47"),
        flower: None,
    },
    worn: true,
};

/// Tally at ten: an outgrown coat, a flat cap, a red scarf and soot.
pub const TALLY_BOY: Character = Character {
    name: "Tally, ten",
    build: Build::CHILD,
    face: Face {
        skin: SKIN_FAIR,
        shade: "#c99d7d",
        lip: "#c27c70",
        iris: "#5a4530",
        nose: -0.3,
        hook: 0.0,
        chin: -0.1,
        brow_ridge: 0.0,
        forehead: 0.3,
        lips: 0.5,
        age: 0.0,
        child: 0.85,
        hair: Hair::Tousled,
        hair_color: "#5d3c22",
        hair_shade: "#36230f",
        beard: Beard::None,
        brows: 0.3,
        brow_color: "#4a311c",
        hat: Hat::Cap,
        hat_color: "#6f6a5c",
        hat_band: "#4d493f",
        spectacles: false,
        soot: 0.65,
        freckles: 0.25,
    },
    outfit: Outfit {
        coat: Coat::Outgrown,
        coat_color: "#6c5b45",
        waistcoat: "#000000",
        shirt: "#d9cdb3",
        neck: "#9c3b2a",
        trousers: "#4f4a40",
        boots: "#3b2d22",
        buttons: "#8b7b5b",
        extra: "#000000",
        skirt: "#000000",
        patches: true,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: true,
};

/// Tally at seventeen: shirtsleeves, waistcoat, the leather apron of the shop.
pub const TALLY_YOUTH: Character = Character {
    name: "Tally, seventeen",
    build: Build { thigh: 44.0, shin: 42.0, torso: 54.0, chest: 25.0, limb: 0.9, head: 30.0, ..Build::MAN },
    face: Face {
        skin: SKIN_PALE,
        shade: "#c49876",
        lip: "#b8726a",
        iris: "#5a4530",
        nose: -0.05,
        hook: 0.0,
        chin: 0.15,
        brow_ridge: 0.2,
        forehead: 0.1,
        lips: 0.45,
        age: 0.05,
        child: 0.15,
        hair: Hair::Short,
        hair_color: "#5d3c22",
        hair_shade: "#36230f",
        beard: Beard::None,
        brows: 0.4,
        brow_color: "#4a311c",
        hat: Hat::None,
        hat_color: "#6f6a5c",
        hat_band: "#4d493f",
        spectacles: false,
        soot: 0.0,
        freckles: 0.1,
    },
    outfit: Outfit {
        coat: Coat::Waistcoat,
        coat_color: "#6c5b45",
        waistcoat: "#5f4731",
        shirt: "#e9e0cb",
        neck: "#3e5c7c",
        trousers: "#4b4740",
        boots: "#3b2d22",
        buttons: "#c8ae78",
        extra: "#8b5b33",
        skirt: "#000000",
        patches: false,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: true,
};

/// Thallium Fenn grown: Mr. Thrum's spectacles and watch, a green cravat.
pub const TALLY_MAN: Character = Character {
    name: "Thallium Fenn",
    build: Build { stoop: 0.08, chest: 28.0, ..Build::MAN },
    face: Face {
        skin: SKIN_PALE,
        shade: "#c19473",
        lip: "#ac685f",
        iris: "#5a4530",
        nose: 0.15,
        hook: 0.1,
        chin: 0.25,
        brow_ridge: 0.4,
        forehead: 0.0,
        lips: 0.35,
        age: 0.45,
        child: 0.0,
        hair: Hair::Short,
        hair_color: "#6e5d4c",
        hair_shade: "#4a3c30",
        beard: Beard::Short,
        brows: 0.5,
        brow_color: "#5a4a3a",
        hat: Hat::None,
        hat_color: "#2a2622",
        hat_band: "#1a1714",
        spectacles: true,
        soot: 0.0,
        freckles: 0.0,
    },
    outfit: Outfit {
        coat: Coat::Frock,
        coat_color: "#2f3e56",
        waistcoat: "#8f6d2e",
        shirt: "#ede4cf",
        neck: "#3d7a3a",
        trousers: "#4a4640",
        boots: "#2e2620",
        buttons: "#c9a14a",
        extra: "#000000",
        skirt: "#000000",
        patches: false,
        chain: true,
        mittens: None,
        flower: None,
    },
    worn: false,
};

/// Selenium Brack at ten, named for the moon: a moon-grey shawl, a plait, freckles.
pub const SELENIUM_GIRL: Character = Character {
    name: "Selenium, ten",
    build: Build { thigh: 28.0, shin: 28.0, torso: 37.0, head: 26.5, limb: 0.68, chest: 18.0, ..Build::CHILD },
    face: Face {
        skin: SKIN_FAIR,
        shade: "#c99d7d",
        lip: "#c47a74",
        iris: "#3e526e",
        nose: -0.55,
        hook: 0.0,
        chin: -0.1,
        brow_ridge: 0.0,
        forehead: 0.4,
        lips: 0.6,
        age: 0.0,
        child: 0.9,
        hair: Hair::Plait,
        hair_color: "#2b2321",
        hair_shade: "#120e0d",
        beard: Beard::None,
        brows: 0.25,
        brow_color: "#2b2321",
        hat: Hat::Shawl,
        hat_color: "#7f8fa3",
        hat_band: "#5b6a7e",
        spectacles: false,
        soot: 0.4,
        freckles: 0.6,
    },
    outfit: Outfit {
        coat: Coat::Dress,
        coat_color: "#8b5b5b",
        waistcoat: "#7f8fa3",
        shirt: "#ddd2bc",
        neck: "#7f8fa3",
        trousers: "#3a3530",
        boots: "#3b2d22",
        buttons: "#4a3a2a",
        extra: "#cfc6b0",
        skirt: "#7b4e4e",
        patches: true,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: true,
};

/// Selenium at seventeen.
pub const SELENIUM_YOUNG: Character = Character {
    name: "Selenium, seventeen",
    build: Build { thigh: 40.0, shin: 38.0, torso: 49.0, head: 28.5, limb: 0.84, ..Build::WOMAN },
    face: Face {
        skin: SKIN_FAIR,
        shade: "#c99d7d",
        lip: "#c47a74",
        iris: "#3e526e",
        nose: -0.35,
        hook: 0.0,
        chin: 0.0,
        brow_ridge: 0.0,
        forehead: 0.2,
        lips: 0.6,
        age: 0.0,
        child: 0.2,
        hair: Hair::Bun,
        hair_color: "#2b2321",
        hair_shade: "#120e0d",
        beard: Beard::None,
        brows: 0.3,
        brow_color: "#2b2321",
        hat: Hat::None,
        hat_color: "#7f8fa3",
        hat_band: "#5b6a7e",
        spectacles: false,
        soot: 0.0,
        freckles: 0.4,
    },
    outfit: Outfit {
        coat: Coat::Dress,
        coat_color: "#4f5f7b",
        waistcoat: "#9ba7b7",
        shirt: "#e4dccb",
        neck: "#9ba7b7",
        trousers: "#2e2a2a",
        boots: "#2e2620",
        buttons: "#4a3a2a",
        extra: "#d9d0bc",
        skirt: "#3f4a5f",
        patches: false,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: false,
};

/// Selenium grown, a builder of sea walls.
pub const SELENIUM_GROWN: Character = Character {
    name: "Selenium Fenn",
    build: Build::WOMAN,
    face: Face {
        skin: SKIN_FAIR,
        shade: "#c49779",
        lip: "#b8706a",
        iris: "#3e526e",
        nose: -0.2,
        hook: 0.0,
        chin: 0.1,
        brow_ridge: 0.1,
        forehead: 0.1,
        lips: 0.5,
        age: 0.35,
        child: 0.0,
        hair: Hair::Bun,
        hair_color: "#4b433d",
        hair_shade: "#2a2420",
        beard: Beard::None,
        brows: 0.35,
        brow_color: "#3a322c",
        hat: Hat::None,
        hat_color: "#2a2622",
        hat_band: "#1a1714",
        spectacles: false,
        soot: 0.0,
        freckles: 0.25,
    },
    outfit: Outfit {
        coat: Coat::LongCoat,
        coat_color: "#2d3f5b",
        waistcoat: "#000000",
        shirt: "#e4dccb",
        neck: "#bac4d0",
        trousers: "#2e2a2a",
        boots: "#2e2620",
        buttons: "#c9b07a",
        extra: "#000000",
        skirt: "#3b3a46",
        patches: false,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: false,
};

/// Mr. Quillon Glister: tall, sallow, waxed, in a coat the colour of ambition.
pub const GLISTER: Character = Character {
    name: "Mr. Glister",
    build: Build { thigh: 48.0, shin: 46.0, torso: 58.0, chest: 24.0, limb: 0.86, head: 30.0, ..Build::MAN },
    face: Face {
        skin: SKIN_SALLOW,
        shade: "#b4925f",
        lip: "#94564c",
        iris: "#231f1c",
        nose: 0.95,
        hook: 0.25,
        chin: 0.85,
        brow_ridge: 0.7,
        forehead: -0.6,
        lips: 0.1,
        age: 0.35,
        child: 0.0,
        hair: Hair::Slick,
        hair_color: "#1b1715",
        hair_shade: "#000000",
        beard: Beard::Imperial,
        brows: 0.55,
        brow_color: "#1b1715",
        hat: Hat::Top,
        hat_color: "#171312",
        hat_band: "#c9a14a",
        spectacles: false,
        soot: 0.0,
        freckles: 0.0,
    },
    outfit: Outfit {
        coat: Coat::Tails,
        coat_color: "#c99a2e",
        waistcoat: "#5b2a6f",
        shirt: "#f4efe2",
        neck: "#f4efe2",
        trousers: "#2a2231",
        boots: "#151111",
        buttons: "#e8c25a",
        extra: "#000000",
        skirt: "#000000",
        patches: false,
        chain: true,
        mittens: None,
        flower: Some("#b8262a"),
    },
    worn: false,
};

/// The night porter of the Intake: greatcoat, bowler, grey mutton chops.
pub const PORTER: Character = Character {
    name: "the night porter",
    build: Build { belly: 6.0, chest: 31.0, limb: 1.05, ..Build::MAN },
    face: Face {
        skin: SKIN_RUDDY,
        shade: "#bd8a68",
        lip: "#a5584e",
        iris: "#4a4030",
        nose: 0.35,
        hook: -0.3,
        chin: -0.3,
        brow_ridge: 0.5,
        forehead: 0.0,
        lips: 0.4,
        age: 0.6,
        child: 0.0,
        hair: Hair::Short,
        hair_color: "#8b8172",
        hair_shade: "#5a5248",
        beard: Beard::Chops,
        brows: 0.75,
        brow_color: "#7a7062",
        hat: Hat::Bowler,
        hat_color: "#2b2622",
        hat_band: "#141110",
        spectacles: false,
        soot: 0.0,
        freckles: 0.0,
    },
    outfit: Outfit {
        coat: Coat::Great,
        coat_color: "#2d3746",
        waistcoat: "#5a4a32",
        shirt: "#e2d9c4",
        neck: "#7b6b51",
        trousers: "#3a3630",
        boots: "#2a221c",
        buttons: "#c9a14a",
        extra: "#000000",
        skirt: "#000000",
        patches: false,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: true,
};

/// The overseer of the Heap.
pub const OVERSEER: Character = Character {
    name: "the overseer",
    build: Build { belly: 7.0, chest: 30.0, ..Build::MAN },
    face: Face {
        skin: SKIN_RUDDY,
        nose: 0.6,
        hook: 0.5,
        chin: -0.5,
        age: 0.5,
        lips: 0.1,
        brows: 0.8,
        brow_color: "#3a2a1c",
        hair: Hair::Short,
        beard: Beard::Whiskers,
        hair_color: "#3a2a1c",
        hair_shade: "#1f150d",
        hat: Hat::Bowler,
        hat_color: "#3a3028",
        hat_band: "#1a1410",
        ..Face::plain()
    },
    outfit: Outfit {
        coat: Coat::Jacket,
        coat_color: "#5b4a38",
        waistcoat: "#7a3a2a",
        shirt: "#d9cdb3",
        neck: "#2a2420",
        trousers: "#4a4438",
        boots: "#2a221c",
        buttons: "#8a7a5a",
        extra: "#000000",
        skirt: "#000000",
        patches: false,
        chain: true,
        mittens: None,
        flower: None,
    },
    worn: true,
};

/// The cook at the soup pot.
pub const COOK: Character = Character {
    name: "the cook",
    build: Build { belly: 6.0, chest: 28.0, ..Build::WOMAN },
    face: Face {
        skin: SKIN_RUDDY,
        nose: 0.2,
        chin: -0.3,
        age: 0.6,
        lips: 0.4,
        hair: Hair::Bun,
        hair_color: "#7a6a58",
        hair_shade: "#4a3e32",
        hat: Hat::Bonnet,
        hat_color: "#e2d9c4",
        hat_band: "#9a8a6a",
        ..Face::plain()
    },
    outfit: Outfit {
        coat: Coat::Dress,
        coat_color: "#5a4a3e",
        waistcoat: "#6b5a46",
        shirt: "#d9cdb3",
        neck: "#6b5a46",
        trousers: "#2e2a2a",
        boots: "#2a221c",
        buttons: "#4a3a2a",
        extra: "#ddd5c2",
        skirt: "#4a3e34",
        patches: true,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: true,
};

/// The clerk at the share booth.
pub const CLERK: Character = Character {
    name: "the clerk",
    build: Build { chest: 24.0, limb: 0.9, ..Build::MAN },
    face: Face {
        nose: 0.4,
        chin: -0.4,
        age: 0.3,
        hair: Hair::Slick,
        hair_color: "#6a5238",
        hair_shade: "#3e2f20",
        spectacles: true,
        brows: 0.3,
        ..Face::plain()
    },
    outfit: Outfit {
        coat: Coat::Jacket,
        coat_color: "#3e3a4a",
        waistcoat: "#6b5a46",
        shirt: "#ede4cf",
        neck: "#2a2420",
        trousers: "#3a3630",
        boots: "#1e1a16",
        buttons: "#c9a14a",
        extra: "#000000",
        skirt: "#000000",
        patches: false,
        chain: false,
        mittens: None,
        flower: None,
    },
    worn: false,
};

/// A Londoner for a crowd, varied by `seed`.
pub fn townsperson(seed: u64) -> Character {
    let mut r = Rng::new(seed);
    let woman = r.f() < 0.45;
    let coats = ["#4a4438", "#3e4a5a", "#5a3e3a", "#4f5a44", "#6a5a44", "#2e3440", "#5d4b62", "#7a6448"];
    let skins = [SKIN_PALE, SKIN_FAIR, SKIN_RUDDY, SKIN_SALLOW, "#c99a76", "#a87656"];
    let hairs = ["#2b2321", "#5d3c22", "#8b8172", "#6e5d4c", "#a27a4a", "#1b1715"];
    let coat_color = *r.pick(&coats);
    let skin = *r.pick(&skins);
    let hair_color = *r.pick(&hairs);
    let age = r.range(0.05, 0.8);
    let face = Face {
        skin,
        shade: mix_static(skin),
        nose: r.range(-0.4, 0.8),
        hook: r.range(-0.3, 0.6),
        chin: r.range(-0.5, 0.6),
        age,
        lips: r.range(0.2, 0.6),
        brows: r.range(0.2, 0.8),
        hair: if woman { Hair::Bun } else { *r.pick(&[Hair::Short, Hair::Slick, Hair::Short]) },
        hair_color,
        hair_shade: "#1f150d",
        beard: if woman { Beard::None } else { *r.pick(&[Beard::None, Beard::Whiskers, Beard::Chops, Beard::Short, Beard::None]) },
        hat: if woman { *r.pick(&[Hat::Bonnet, Hat::None, Hat::Bonnet]) } else { *r.pick(&[Hat::Bowler, Hat::Top, Hat::Cap, Hat::Bowler]) },
        hat_color: *r.pick(&["#2b2622", "#3a3028", "#4a4036", "#1b1715"]),
        hat_band: "#141110",
        spectacles: r.f() < 0.2,
        ..Face::plain()
    };
    let build = if woman {
        Build { belly: r.range(0.0, 5.0), ..Build::WOMAN }
    } else {
        Build { belly: r.range(0.0, 8.0), chest: r.range(25.0, 31.0), ..Build::MAN }
    };
    let outfit = Outfit {
        coat: if woman { *r.pick(&[Coat::Dress, Coat::LongCoat]) } else { *r.pick(&[Coat::Jacket, Coat::Frock, Coat::Great, Coat::Jacket]) },
        coat_color,
        waistcoat: *r.pick(&["#7a3a2a", "#5f4731", "#8f6d2e", "#3e4a5a"]),
        shirt: "#e2d9c4",
        neck: *r.pick(&["#7c2b25", "#2a2420", "#3e5c7c", "#6b5a46"]),
        trousers: *r.pick(&["#3a3630", "#4b4740", "#2e2a2a"]),
        boots: "#2a221c",
        buttons: "#8a7a5a",
        extra: "#ddd5c2",
        skirt: *r.pick(&["#4a3e34", "#3f4a5f", "#5a3e3a", "#4f5a44"]),
        patches: r.f() < 0.3,
        chain: r.f() < 0.3,
        mittens: None,
        flower: None,
    };
    Character { name: "a Londoner", build, face, outfit, worn: r.f() < 0.5 }
}

/// A child of the Heap, the Intake or the shop's apprentices, varied by `seed`.
pub fn child(seed: u64) -> Character {
    let mut r = Rng::new(seed ^ 0x5eed);
    let girl = r.f() < 0.5;
    let base = if girl { SELENIUM_GIRL } else { TALLY_BOY };
    let mut c = base;
    c.name = "a child";
    c.face.skin = *r.pick(&[SKIN_PALE, SKIN_FAIR, SKIN_RUDDY, "#c99a76", "#a87656"]);
    c.face.hair_color = *r.pick(&["#2b2321", "#5d3c22", "#a27a4a", "#7a4a2a", "#1b1715"]);
    c.face.nose = r.range(-0.7, 0.1);
    c.face.chin = r.range(-0.4, 0.3);
    c.face.freckles = r.range(0.0, 0.6);
    c.face.soot = r.range(0.0, 0.7);
    c.face.hat = if girl { *r.pick(&[Hat::Shawl, Hat::None]) } else { *r.pick(&[Hat::Cap, Hat::None, Hat::Cap]) };
    c.face.hat_color = *r.pick(&["#6f6a5c", "#7f8fa3", "#8a6a4a", "#5a5a6a"]);
    c.face.hair = if girl { Hair::Plait } else { *r.pick(&[Hair::Tousled, Hair::Short]) };
    c.outfit.coat_color = *r.pick(&["#6c5b45", "#5a5a4a", "#7a5a44", "#4f5a5f", "#8b5b5b"]);
    c.outfit.skirt = *r.pick(&["#7b4e4e", "#5a5a6a", "#6a5a3e"]);
    c.outfit.neck = *r.pick(&["#9c3b2a", "#3e5c7c", "#6b6a3a", "#7f8fa3"]);
    let k = r.range(0.92, 1.06);
    c.build.thigh *= k;
    c.build.shin *= k;
    c.build.torso *= k;
    c
}

/// A skin's shadow tone, for generated people.
fn mix_static(skin: &str) -> &'static str {
    match skin {
        SKIN_PALE => "#c19473",
        SKIN_FAIR => "#c99d7d",
        SKIN_RUDDY => "#bd8a68",
        SKIN_SALLOW => "#b4925f",
        "#c99a76" => "#a07150",
        _ => "#80553a",
    }
}

/// A cane with a gold knob, held in a gripping hand at `hand` (plate point).
pub fn cane(hand: (f32, f32), ground_y: f32, scale: f32, lean: f32) -> Svgr<'static> {
    let (x, y) = hand;
    let len = (ground_y - y).max(10.0);
    let foot = (x + lean * len, ground_y);
    svgr!(<g>
        <path d={format!("M{} {} L{} {}", n(x), n(y - 2.0 * scale), n(foot.0), n(foot.1))} stroke="#1a1412" stroke-width={2.2 * scale} stroke-linecap="round" />
        <circle cx={x} cy={y - 3.2 * scale} r={2.4 * scale} fill={GOLD} stroke={INK} stroke-width={0.6 * scale} />
        <circle cx={x - 0.7 * scale} cy={y - 3.9 * scale} r={0.8 * scale} fill="#fff2c4" />
    </g>)
}

/// The model sheet: the cast in a line and a few poses, for checking the designs.
pub fn model_sheet(t: f32) -> Svgr<'static> {
    let cast = [
        (TALLY_BOY, 2.3),
        (SELENIUM_GIRL, 2.3),
        (TALLY_YOUTH, 2.3),
        (SELENIUM_YOUNG, 2.3),
        (THRUM, 2.3),
        (GLISTER, 2.3),
        (TALLY_MAN, 2.3),
        (SELENIUM_GROWN, 2.3),
        (PORTER, 2.3),
    ];
    let mut figs = Vec::new();
    for (i, (c, s)) in cast.iter().enumerate() {
        let x = 95.0 + i as f32 * 178.0;
        let pose = rig::alive(rig::stand(), t, i as u32 + 1);
        figs.push(c.draw(Place::new(x, 520.0, *s), &pose, t));
        figs.push(svgr!(<text x={x} y="560" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="19" fill={INK}>{c.name}</text>));
    }
    // poses: a walk, a sitting assayer, a reach, a singing girl
    let walk = THRUM.draw(Place::new(150.0, 770.0, 1.0), &rig::walk(t * 3.0, 1.0), t);
    let mut sit = rig::sit();
    sit.head = 12.0;
    let seat = Place::new(420.0, 700.0, 1.0);
    sit.near_arm = TALLY_YOUTH.reach(seat, &sit, true, (500.0, 690.0));
    let sitting = TALLY_YOUTH.draw(seat, &rig::alive(sit, t, 3), t);
    let mut point = rig::stand();
    point.near_arm = rig::Arm { shoulder: 80.0, elbow: 8.0, wrist: 0.0, hand: rig::Hand::Point };
    point.mouth = 0.4 + 0.4 * (t * 9.0).sin().abs();
    point.brow = 0.6;
    let gl = Place::new(700.0, 770.0, 1.0);
    let glister = GLISTER.draw(gl, &point, t);
    let mut sing = rig::stand();
    sing.head = -18.0;
    sing.mouth = 0.6;
    sing.blink = 0.7;
    let girl = SELENIUM_GIRL.draw(Place::new(900.0, 770.0, 1.4).flip(true), &sing, t);
    let mut grip = rig::stand();
    grip.near_arm = rig::Arm { shoulder: 20.0, elbow: 10.0, wrist: 0.0, hand: rig::Hand::Grip };
    let porter_at = Place::new(1100.0, 770.0, 1.0);
    let lantern_hand = PORTER.hand_at(porter_at, &grip, true);
    let porter = PORTER.draw(porter_at, &grip, t);
    let crouch = TALLY_BOY.draw(Place::new(1260.0, 770.0, 1.0), &rig::alive(rig::crouch(), t, 5), t);
    let kneel = SELENIUM_GIRL.draw(Place::new(1360.0, 770.0, 1.0), &rig::alive(rig::kneel(), t, 6), t);
    let polish = THRUM.draw(Place::new(1460.0, 770.0, 1.0), &rig::alive(rig::polish(t), t, 7), t);
    let write = TALLY_YOUTH.draw(Place::new(1560.0, 770.0, 1.0), &rig::alive(rig::write(t), t, 8), t);
    svgr!(<g>
        <rect x="0" y="0" width="1620" height="792" fill="#e9dcc0" />
        {figs}
        <line x1="0" y1="770" x2="1620" y2="770" stroke={INK} stroke-width="1" />
        {crouch}
        {kneel}
        {polish}
        {write}
        {walk}
        <rect x="380" y="700" width="90" height="70" fill="#6b4a2e" stroke={INK} />
        {sitting}
        {glister}
        {girl}
        {porter}
        <circle cx={lantern_hand.0} cy={lantern_hand.1} r="4" fill="#ff0000" />
    </g>)
}

/// Heads of the cast at a large size, for checking the faces.
pub fn face_sheet(t: f32) -> Svgr<'static> {
    let cast = [TALLY_BOY, SELENIUM_GIRL, TALLY_YOUTH, SELENIUM_YOUNG, THRUM, GLISTER, TALLY_MAN, SELENIUM_GROWN, PORTER, OVERSEER];
    let mut heads = Vec::new();
    for (i, c) in cast.iter().enumerate() {
        let (col, row) = (i % 5, i / 5);
        let x = 170.0 + col as f32 * 320.0;
        let y = 330.0 + row as f32 * 390.0;
        let mut e = Expression::default();
        if i == 5 {
            e.smile = 0.6;
        }
        heads.push(svgr!(<g transform={format!("translate({x} {y})")}>{face::draw(&c.face, &e, 7.0, t)}</g>));
        heads.push(svgr!(<text x={x} y={y + 40.0} text-anchor="middle" font-family={SERIF} font-style="italic" font-size="20" fill={INK}>{c.name}</text>));
    }
    svgr!(<g>
        <rect x="0" y="0" width="1620" height="792" fill="#e9dcc0" />
        {heads}
    </g>)
}
