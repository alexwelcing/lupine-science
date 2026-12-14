//! Heads in profile, facing right, drawn from a few measurements of a face: nose, chin,
//! brow, lips, age, childhood. The neck's base is at (0, 0); the crown is at about y = -37
//! at design size, which `draw` scales to the build's head height.
#![allow(dead_code)]

use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hair {
    None,
    /// A boy's uncut mop.
    Tousled,
    /// Short and neat, parted.
    Short,
    /// Bald on top, a white fringe round the back and sides.
    Fringe,
    /// Oiled flat with a hard parting.
    Slick,
    /// Swept back to a bun.
    Bun,
    /// A girl's hair pulled back in a plait.
    Plait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beard {
    None,
    /// Side whiskers down to the jaw.
    Whiskers,
    /// Mutton chops that meet a moustache.
    Chops,
    /// A waxed moustache and a pointed beard.
    Imperial,
    /// A short, close beard.
    Short,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hat {
    None,
    /// A flat cloth cap with a short peak.
    Cap,
    Top,
    Bowler,
    /// A night cap with a tassel.
    Night,
    /// A shawl over the head, knotted under the chin.
    Shawl,
    Bonnet,
}

#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub skin: &'static str,
    pub shade: &'static str,
    pub lip: &'static str,
    pub iris: &'static str,
    /// -1 snub .. 1 long.
    pub nose: f32,
    /// 0 straight .. 1 hooked.
    pub hook: f32,
    /// -1 receding .. 1 jutting.
    pub chin: f32,
    pub brow_ridge: f32,
    /// -1 sloping .. 1 high and round.
    pub forehead: f32,
    pub lips: f32,
    /// 0 smooth .. 1 old.
    pub age: f32,
    /// 0 adult .. 1 a young child.
    pub child: f32,
    pub hair: Hair,
    pub hair_color: &'static str,
    pub hair_shade: &'static str,
    pub beard: Beard,
    /// Eyebrow weight, 0 fine .. 1 bushy.
    pub brows: f32,
    pub brow_color: &'static str,
    pub hat: Hat,
    pub hat_color: &'static str,
    pub hat_band: &'static str,
    pub spectacles: bool,
    /// Soot smudges, 0 .. 1.
    pub soot: f32,
    pub freckles: f32,
}

impl Face {
    pub const fn plain() -> Face {
        Face {
            skin: "#e9c7a6",
            shade: "#c49a78",
            lip: "#b8706a",
            iris: "#4b3a2a",
            nose: 0.0,
            hook: 0.0,
            chin: 0.0,
            brow_ridge: 0.3,
            forehead: 0.0,
            lips: 0.4,
            age: 0.2,
            child: 0.0,
            hair: Hair::Short,
            hair_color: "#4a3626",
            hair_shade: "#2c1f15",
            beard: Beard::None,
            brows: 0.4,
            brow_color: "#3a2a1c",
            hat: Hat::None,
            hat_color: "#2a2622",
            hat_band: "#1a1714",
            spectacles: false,
            soot: 0.0,
            freckles: 0.0,
        }
    }
}

/// What moves in a face.
#[derive(Debug, Clone, Copy, Default)]
pub struct Expression {
    pub blink: f32,
    pub mouth: f32,
    pub brow: f32,
    pub look: f32,
    pub smile: f32,
}

type P = (f32, f32);

struct Geometry {
    outline: String,
    eye: P,
    eye_scale: f32,
    ear: P,
    nose_tip: P,
    nose_base: P,
    subnasale: P,
    upper_lip: P,
    corner: P,
    lower_lip: P,
    chin: P,
    chin_bottom: P,
    jaw: P,
    brow: P,
    forehead: P,
    crown: P,
    occiput: P,
    nape: P,
}

fn geometry(f: &Face, e: &Expression) -> Geometry {
    let c = f.child;
    let nose = f.nose * (1.0 - 0.5 * c) - 0.9 * c;
    let m = e.mouth.clamp(0.0, 1.0);
    let fh = f.forehead + 1.6 * c;
    let sag = f.age * 0.9;
    let nape = (-6.0, -10.5);
    let occiput = (-11.2 - 0.6 * c, -20.5 - 0.5 * c);
    let back = (-8.8 - 0.4 * c, -31.5 - 0.6 * c);
    let crown = (0.4, -37.2 - 0.6 * c);
    let front_crown = (8.0 + 0.4 * c, -34.4 - 0.4 * c);
    let forehead = (11.2 + 0.6 * fh, -27.4);
    let brow = (12.5 + 0.9 * f.brow_ridge * (1.0 - c), -22.6);
    let sellion = (11.7 + 0.2 * c, -20.7 + 0.4 * c);
    let nose_tip = (16.0 + 2.2 * nose, -15.3 - 0.4 * f.hook + 0.5 * sag + 0.4 * c);
    let nose_base = (13.6 + 0.9 * nose, -13.5 + 0.3 * sag);
    let subnasale = (12.0, -13.0);
    let upper_lip = (12.7 + 0.5 * f.lips - 0.2 * sag, -11.8);
    let corner = (11.8 - 0.2 * sag, -10.95 + 0.25 * m);
    let lower_lip = (12.4 + 0.5 * f.lips - 0.3 * sag, -10.0 + 1.6 * m);
    let mental = (11.2 - 0.2 * c, -8.9 + 1.6 * m);
    let chin = (12.1 + 0.9 * f.chin - 0.5 * c, -7.0 + 1.5 * m);
    let chin_bottom = (10.2 + 0.7 * f.chin - 0.4 * c, -4.8 + 1.3 * m + 0.4 * sag);
    let jaw = (5.6, -3.6 + 0.9 * sag);
    let neck_front = (5.2, 0.6);
    let neck_back = (-5.2, 0.6);
    let pts = [
        neck_back,
        nape,
        occiput,
        back,
        crown,
        front_crown,
        forehead,
        brow,
        sellion,
        (sellion.0 + 0.35 * (nose_tip.0 - sellion.0), sellion.1 + 0.42 * (nose_tip.1 - sellion.1) - 0.2 * f.hook),
        nose_tip,
        nose_base,
        subnasale,
        upper_lip,
        corner,
        lower_lip,
        mental,
        chin,
        chin_bottom,
        jaw,
        neck_front,
    ];
    let mut outline = format!("M{} {}", n(pts[0].0), n(pts[0].1));
    let count = pts.len();
    let p = |i: isize| pts[i.clamp(0, count as isize - 1) as usize];
    for i in 0..(count as isize - 1) {
        let (p0, p1, p2, p3) = (p(i - 1), p(i), p(i + 1), p(i + 2));
        // a tighter spline (1/8) keeps the nose and lips crisp
        let k = if (9..=16).contains(&i) { 8.0 } else { 6.0 };
        let c1 = (p1.0 + (p2.0 - p0.0) / k, p1.1 + (p2.1 - p0.1) / k);
        let c2 = (p2.0 - (p3.0 - p1.0) / k, p2.1 - (p3.1 - p1.1) / k);
        let _ = write!(outline, " C{} {} {} {} {} {}", n(c1.0), n(c1.1), n(c2.0), n(c2.1), n(p2.0), n(p2.1));
    }
    outline.push_str(" Z");
    Geometry {
        outline,
        eye: (8.7 - 0.2 * c, -19.6 - 0.2 * c),
        eye_scale: 1.0 + 0.35 * c,
        ear: (-0.8, -18.2),
        nose_tip,
        nose_base,
        subnasale,
        upper_lip,
        corner,
        lower_lip,
        chin,
        chin_bottom,
        jaw,
        brow,
        forehead,
        crown,
        occiput,
        nape,
    }
}

fn eye(f: &Face, e: &Expression, g: &Geometry) -> Svgr<'static> {
    // In profile the eye is a wedge opening toward the front: the lids meet at the back
    // corner, the iris shows as a sliver at the front behind the cornea's bulge.
    let (ex, ey) = g.eye;
    let s = g.eye_scale;
    let back = (ex - 1.9 * s, ey - 0.2 * s);
    let front_top = (ex + 1.5 * s, ey - 0.9 * s);
    let front_bottom = (ex + 1.25 * s, ey + 0.75 * s);
    let open = (1.0 - e.blink).clamp(0.0, 1.0);
    let crease = format!(
        "M{} {} Q{} {} {} {}",
        n(back.0 + 0.4), n(back.1 - 1.1 * s), n(ex + 0.2), n(ey - 2.5 * s), n(front_top.0 - 0.2), n(front_top.1 - 1.0 * s)
    );
    if open < 0.3 {
        let lid = format!("M{} {} Q{} {} {} {}", n(back.0), n(back.1), n(ex + 0.2), n(ey + 0.8 * s), n(front_bottom.0 + 0.2), n(front_bottom.1 - 0.3));
        return svgr!(<g>
            <path d={lid} fill="none" stroke={INK} stroke-width={0.5 * s} stroke-linecap="round" />
            <path d={format!("M{} {} l-0.6 0.7 M{} {} l-0.2 0.9", n(back.0 + 0.6), n(back.1 + 0.4), n(back.0 + 1.4), n(back.1 + 0.6))} stroke={INK} stroke-width="0.3" />
            <path d={crease} fill="none" stroke={f.shade} stroke-width="0.32" />
        </g>);
    }
    let top = (ex + 0.2, ey - 1.55 * s * open);
    let white = format!(
        "M{} {} Q{} {} {} {} Q{} {} {} {} Q{} {} {} {} Z",
        n(back.0), n(back.1), n(top.0 - 0.3), n(top.1 - 0.2), n(front_top.0), n(front_top.1 + (1.0 - open) * 0.8 * s),
        n(front_top.0 + 0.55 * s), n(ey), n(front_bottom.0), n(front_bottom.1),
        n(ex - 0.2), n(ey + 1.1 * s), n(back.0), n(back.1)
    );
    let ix = ex + 0.85 * s;
    let iy = ey - 0.05 * s - 0.3 * e.look;
    let iris = format!(
        "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
        n(ix - 0.45 * s), n(iy - 1.05 * s * open.max(0.6)), n(ix + 1.15 * s), n(iy - 0.6 * s), n(ix + 0.55 * s), n(iy + 0.95 * s),
        n(ix - 0.75 * s), n(iy), n(ix - 0.45 * s), n(iy - 1.05 * s * open.max(0.6))
    );
    let lid = format!(
        "M{} {} Q{} {} {} {}",
        n(back.0 - 0.2), n(back.1 + 0.1), n(top.0 - 0.3), n(top.1 - 0.3), n(front_top.0 + 0.2), n(front_top.1 + (1.0 - open) * 0.8 * s)
    );
    let lower = format!("M{} {} Q{} {} {} {}", n(back.0 + 0.5), n(back.1 + 0.4), n(ex - 0.1), n(ey + 1.25 * s), n(front_bottom.0 - 0.1), n(front_bottom.1 + 0.1));
    svgr!(<g>
        <path d={white} fill="#f1eadf" />
        <path d={iris} fill={f.iris} />
        <circle cx={ix + 0.1 * s} cy={iy} r={0.42 * s} fill="#120d09" />
        <circle cx={ix + 0.45 * s} cy={iy - 0.45 * s} r={0.2 * s} fill="#ffffff" />
        <path d={lid} fill="none" stroke={INK} stroke-width={0.62 * s} stroke-linecap="round" />
        <path d={format!("M{} {} l-1.0 -0.2 M{} {} l-0.8 -0.6", n(back.0 + 0.2), n(back.1 - 0.1), n(back.0 + 0.9), n(back.1 - 0.5))} stroke={INK} stroke-width="0.3" stroke-linecap="round" />
        <path d={lower} fill="none" stroke={f.shade} stroke-width="0.34" />
        <path d={crease} fill="none" stroke={f.shade} stroke-width="0.32" opacity="0.85" />
    </g>)
}

fn brow(f: &Face, e: &Expression, g: &Geometry) -> Svgr<'static> {
    let (ex, ey) = g.eye;
    let s = g.eye_scale;
    let raise = -0.8 * e.brow;
    let frown = if e.brow < 0.0 { -e.brow * 0.9 } else { 0.0 };
    let w = 0.45 + 0.9 * f.brows;
    let back = (ex - 2.3 * s, ey - 2.4 * s + raise);
    let peak = (ex - 0.2, ey - 3.5 * s + raise - 0.2 * f.brows);
    let front = (ex + 2.3 * s, ey - 2.7 * s + raise + frown);
    let d = format!(
        "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
        n(back.0), n(back.1), n(peak.0), n(peak.1 - w), n(front.0), n(front.1), n(peak.0), n(peak.1 + w * 0.2), n(back.0), n(back.1 + w * 0.6)
    );
    let tufts = if f.brows > 0.7 {
        format!("M{} {} l0.8 -1.2 M{} {} l1.1 -0.9 M{} {} l0.6 -1.3", n(peak.0 - 0.8), n(peak.1 - 0.4), n(peak.0 + 0.6), n(peak.1 - 0.5), n(front.0 - 0.6), n(front.1 - 0.6))
    } else {
        String::new()
    };
    svgr!(<g>
        <path d={d} fill={f.brow_color} />
        <path d={tufts} stroke={f.brow_color} stroke-width="0.45" stroke-linecap="round" />
    </g>)
}

fn ear(f: &Face, g: &Geometry) -> Svgr<'static> {
    let (x, y) = g.ear;
    let outer = format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {}",
        n(x + 1.6), n(y - 3.6),
        n(x - 1.8), n(y - 5.2), n(x - 3.9), n(y - 1.4), n(x - 2.7), n(y + 1.9),
        n(x - 2.1), n(y + 3.5), n(x - 0.2), n(y + 4.4), n(x + 0.9), n(y + 3.2),
        n(x + 1.5), n(y + 2.2), n(x + 1.9), n(y - 1.0), n(x + 1.6), n(y - 3.6)
    );
    let inner = format!(
        "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {}",
        n(x + 0.6), n(y - 2.4), n(x - 1.5), n(y - 3.0), n(x - 2.4), n(y - 0.6), n(x - 1.6), n(y + 1.6),
        n(x - 1.0), n(y + 2.7), n(x + 0.2), n(y + 2.6), n(x + 0.5), n(y + 1.6)
    );
    svgr!(<g>
        <path d={outer} fill={f.skin} stroke={INK} stroke-width="0.45" />
        <path d={inner} fill="none" stroke={f.shade} stroke-width="0.45" />
        <circle cx={x + 0.2} cy={y + 0.3} r="0.7" fill={f.shade} opacity="0.7" />
    </g>)
}

fn hair_back(f: &Face, g: &Geometry, t: f32) -> Svgr<'static> {
    let (fill, shade) = (f.hair_color, f.hair_shade);
    match f.hair {
        Hair::Plait => {
            // the plait hangs from the back of the head down between the shoulders
            let mut links = String::new();
            for i in 0..6 {
                let y = -14.0 + i as f32 * 3.4;
                let x = -10.5 + (t * 1.3).sin() * 0.3 * i as f32 * 0.2 - i as f32 * 0.35;
                let _ = write!(links, "M{} {} a2.3 1.9 -30 1 0 0.1 0 Z ", n(x), n(y));
            }
            svgr!(<g>
                <path d={links} fill={fill} stroke={INK} stroke-width="0.4" />
                <circle cx="-12.4" cy="7.4" r="1.3" fill="#8a3a2a" stroke={INK} stroke-width="0.3" />
            </g>)
        }
        Hair::Bun => svgr!(<g>
            <circle cx={g.occiput.0 - 0.2} cy={g.occiput.1 - 6.6} r="5.4" fill={fill} stroke={INK} stroke-width="0.5" />
            <path d={format!("M{} {} q2.6 -2 4.6 0.6 M{} {} q2.2 1.8 4.4 -0.2", n(g.occiput.0 - 4.0), n(g.occiput.1 - 7.4), n(g.occiput.0 - 4.2), n(g.occiput.1 - 5.4))} fill="none" stroke={shade} stroke-width="0.4" />
        </g>),
        _ => Svgr::default(),
    }
}

/// The hairline on the face side, shared by every style: front hairline, temple, sideburn,
/// round over and behind the ear to the nape.
fn hairline(fx: f32, fy: f32) -> Vec<P> {
    vec![
        (fx - 1.6, fy - 4.2),
        (fx - 5.6, fy - 0.2),
        (3.2, -24.0),
        (2.6, -19.6),
        (1.4, -20.6),
        (0.6, -23.0),
        (-1.6, -23.8),
        (-4.2, -21.8),
        (-5.0, -16.8),
        (-5.6, -11.4),
    ]
}

fn hair(f: &Face, g: &Geometry, t: f32) -> Svgr<'static> {
    let (fill, shade) = (f.hair_color, f.hair_shade);
    let (cx, cy) = g.crown;
    let (ox, oy) = g.occiput;
    let (fx, fy) = g.forehead;
    let sway = (t * 2.0).sin() * 0.25;
    // the outer contour over the skull, nape to the front hairline, with a style's volume
    let outer = |volume: f32, lift: f32| -> Vec<P> {
        vec![
            (-6.6, -11.0),
            (ox - 1.4 - volume, oy + 1.0),
            (ox - 0.4 - volume, oy - 7.6),
            (cx - 6.6 - volume * 0.6, cy + 1.6 - volume * 0.8),
            (cx + 0.4, cy - 1.0 - volume - lift),
            (cx + 6.4, cy + 1.0 - volume * 0.5),
            (fx - 0.4 + volume * 0.3, fy - 4.8),
        ]
    };
    let mass = |volume: f32, lift: f32| -> String {
        let mut pts = outer(volume, lift);
        let mut line = hairline(fx, fy);
        line.reverse();
        pts.extend(line);
        blob(&pts)
    };
    match f.hair {
        Hair::None => Svgr::default(),
        Hair::Tousled => {
            let d = mass(1.6, 1.0);
            let fringe = format!(
                "M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z",
                n(fx - 4.8), n(fy - 4.6), n(fx + 0.6 + sway), n(fy - 1.4), n(fx - 1.6), n(fy - 2.2), n(fx - 0.4), n(fy + 0.8), n(fx - 3.2), n(fy - 1.2), n(fx - 4.4), n(fy + 0.2)
            );
            let spikes = format!(
                "M{} {} l1.4 -3.4 l0.6 3.0 l2.0 -2.6 l-0.2 3.2 M{} {} l-3.4 -0.6 l2.8 2.2",
                n(cx - 4.0), n(cy - 0.4), n(ox - 2.0), n(oy - 4.0)
            );
            let strands = format!(
                "M{} {} q-2 3 -5 5 M{} {} q-1.5 4 -4.5 6 M{} {} q-3 2 -6 2.5",
                n(cx + 2.0), n(cy + 1.0), n(cx - 1.0), n(cy + 1.5), n(cx - 4.0), n(cy + 3.0)
            );
            svgr!(<g>
                <path d={d.clone()} fill={fill} stroke={INK} stroke-width="0.55" stroke-linejoin="round" />
                <path d={spikes} fill={fill} stroke={INK} stroke-width="0.45" stroke-linejoin="round" />
                <path d={fringe} fill={fill} stroke={INK} stroke-width="0.45" stroke-linejoin="round" />
                <path d={d} fill="url(#hatch-1)" opacity="0.18" />
                <path d={strands} fill="none" stroke={shade} stroke-width="0.45" stroke-linecap="round" />
            </g>)
        }
        Hair::Short => {
            let d = mass(0.9, 0.4);
            svgr!(<g>
                <path d={d} fill={fill} stroke={INK} stroke-width="0.5" stroke-linejoin="round" />
                <path d={format!("M{} {} q-3 0.6 -6.6 3.6 M{} {} q-2 2 -3 5 M{} {} q-1.6 -1.6 -4.8 -1.2", n(cx + 4.0), n(cy + 1.0), n(cx - 2.0), n(cy + 2.0), n(fx - 1.6), n(fy - 4.0))} fill="none" stroke={shade} stroke-width="0.4" stroke-linecap="round" />
            </g>)
        }
        Hair::Fringe => {
            // white hair round the back of a bald head, standing out in tufts over the ear
            let fringe = blob(&[
                (2.0, -24.6),
                (0.2, -26.8),
                (-3.6, -28.6),
                (-8.6, -27.4),
                (ox - 2.4, oy - 1.0),
                (ox - 1.2, oy + 6.4),
                (-6.6, -10.4),
                (-5.0, -15.8),
                (-4.0, -21.4),
                (-1.4, -23.6),
                (0.8, -22.4),
            ]);
            let tufts = format!(
                "M-4.4 -27.8 l-3.6 -2.8 l1.2 3.0 l-3.4 -0.8 l2.8 2.2 l-3.0 0.4 l3.2 1.0 M{} {} l-3.6 0.6 l2.8 1.4 l-3.0 1.6 l3.4 0.4",
                n(ox - 1.6), n(oy - 2.0)
            );
            svgr!(<g>
                <path d={fringe} fill={fill} stroke={INK} stroke-width="0.5" stroke-linejoin="round" />
                <path d={tufts} fill={fill} stroke={INK} stroke-width="0.4" stroke-linejoin="round" />
                <path d="M-2.6 -25.6 q-3 1 -5.6 4.4 M-4.6 -23.6 q-1.6 2 -2 5" fill="none" stroke={shade} stroke-width="0.35" />
            </g>)
        }
        Hair::Slick => {
            let d = mass(0.4, 0.0);
            svgr!(<g>
                <path d={d} fill={fill} stroke={INK} stroke-width="0.5" stroke-linejoin="round" />
                <path d={format!("M{} {} Q{} {} {} {}", n(fx - 1.8), n(fy - 4.4), n(cx + 1.0), n(cy + 0.6), n(cx - 6.0), n(cy + 3.0))} fill="none" stroke="#ffffff" stroke-width="0.55" opacity="0.4" />
                <path d={format!("M{} {} q-5 0.6 -9 4", n(fx - 3.0), n(fy - 3.0))} fill="none" stroke={shade} stroke-width="0.4" />
            </g>)
        }
        Hair::Bun | Hair::Plait => {
            let d = mass(0.7, 0.2);
            let wisp = (t * 1.6).sin() * 0.4;
            svgr!(<g>
                <path d={d} fill={fill} stroke={INK} stroke-width="0.5" stroke-linejoin="round" />
                <path d={format!("M{} {} Q{} {} {} {} M{} {} Q{} {} {} {} M{} {} q{} 2.6 {} 5.6", n(fx - 1.8), n(fy - 4.2), n(cx + 1.0), n(cy + 1.2), n(ox), n(oy - 7.0), n(fx - 4.4), n(fy - 1.0), n(cx - 2.0), n(cy + 4.0), n(ox + 1.0), n(oy - 4.0), n(2.8), n(-23.0), n(-0.6 + wisp), n(-0.2))} fill="none" stroke={shade} stroke-width="0.4" stroke-linecap="round" />
            </g>)
        }
    }
}

fn beard(f: &Face, g: &Geometry) -> Svgr<'static> {
    let (fill, shade) = (f.hair_color, f.hair_shade);
    let tache = |droop: f32| -> String {
        format!(
            "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
            n(g.subnasale.0 - 0.4), n(g.subnasale.1 + 0.2),
            n(g.upper_lip.0 + 1.4), n(g.subnasale.1 + 0.1), n(g.upper_lip.0 + 1.2), n(g.corner.1 + 0.4 + droop), n(g.corner.0 - 0.6), n(g.corner.1 + 0.8 + droop),
            n(g.corner.0 - 2.6), n(g.corner.1 + 0.4), n(g.subnasale.0 - 2.6), n(g.subnasale.1 + 1.0), n(g.subnasale.0 - 0.4), n(g.subnasale.1 + 0.2)
        )
    };
    match f.beard {
        Beard::None => Svgr::default(),
        Beard::Whiskers | Beard::Chops => {
            // side whiskers from the sideburn down the cheek, curling forward at the jaw
            // side whiskers: a ragged band in front of the ear, widening toward the jaw
            let wide = if f.beard == Beard::Chops { 1.4 } else { 0.0 };
            let chops = blob(&[
                (2.8, -21.8),
                (3.9, -19.4),
                (4.2 + wide * 0.4, -16.6),
                (5.6 + wide, -14.4),
                (5.0 + wide, -12.4),
                (6.4 + wide, -10.6),
                (5.2 + wide * 0.8, -8.6),
                (5.8 + wide * 0.4, -6.6),
                (3.6, -5.6),
                (2.4, -8.4),
                (1.6, -12.6),
                (1.8, -16.8),
            ]);
            // strands combed down and forward, so that close up they read as hair, not a patch
            let mut hairs = String::from("M2.9 -20.0 l0.8 2.6 M3.6 -16.8 l1.0 2.6 M4.0 -13.4 l1.2 2.4 M4.4 -10.2 l1.0 2.4 M2.6 -13.6 l0.4 2.8 M3.0 -9.4 l0.8 2.2 ");
            let mut tips = String::new();
            for i in 0..16 {
                let k = i as f32 / 15.0;
                let y = -21.0 + 14.4 * k;
                let back = 2.3 + 0.2 * k;
                let front = 4.0 + (1.8 + wide) * (k * 1.5).min(1.0);
                let x = back + (front - back) * (((i * 7) % 5) as f32 / 4.0) * 0.8;
                let _ = write!(hairs, "M{:.2} {:.2} q0.25 1.2 {:.2} 2.5 ", x, y, 0.7 + 0.4 * k);
            }
            // a few loose tips past the front edge, low on the jaw
            for (x, y) in [(5.9 + wide, -9.6), (6.3 + wide, -8.0), (5.6 + wide * 0.6, -6.6)] {
                let _ = write!(tips, "M{:.2} {:.2} q0.6 0.5 1.1 1.5 ", x - 0.8, y - 0.9);
            }
            let moustache = if f.beard == Beard::Chops { tache(0.6) } else { String::new() };
            svgr!(<g>
                <path d={chops.clone()} fill={fill} stroke={shade} stroke-width="0.42" stroke-linejoin="round" stroke-opacity="0.75" />
                <path d={chops} fill={shade} opacity="0.16" transform="translate(-0.5 0.3) scale(0.94 1)" />
                <path d={hairs} fill="none" stroke={shade} stroke-width="0.3" stroke-linecap="round" opacity="0.85" />
                <path d={tips.clone()} fill="none" stroke={fill} stroke-width="0.45" stroke-linecap="round" />
                <path d={tips} fill="none" stroke={shade} stroke-width="0.2" stroke-linecap="round" opacity="0.6" />
                <path d={moustache} fill={fill} stroke={shade} stroke-width="0.45" />
            </g>)
        }
        Beard::Imperial => {
            let (ux, uy) = g.upper_lip;
            let waxed = format!(
                "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
                n(g.subnasale.0 - 0.8), n(g.subnasale.1 + 0.4),
                n(ux + 1.2), n(uy - 0.6), n(ux + 3.2), n(uy - 0.9), n(ux + 4.6), n(uy - 2.6),
                n(ux + 4.2), n(uy - 0.6), n(ux + 2.2), n(uy + 0.8), n(g.corner.0 - 0.3), n(g.corner.1 + 0.2),
                n(g.corner.0 - 2.2), n(g.corner.1), n(g.subnasale.0 - 2.4), n(g.subnasale.1 + 1.1), n(g.subnasale.0 - 0.8), n(g.subnasale.1 + 0.4)
            );
            let tuft = format!(
                "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
                n(g.chin.0 - 1.6), n(g.chin.1 - 1.6),
                n(g.chin.0 + 0.6), n(g.chin.1 - 0.6), n(g.chin.0 + 1.0), n(g.chin.1 + 2.4), n(g.chin.0 - 0.2), n(g.chin.1 + 5.0),
                n(g.chin.0 - 1.4), n(g.chin.1 + 2.8), n(g.chin_bottom.0 - 2.2), n(g.chin_bottom.1 + 0.4), n(g.chin.0 - 1.6), n(g.chin.1 - 1.6)
            );
            svgr!(<g>
                <path d={waxed} fill={fill} stroke={INK} stroke-width="0.4" />
                <path d={tuft} fill={fill} stroke={INK} stroke-width="0.4" />
                <path d="M2.6 -24.0 q0.6 3.4 1.4 6.4 l-1.2 0.3 q-0.9 -3.0 -1.4 -6.4 Z" fill={fill} stroke={INK} stroke-width="0.3" />
                <path d={format!("M{} {} q2 -0.6 3.6 -1.8", n(ux + 0.8), n(uy - 0.4))} stroke={shade} stroke-width="0.3" fill="none" />
            </g>)
        }
        Beard::Short => {
            // a close beard along the jaw and chin, the cheek left clear
            let beard = blob(&[
                (2.6, -20.4),
                (3.6, -15.6),
                (6.4, -12.2),
                (g.corner.0 - 1.0, g.corner.1 + 0.6),
                (g.lower_lip.0 - 0.6, g.lower_lip.1 + 0.8),
                (g.chin.0 + 0.6, g.chin.1 + 0.2),
                (g.chin_bottom.0 + 0.2, g.chin_bottom.1 + 1.0),
                (6.0, -3.0),
                (3.0, -5.4),
                (1.8, -10.8),
                (1.6, -16.4),
            ]);
            let hairs = "M3.4 -17.0 l0.6 2.0 M4.6 -13.0 l1.0 1.8 M6.6 -9.4 l1.0 1.6 M9.0 -6.8 l0.8 1.4 M4.0 -8.4 l0.6 1.6";
            svgr!(<g>
                <path d={beard} fill={fill} stroke={INK} stroke-width="0.42" stroke-linejoin="round" />
                <path d={hairs} stroke={shade} stroke-width="0.35" stroke-linecap="round" />
                <path d={tache(0.3)} fill={fill} stroke={INK} stroke-width="0.35" />
            </g>)
        }
    }
}

fn hat(f: &Face, g: &Geometry, t: f32) -> Svgr<'static> {
    let (cx, cy) = (g.crown.0, g.crown.1 + match f.hat {
        Hat::Top => 3.4,
        Hat::Bowler => 2.6,
        Hat::Cap => 1.6,
        _ => 0.0,
    });
    let col = f.hat_color;
    let band = f.hat_band;
    match f.hat {
        Hat::None => Svgr::default(),
        Hat::Cap => {
            let crown = blob(&[
                (cx - 11.4, cy + 6.6),
                (cx - 9.8, cy + 0.6),
                (cx - 3.0, cy - 2.6),
                (cx + 6.0, cy - 2.2),
                (cx + 12.6, cy + 3.4),
                (cx + 11.6, cy + 7.6),
                (cx + 2.0, cy + 7.8),
            ]);
            let peak = format!("M{} {} Q{} {} {} {} L{} {} Q{} {} {} {} Z", n(cx + 9.0), n(cy + 6.6), n(cx + 15.0), n(cy + 6.0), n(cx + 18.4), n(cy + 8.4), n(cx + 17.6), n(cy + 9.4), n(cx + 13.0), n(cy + 8.6), n(cx + 9.0), n(cy + 8.8));
            svgr!(<g>
                <path d={crown.clone()} fill={col} stroke={INK} stroke-width="0.55" />
                <path d={crown} fill="url(#hatch-light)" opacity="0.35" />
                <path d={format!("M{} {} Q{} {} {} {}", n(cx - 9.6), n(cy + 3.6), n(cx + 1.0), n(cy - 1.2), n(cx + 11.4), n(cy + 4.0))} fill="none" stroke={INK} stroke-width="0.35" />
                <path d={peak} fill={band} stroke={INK} stroke-width="0.5" />
                <circle cx={cx + 0.6} cy={cy - 2.0} r="1.0" fill={band} stroke={INK} stroke-width="0.3" />
            </g>)
        }
        Hat::Top => {
            let tall = format!(
                "M{} {} L{} {} Q{} {} {} {} Q{} {} {} {} L{} {} Q{} {} {} {} Z",
                n(cx - 9.0), n(cy + 5.4), n(cx - 10.4), n(cy - 18.0), n(cx - 10.6), n(cy - 19.6), n(cx - 8.6), n(cy - 19.8),
                n(cx + 2.0), n(cy - 21.2), n(cx + 12.2), n(cy - 19.4), n(cx + 10.2), n(cy + 5.0), n(cx + 1.0), n(cy + 6.6), n(cx - 9.0), n(cy + 5.4)
            );
            let brim = format!(
                "M{} {} Q{} {} {} {} Q{} {} {} {} Q{} {} {} {} Q{} {} {} {} Z",
                n(cx - 13.0), n(cy + 4.2), n(cx - 12.0), n(cy + 7.4), n(cx - 6.0), n(cy + 7.8), n(cx + 4.0), n(cy + 8.4), n(cx + 14.4), n(cy + 6.4),
                n(cx + 13.6), n(cy + 4.2), n(cx + 1.0), n(cy + 4.8), n(cx - 9.0), n(cy + 3.0), n(cx - 13.0), n(cy + 4.2)
            );
            svgr!(<g>
                <path d={tall.clone()} fill={col} stroke={INK} stroke-width="0.55" />
                <path d={format!("M{} {} L{} {}", n(cx + 6.8), n(cy - 19.0), n(cx + 6.4), n(cy + 1.0))} stroke="#ffffff" stroke-width="0.9" opacity="0.22" />
                <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(cx - 9.3), n(cy - 0.6), n(cx + 10.4), n(cy - 1.0), n(cx + 10.3), n(cy + 2.4), n(cx - 9.2), n(cy + 2.8))} fill={band} />
                <path d={brim} fill={col} stroke={INK} stroke-width="0.5" />
            </g>)
        }
        Hat::Bowler => {
            let dome = format!(
                "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
                n(cx - 10.4), n(cy + 5.6), n(cx - 11.4), n(cy - 6.4), n(cx + 9.6), n(cy - 8.8), n(cx + 10.6), n(cy + 5.0),
                n(cx + 4.0), n(cy + 6.4), n(cx - 4.0), n(cy + 6.6), n(cx - 10.4), n(cy + 5.6)
            );
            let brim = format!("M{} {} Q{} {} {} {} Q{} {} {} {} Q{} {} {} {} Z", n(cx - 13.4), n(cy + 4.0), n(cx - 1.0), n(cy + 8.6), n(cx + 14.0), n(cy + 3.4), n(cx + 13.6), n(cy + 5.8), n(cx + 1.0), n(cy + 9.2), n(cx - 13.0), n(cy + 6.2), n(cx - 13.4), n(cy + 4.0));
            svgr!(<g>
                <path d={dome} fill={col} stroke={INK} stroke-width="0.55" />
                <path d={format!("M{} {} Q{} {} {} {}", n(cx - 5.0), n(cy - 3.4), n(cx + 1.0), n(cy - 6.0), n(cx + 6.0), n(cy - 3.0))} stroke="#ffffff" stroke-width="0.7" opacity="0.25" fill="none" />
                <path d={format!("M{} {} Q{} {} {} {}", n(cx - 10.2), n(cy + 3.4), n(cx), n(cy + 5.4), n(cx + 10.4), n(cy + 2.8))} stroke={band} stroke-width="1.6" fill="none" />
                <path d={brim} fill={col} stroke={INK} stroke-width="0.5" />
            </g>)
        }
        Hat::Night => {
            let flop = (t * 0.8).sin() * 0.6;
            let cap = blob(&[
                (cx - 11.0, cy + 10.0),
                (cx - 10.6, cy + 1.0),
                (cx - 4.0, cy - 3.2),
                (cx - 14.0 + flop, cy - 4.0),
                (cx - 20.0 + flop, cy + 4.0),
                (cx - 18.0 + flop, cy + 6.0),
                (cx - 13.0, cy + 2.0),
                (cx + 4.0, cy - 0.8),
                (cx + 11.8, cy + 6.4),
                (cx + 2.0, cy + 9.0),
            ]);
            svgr!(<g>
                <path d={cap.clone()} fill={col} stroke={INK} stroke-width="0.5" />
                <path d={cap} fill="url(#hatch-1)" opacity="0.2" />
                <circle cx={cx - 20.6 + flop} cy={cy + 6.6} r="1.8" fill={band} stroke={INK} stroke-width="0.35" />
                <path d={format!("M{} {} Q{} {} {} {}", n(cx - 11.0), n(cy + 7.8), n(cx), n(cy + 10.4), n(cx + 11.6), n(cy + 6.0))} stroke={band} stroke-width="1.4" fill="none" />
            </g>)
        }
        Hat::Shawl => {
            let shawl = blob(&[
                (g.forehead.0 + 0.6, g.forehead.1 - 3.0),
                (g.forehead.0 - 0.6, g.forehead.1 + 1.4),
                (cx + 6.0, cy + 1.8),
                (cx - 0.2, cy - 1.6),
                (cx - 7.4, cy + 0.4),
                (g.occiput.0 - 2.8, g.occiput.1 - 4.0),
                (g.occiput.0 - 3.4, g.occiput.1 + 6.0),
                (-9.0, 4.0),
                (-4.0, 8.0),
                (2.6, 3.0),
                (2.4, -6.0),
                (1.0, -16.0),
                (4.4, -28.6),
            ]);
            svgr!(<g>
                <path d={shawl.clone()} fill={col} stroke={INK} stroke-width="0.55" />
                <path d={shawl} fill="url(#hatch-1)" opacity="0.3" />
                <path d={format!("M{} {} q-5 6 -12 9 M{} {} q-3 8 -9 13", n(cx + 2.0), n(cy + 2.0), n(cx - 3.0), n(cy + 3.0))} stroke={band} stroke-width="0.5" fill="none" />
                <path d="M1.6 0.4 l2.6 2.6 l-1.4 2.2 l-2.6 -2.4 Z" fill={col} stroke={INK} stroke-width="0.4" />
            </g>)
        }
        Hat::Bonnet => {
            let bonnet = blob(&[
                (g.forehead.0 + 3.6, g.forehead.1 - 4.2),
                (g.forehead.0 + 2.4, g.forehead.1 + 2.4),
                (cx + 2.0, cy + 4.0),
                (g.occiput.0 + 2.0, g.occiput.1 - 2.0),
                (g.occiput.0 - 1.6, g.occiput.1 - 6.0),
                (cx - 6.0, cy - 2.0),
                (cx + 6.0, cy - 3.2),
            ]);
            svgr!(<g>
                <path d={bonnet} fill={col} stroke={INK} stroke-width="0.55" />
                <path d="M3 -8 q-1 6 -4 10" stroke={band} stroke-width="1.0" fill="none" />
            </g>)
        }
    }
}

fn spectacles(g: &Geometry) -> Svgr<'static> {
    let (ex, ey) = g.eye;
    let lens = (ex + 2.7, ey + 0.1);
    svgr!(<g>
        <path d={format!("M{} {} L{} {}", n(lens.0 - 2.0), n(lens.1 - 0.6), n(g.ear.0 + 1.6), n(g.ear.1 - 2.4))} stroke="#9c7a35" stroke-width="0.5" />
        <ellipse cx={lens.0} cy={lens.1} rx="1.4" ry="2.4" fill="#dfeef2" fill-opacity="0.35" stroke="#9c7a35" stroke-width="0.55" />
        <path d={format!("M{} {} l0.7 -1.2", n(lens.0 + 0.1), n(lens.1 - 0.4))} stroke="#ffffff" stroke-width="0.45" opacity="0.8" />
    </g>)
}

/// Lines of age, the shading of cheek and jaw, soot and freckles.
fn modelling(f: &Face, e: &Expression, g: &Geometry) -> Svgr<'static> {
    let mut lines = String::new();
    let (ex, ey) = g.eye;
    if f.age > 0.25 {
        let _ = write!(lines, "M{} {} q-1.2 0.3 -2 1.1 M{} {} q-1.4 -0.2 -2.3 0.3 ", n(ex - 1.9), n(ey + 0.2), n(ex - 1.8), n(ey - 0.6));
        let _ = write!(lines, "M{} {} q-1.4 0.8 -1.9 2.6 ", n(g.nose_base.0 - 1.6), n(g.nose_base.1 + 0.2));
    }
    if f.age > 0.5 {
        let _ = write!(lines, "M{} {} q-2.4 -0.6 -4.4 0.2 M{} {} q-2 -0.4 -3.8 0.3 ", n(g.forehead.0 - 0.8), n(g.forehead.1 + 0.4), n(g.forehead.0 - 0.6), n(g.forehead.1 + 2.0));
        let _ = write!(lines, "M{} {} q-1.0 1.0 -1.6 1.8 M{} {} q0.6 1.6 0.4 3.6 ", n(ex - 1.0), n(ey + 1.6), n(g.jaw.0 + 2.0), n(g.jaw.1 - 1.0));
    }
    let smile = e.smile.max(f.age * 0.3);
    let _ = write!(lines, "M{} {} Q{} {} {} {} ", n(g.nose_base.0 - 1.2), n(g.nose_base.1 - 0.5), n(g.nose_base.0 - 2.4), n(g.corner.1 - 1.8), n(g.corner.0 - 1.4 - smile * 0.4), n(g.corner.1 - 0.2 - smile * 0.6));
    let cheek = blob(&[(ex - 1.5, ey + 2.0), (ex + 2.0, ey + 3.4), (ex + 1.8, ey + 7.0), (ex - 1.0, ey + 8.6), (ex - 3.6, ey + 6.0)]);
    let jaw_shade = blob(&[(-1.0, -14.0), (2.6, -9.6), (g.chin_bottom.0 - 1.0, g.chin_bottom.1 - 0.2), (5.4, -3.2), (1.0, -5.0)]);
    let nostril = format!("M{} {} q0.9 0.8 2.0 0.2", n(g.nose_base.0 - 1.4), n(g.nose_base.1 - 0.7));
    let mouth = if e.mouth > 0.08 {
        let open = format!(
            "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
            n(g.corner.0 - 0.6), n(g.corner.1 - 0.1), n(g.upper_lip.0 - 0.2), n(g.upper_lip.1 + 0.6), n(g.upper_lip.0 - 0.1), n(g.upper_lip.1 + 0.8),
            n(g.lower_lip.0 - 0.6), n(g.lower_lip.1 - 0.4), n(g.corner.0 - 0.6), n(g.corner.1 - 0.1)
        );
        svgr!(<path d={open} fill="#4a1c16" />)
    } else {
        Svgr::default()
    };
    let mouth_line = format!("M{} {} q-0.9 {} -2.0 {}", n(g.corner.0), n(g.corner.1), n(-0.3 - e.smile * 0.6), n(-0.1 - e.smile * 0.8));
    let lip = format!(
        "M{} {} Q{} {} {} {} Q{} {} {} {} Z",
        n(g.corner.0 - 0.3), n(g.corner.1 + 0.2), n(g.lower_lip.0), n(g.lower_lip.1 - 0.5), n(g.lower_lip.0 - 0.1), n(g.lower_lip.1 + 0.2), n(g.lower_lip.0 - 1.4), n(g.lower_lip.1 + 0.6), n(g.corner.0 - 0.3), n(g.corner.1 + 0.2)
    );
    let mut dirt = String::new();
    if f.soot > 0.01 {
        let _ = write!(dirt, "M{} {} q1.6 -0.8 2.8 0.4 q-0.8 1.4 -2.6 0.6 Z M{} {} q1.2 -0.4 2 0.6 q-1 0.8 -2 -0.6 Z M{} {} q2 -0.3 2.6 1 q-1.4 0.6 -2.6 -1 Z", n(ex - 1.0), n(ey + 4.4), n(g.forehead.0 - 3.6), n(g.forehead.1 + 1.0), n(g.chin.0 - 3.4), n(g.chin.1 - 0.4));
    }
    let mut spots = String::new();
    if f.freckles > 0.01 {
        for (dx, dy) in [(0.6, 2.4), (1.8, 3.0), (-0.6, 3.4), (1.0, 4.2), (3.0, 3.6), (2.2, 1.8)] {
            let _ = write!(spots, "M{} {} m-0.3 0 a0.3 0.3 0 1 0 0.6 0 a0.3 0.3 0 1 0 -0.6 0 ", n(ex + dx), n(ey + dy));
        }
    }
    svgr!(<g>
        <path d={jaw_shade} fill={f.shade} opacity="0.45" />
        <path d={cheek} fill={f.lip} opacity={0.06 + 0.1 * f.child} />
        <path d={lip} fill={f.lip} opacity="0.75" />
        {mouth}
        <path d={mouth_line} fill="none" stroke={INK} stroke-width="0.45" stroke-linecap="round" />
        <path d={nostril} fill="none" stroke={INK} stroke-width="0.45" stroke-linecap="round" />
        <path d={lines} fill="none" stroke={f.shade} stroke-width="0.4" stroke-linecap="round" />
        <path d={dirt} fill="#3a3330" opacity={0.35 * f.soot} />
        <path d={spots} fill="#a8664a" opacity={0.6 * f.freckles} />
    </g>)
}

/// The head, neck to crown, at `scale` (build head height / 31).
pub fn draw(f: &Face, e: &Expression, scale: f32, t: f32) -> Svgr<'static> {
    let g = geometry(f, e);
    let hatless = matches!(f.hat, Hat::None | Hat::Night | Hat::Bonnet);
    let hair_svg = if f.hat == Hat::Shawl { Svgr::default() } else { hair(f, &g, t) };
    let ear_svg = if f.hat == Hat::Shawl { Svgr::default() } else { ear(f, &g) };
    let _ = hatless;
    let skin_outline = g.outline.clone();
    let specs = if f.spectacles { spectacles(&g) } else { Svgr::default() };
    svgr!(<g transform={format!("scale({scale})")}>
        {hair_back(f, &g, t)}
        <path d={skin_outline.clone()} fill={f.skin} stroke={INK} stroke-width="0.6" stroke-linejoin="round" />
        {modelling(f, e, &g)}
        {eye(f, e, &g)}
        {beard(f, &g)}
        {brow(f, e, &g)}
        {hair_svg}
        {ear_svg}
        {specs}
        {hat(f, &g, t)}
    </g>)
}

/// Where the eye is in head coordinates at `scale`, for props that look or point.
pub fn eye_point(f: &Face, scale: f32) -> (f32, f32) {
    let g = geometry(f, &Expression::default());
    (g.eye.0 * scale, g.eye.1 * scale)
}
