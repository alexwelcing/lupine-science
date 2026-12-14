//! Clothes, hands and boots, drawn in the engraver's manner: a tinted fill, ink outlines,
//! fold lines and hatched shadow. Limbs are drawn hanging straight down from their joint
//! (0, 0) and turned into place by the caller; torsos are drawn upright with the hip joint
//! at (0, 0) and up negative.
#![allow(dead_code)]

use crate::cast::rig::{Arm, Build, Hand, Joints, Leg, lean_point};
use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coat {
    /// A long frock coat to the knee.
    Frock,
    /// A cutaway coat with tails behind.
    Tails,
    /// A boy's hand-me-down, much too big.
    Outgrown,
    /// Shirtsleeves rolled, a waistcoat and a leather apron.
    Waistcoat,
    /// A heavy greatcoat with a short cape.
    Great,
    /// A girl's dress and apron, a shawl round the shoulders.
    Dress,
    /// A long coat over a skirt.
    LongCoat,
    /// A short jacket.
    Jacket,
    /// A nightshirt.
    Nightshirt,
}

#[derive(Debug, Clone, Copy)]
pub struct Outfit {
    pub coat: Coat,
    pub coat_color: &'static str,
    pub waistcoat: &'static str,
    pub shirt: &'static str,
    /// Cravat, scarf or neckerchief.
    pub neck: &'static str,
    pub trousers: &'static str,
    pub boots: &'static str,
    pub buttons: &'static str,
    /// Apron, shawl or lining, by coat.
    pub extra: &'static str,
    /// Skirt of a dress or under a long coat.
    pub skirt: &'static str,
    pub patches: bool,
    pub chain: bool,
    /// Fingerless mittens.
    pub mittens: Option<&'static str>,
    /// A flower in the buttonhole.
    pub flower: Option<&'static str>,
}

impl Outfit {
    pub fn skirted(&self) -> bool {
        matches!(self.coat, Coat::Dress | Coat::LongCoat | Coat::Nightshirt)
    }
}

/// A colour in shadow (the far side of the body, the underside of a fold).
pub fn dark(c: &str, k: f32) -> String {
    mix(c, "#120b06", k)
}

fn lit(c: &str, k: f32) -> String {
    mix(c, "#fff6e0", k)
}

type P = (f32, f32);

fn path(points: &[P]) -> String {
    blob(points)
}

// ------------------------------------------------------------------------------- hands

/// A hand hanging from the wrist at (0, 0), thumb toward +x; `skin`, scaled to `size`
/// (17 for a man).
pub fn hand(hand: Hand, skin: &str, size: f32, mitten: Option<&str>) -> Svgr<'static> {
    let k = size / 17.0;
    let (outline, details): (&str, &str) = match hand {
        Hand::Relaxed => (
            "M-3.4 0 C-4.0 3.2 -4.3 6.6 -3.9 9.4 C-3.6 12.0 -2.6 14.8 -0.8 16.2 C0.6 17.2 2.2 16.6 2.2 15.0 C2.2 13.6 1.2 12.8 1.4 11.4 C1.6 10.2 2.6 9.6 3.6 9.2 C4.8 8.8 5.6 7.6 5.2 6.4 C4.8 5.2 3.8 4.4 3.4 3.2 L3.2 0 Z",
            "M-2.2 12.4 q1.4 1.0 2.8 0.6 M-3.0 10.8 q1.6 1.2 3.4 0.6 M-3.9 9.4 q0.9 0.4 1.4 1.4 M3.0 5.0 q0.8 1.0 0.6 2.6 M1.4 11.4 q-0.8 0.2 -1.4 0.0",
        ),
        Hand::Open => (
            // four fingers, each with a rounded tip and parted from the next down to the
            // knuckle, so that close up the hand is a hand and not a mitten
            "M-3.8 0 C-4.5 4.0 -4.9 8.4 -4.9 12.2 L-4.9 16.2 Q-4.9 17.8 -4.05 17.8 Q-3.2 17.8 -3.2 16.2 L-3.22 14.6 L-3.25 18.8 Q-3.25 20.4 -2.42 20.4 Q-1.6 20.4 -1.6 18.8 L-1.6 14.4 L-1.6 19.6 Q-1.6 21.2 -0.75 21.2 Q0.1 21.2 0.1 19.6 L0.1 14.5 L0.12 18.8 Q0.12 20.3 0.98 20.3 Q1.84 20.3 1.84 18.8 L1.9 12.4 C3.6 11.6 6.4 9.8 7.8 7.2 C8.6 5.8 7.4 4.6 6.0 5.0 C5.0 5.4 4.4 4.4 4.0 3.0 L3.7 0 Z",
            "M-4.6 15.2 q0.7 0.35 1.3 0 M-2.95 17.2 q0.55 0.3 1.1 0 M-1.3 17.8 q0.55 0.3 1.1 0 M0.4 17.2 q0.55 0.3 1.1 0 M-3.8 10.0 q2.6 0.9 5.0 0.1 M4.0 6.0 q1.6 0.4 2.6 1.6",
        ),
        Hand::Point => (
            "M-3.8 0 C-4.7 3.4 -5.0 7.0 -4.4 9.8 C-3.6 12.4 -1.0 13.2 0.8 12.6 C1.4 15.4 1.8 19.0 2.6 21.6 C3.0 22.8 4.4 22.6 4.4 21.2 C4.2 18.0 4.0 14.6 3.6 11.4 C5.0 10.2 6.0 8.6 5.8 7.0 C5.6 5.6 4.6 4.6 4.2 3.4 L3.7 0 Z",
            "M-3.2 9.6 C-1.8 11.0 0.0 11.4 1.4 11.0 M-3.8 7.4 C-2.4 8.8 -0.2 9.2 1.0 8.8 M2.8 5.4 q1.0 1.0 0.8 2.4",
        ),
        Hand::Grip => (
            "M-3.8 0 C-4.8 3.4 -5.2 7.2 -4.6 10.0 C-4.0 12.8 -2.0 14.2 0.4 14.0 C2.6 13.8 4.8 12.2 5.6 10.0 C6.4 8.0 6.0 6.0 4.8 4.8 C4.2 3.2 3.9 1.4 3.7 0 Z",
            "M-2.4 12.4 q2.4 0.8 4.6 -0.4 M-3.6 10.0 q2.8 1.0 5.4 0.0 M-4.0 7.6 q3.0 0.8 5.4 -0.2 M3.0 5.0 q1.6 1.6 1.4 3.6",
        ),
        Hand::Fist => (
            "M-3.8 0 C-4.9 3.2 -5.3 6.8 -4.8 9.6 C-4.2 12.0 -2.2 13.2 0.2 13.0 C2.6 12.8 4.4 11.4 5.0 9.4 C5.6 7.6 5.2 5.6 4.4 4.4 C4.0 2.8 3.8 1.2 3.7 0 Z",
            "M-3.0 11.2 q2.4 0.8 4.4 -0.4 M-3.8 8.8 q2.8 0.8 5.0 -0.2 M2.4 6.0 q1.8 0.2 2.6 1.6",
        ),
    };
    let mitt = mitten.map_or_else(Svgr::default, |m| {
        svgr!(<path d="M-4.2 0 L3.8 0 L4.6 5.6 C3.0 7.0 -2.0 8.0 -4.8 6.6 Z" fill={m.to_owned()} stroke={INK} stroke-width="0.55" />)
    });
    svgr!(<g transform={format!("scale({k})")}>
        <path d={outline} fill={skin.to_owned()} stroke={INK} stroke-width="0.7" stroke-linejoin="round" />
        <path d={details} fill="none" stroke={dark(skin, 0.35)} stroke-width="0.5" stroke-linecap="round" />
        {mitt}
    </g>)
}

// ------------------------------------------------------------------------------- boots

/// A boot with its ankle joint at (0, 0), toe toward +x.
pub fn boot(b: &Build, color: &str, worn: bool) -> Svgr<'static> {
    let ky = b.ankle / 7.0;
    let kx = b.foot * (0.75 + 0.25 * b.limb);
    let outline = "M-5.2 -7 L5.0 -7 C5.6 -3.5 7.0 -1.2 10.5 0.2 C15.0 1.8 19.6 2.6 20.4 4.8 C20.8 5.8 20.4 6.6 19.6 7.0 L-6.6 7.0 C-7.6 6.6 -7.8 4.4 -7.0 2.4 C-6.4 0.6 -5.6 -2.6 -5.2 -7 Z";
    let sole = "M-6.9 5.6 L20.2 5.4 C20.6 6.2 20.2 6.8 19.6 7.0 L-6.6 7.0 C-7.0 6.8 -7.1 6.2 -6.9 5.6 Z";
    let scuff = if worn {
        svgr!(<path d="M16.4 3.0 l1.6 0.6 M13.2 2.2 l1.2 1.0 M-5.0 -1.0 l1.4 -0.6" stroke={lit(color, 0.35)} stroke-width="0.5" />)
    } else {
        svgr!(<path d="M15.6 2.4 q2.6 0.8 3.6 2.2" stroke="#ffffff" stroke-width="0.6" opacity="0.35" fill="none" />)
    };
    svgr!(<g transform={format!("scale({kx} {ky})")}>
        <path d={outline} fill={color.to_owned()} stroke={INK} stroke-width="0.8" stroke-linejoin="round" />
        <path d={sole} fill={dark(color, 0.55)} />
        <path d="M-6.8 4.6 L-1.4 4.6 L-1.4 7.0 L-6.6 7.0 Z" fill={dark(color, 0.45)} />
        <path d="M4.6 -4.6 l2.4 1.2 M5.4 -2.6 l2.6 1.2 M6.8 -0.8 l2.8 1.0 M12.4 1.0 C14.6 3.2 14.8 5.0 14.2 5.8" stroke={dark(color, 0.6)} stroke-width="0.5" fill="none" />
        {scuff}
    </g>)
}

// -------------------------------------------------------------------------------- legs

/// A leg from the hip joint at (0, 0): trouser thigh and shin, then the boot.
pub fn leg(b: &Build, o: &Outfit, l: &Leg, far: bool, worn: bool) -> Svgr<'static> {
    let shade = if far { 0.3 } else { 0.0 };
    let cloth = dark(o.trousers, shade);
    let w = b.limb;
    let (wh, wk, wa) = (17.0 * w, 12.0 * w, 9.4 * w);
    let (lt, ls) = (b.thigh, b.shin);
    let thigh = format!(
        "M{} -2 C{} {} {} {} {} {} L{} {} C{} {} {} {} {} -3 Z",
        n(-wh * 0.48),
        n(-wh * 0.52), n(lt * 0.35), n(-wk * 0.58), n(lt * 0.72), n(-wk * 0.5), n(lt + 0.5),
        n(wk * 0.5), n(lt + 1.0),
        n(wk * 0.64), n(lt * 0.62), n(wh * 0.64), n(lt * 0.3), n(wh * 0.52)
    );
    let shin = format!(
        "M{} -1.5 C{} {} {} {} {} {} L{} {} C{} {} {} {} {} -1.5 Z",
        n(-wk * 0.5),
        n(-wk * 0.76), n(ls * 0.3), n(-wa * 0.66), n(ls * 0.78), n(-wa * 0.6), n(ls + 2.2),
        n(wa * 0.68), n(ls + 2.2),
        n(wa * 0.58), n(ls * 0.7), n(wk * 0.52), n(ls * 0.36), n(wk * 0.54)
    );
    let folds = format!(
        "M{} {} q{} 1.4 {} 0.6 M{} {} q{} 1 {} 0.2 M{} 4 L{} {}",
        n(-wk * 0.42), n(lt - 3.0), n(wk * 0.3), n(wk * 0.62), n(-wk * 0.36), n(lt + 1.0), n(wk * 0.24), n(wk * 0.5), n(wh * 0.18), n(wk * 0.16), n(lt - 6.0)
    );
    let shin_folds = format!(
        "M{} {} q{} -1.2 {} -0.4 M{} 4 L{} {} M{} {} q{} 0.8 {} 0",
        n(-wa * 0.5), n(ls - 3.0), n(wa * 0.4), n(wa * 0.9), n(wk * 0.12), n(wa * 0.1), n(ls - 4.0), n(-wa * 0.55), n(ls + 0.6), n(wa * 0.6), n(wa * 1.2)
    );
    let back = format!(
        "M{} -2 C{} {} {} {} {} {} L{} {} C{} {} {} {} {} -2 Z",
        n(-wh * 0.48), n(-wh * 0.52), n(lt * 0.35), n(-wk * 0.58), n(lt * 0.72), n(-wk * 0.5), n(lt + 0.5), n(-wk * 0.1), n(lt), n(-wk * 0.2), n(lt * 0.6), n(-wh * 0.1), n(lt * 0.3), n(-wh * 0.12)
    );
    svgr!(<g transform={format!("rotate({})", n(-l.hip))}>
        <path d={thigh} fill={cloth.clone()} stroke={INK} stroke-width="0.9" stroke-linejoin="round" />
        <path d={back} fill="url(#hatch-2)" opacity="0.35" />
        <path d={folds} fill="none" stroke={dark(o.trousers, 0.45 + shade)} stroke-width="0.6" stroke-linecap="round" />
        <g transform={format!("translate(0 {}) rotate({})", n(lt), n(l.knee))}>
            <path d={shin} fill={cloth} stroke={INK} stroke-width="0.9" stroke-linejoin="round" />
            <path d={shin_folds} fill="none" stroke={dark(o.trousers, 0.45 + shade)} stroke-width="0.6" stroke-linecap="round" />
            <g transform={format!("translate(0 {}) rotate({})", n(ls), n(l.hip - l.knee - l.ankle))}>
                {boot(b, &dark(o.boots, shade), worn)}
            </g>
        </g>
    </g>)
}

// -------------------------------------------------------------------------------- arms

/// An arm from the shoulder joint at (0, 0): sleeve, cuff, hand.
pub fn arm(b: &Build, o: &Outfit, a: &Arm, skin: &str, far: bool) -> Svgr<'static> {
    let shade = if far { 0.3 } else { 0.0 };
    let w = b.limb;
    let (ws, we, ww) = (15.5 * w, 11.0 * w, 9.0 * w);
    let (lu, lf) = (b.upper_arm, b.forearm);
    let (sleeve_color, rolled) = match o.coat {
        Coat::Waistcoat | Coat::Nightshirt => (o.shirt, o.coat == Coat::Waistcoat),
        Coat::Dress => (o.coat_color, false),
        _ => (o.coat_color, false),
    };
    let cloth = dark(sleeve_color, shade);
    let skin_c = dark(skin, shade * 0.8);
    let upper = format!(
        "M{} -2.5 C{} {} {} {} {} {} L{} {} C{} {} {} {} {} -3 Q0 -6 {} -2.5 Z",
        n(-ws * 0.5),
        n(-ws * 0.56), n(lu * 0.4), n(-we * 0.62), n(lu * 0.8), n(-we * 0.52), n(lu + 1.5),
        n(we * 0.5), n(lu + 1.5),
        n(we * 0.58), n(lu * 0.6), n(ws * 0.56), n(lu * 0.3), n(ws * 0.46),
        n(-ws * 0.5)
    );
    let folds = format!(
        "M{} {} q{} 1.2 {} 0.4 M{} {} q{} 1.6 {} 1.4 M{} {} q{} 0.6 {} -0.6",
        n(we * 0.4), n(lu - 3.5), n(-we * 0.3), n(-we * 0.62),
        n(we * 0.42), n(lu - 0.6), n(-we * 0.32), n(-we * 0.7),
        n(-ws * 0.3), n(lu * 0.35), n(ws * 0.2), n(ws * 0.4)
    );
    let long = if o.coat == Coat::Outgrown { 4.5 } else { 0.0 };
    let fore = if rolled {
        // a bare forearm below the rolled sleeve
        format!(
            "M{} -1 C{} {} {} {} {} {} L{} {} C{} {} {} {} {} -1 Z",
            n(-we * 0.4), n(-we * 0.5), n(lf * 0.4), n(-ww * 0.46), n(lf * 0.8), n(-ww * 0.42), n(lf + 0.5),
            n(ww * 0.42), n(lf + 0.5), n(ww * 0.46), n(lf * 0.6), n(we * 0.42), n(lf * 0.3), n(we * 0.4)
        )
    } else {
        format!(
            "M{} -1.5 C{} {} {} {} {} {} L{} {} C{} {} {} {} {} -1.5 Z",
            n(-we * 0.5), n(-we * 0.56), n(lf * 0.4), n(-ww * 0.56), n(lf * 0.8), n(-ww * 0.52), n(lf + long),
            n(ww * 0.52), n(lf + long), n(ww * 0.56), n(lf * 0.6), n(we * 0.54), n(lf * 0.3), n(we * 0.5)
        )
    };
    let cuff = if rolled {
        let roll = format!("M{} -3 L{} -3 L{} 4 L{} 4 Z", n(-we * 0.62), n(we * 0.62), n(we * 0.56), n(-we * 0.56));
        svgr!(<g>
            <path d={roll} fill={lit(o.shirt, 0.1)} stroke={INK} stroke-width="0.7" />
            <path d={format!("M{} 0.4 L{} 0.4", n(-we * 0.6), n(we * 0.6))} stroke={dark(o.shirt, 0.3)} stroke-width="0.5" />
        </g>)
    } else {
        let band = format!("M{} {} L{} {} L{} {} L{} {} Z", n(-ww * 0.54), n(lf + long - 5.0), n(ww * 0.54), n(lf + long - 5.0), n(ww * 0.56), n(lf + long), n(-ww * 0.54), n(lf + long));
        let shirt_cuff = if long > 0.0 {
            Svgr::default()
        } else {
            svgr!(<path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(-ww * 0.44), n(lf), n(ww * 0.46), n(lf), n(ww * 0.42), n(lf + 2.2), n(-ww * 0.4), n(lf + 2.2))} fill={o.shirt.to_owned()} stroke={INK} stroke-width="0.5" />)
        };
        let fray = if o.coat == Coat::Outgrown {
            format!("M{} {} l1 1.6 l1 -1.2 l1.2 1.4 l1 -1.2 l1.2 1.2", n(-ww * 0.5), n(lf + long))
        } else {
            String::new()
        };
        svgr!(<g>
            {shirt_cuff}
            <path d={band} fill={dark(sleeve_color, 0.18 + shade)} stroke={INK} stroke-width="0.55" />
            <circle cx={ww * 0.3} cy={lf + long - 2.6} r="0.8" fill={o.buttons.to_owned()} />
            <path d={fray} fill="none" stroke={INK} stroke-width="0.45" />
        </g>)
    };
    let fore_fill = if rolled { skin_c.clone() } else { cloth.clone() };
    let patch = if o.patches && !far {
        svgr!(<g>
            <path d={format!("M{} {} l{} -0.6 l0.4 {} l{} 0.6 Z", n(-we * 0.45), n(lu - 6.0), n(we * 0.8), n(7.0), n(-we * 0.8))} fill={lit(o.coat_color, 0.22)} stroke={INK} stroke-width="0.5" />
            <path d={format!("M{} {} l{} -0.5", n(-we * 0.4), n(lu - 4.0), n(we * 0.7))} stroke={INK} stroke-width="0.35" stroke-dasharray="0.8 0.8" />
        </g>)
    } else {
        Svgr::default()
    };
    let hand_y = if rolled { lf + 0.5 } else { lf + long * 0.4 };
    svgr!(<g transform={format!("rotate({})", n(-a.shoulder))}>
        <path d={upper} fill={cloth.clone()} stroke={INK} stroke-width="0.9" stroke-linejoin="round" />
        <path d={folds} fill="none" stroke={dark(sleeve_color, 0.45 + shade)} stroke-width="0.6" stroke-linecap="round" />
        {patch}
        <g transform={format!("translate(0 {}) rotate({})", n(lu), n(-a.elbow))}>
            <g transform={format!("translate(0 {}) rotate({})", n(hand_y), n(-a.wrist))}>
                {hand(a.hand, &skin_c, b.hand, o.mittens)}
            </g>
            <path d={fore} fill={fore_fill} stroke={INK} stroke-width="0.9" stroke-linejoin="round" />
            {cuff}
        </g>
    </g>)
}

// ------------------------------------------------------------------------------ torsos

/// The body's outline in torso coordinates (hip at the origin, up negative), clockwise
/// from the front of the collar. `cut` lifts the front hem for a cutaway coat.
fn torso_points(b: &Build, woman: bool, bulk: f32, cut: bool) -> Vec<P> {
    let t = b.torso;
    let c = b.chest * bulk;
    let s = b.stoop;
    let bl = b.belly;
    if woman {
        vec![
            (2.6, -t - 1.5),
            (c * 0.32, -t * 0.88),
            (c * 0.47, -t * 0.72),
            (c * 0.5, -t * 0.58),
            (c * 0.33 + bl * 0.5, -t * 0.36),
            (c * 0.4 + bl * 0.4, -t * 0.12),
            (c * 0.42, 3.0),
            (-c * 0.54, 3.0),
            (-c * 0.6, -t * 0.06),
            (-c * 0.3, -t * 0.4),
            (-c * 0.44, -t * 0.74),
            (-c * 0.32, -t + 3.0),
            (-4.0, -t - 2.0),
        ]
    } else {
        vec![
            (3.0 + 5.0 * s, -t - 1.5),
            (c * 0.4 + 4.0 * s, -t * 0.84),
            (c * 0.5 + 2.0 * s, -t * 0.62),
            (c * 0.42 + bl, -t * 0.36),
            (c * 0.44 + bl * 0.6, -t * 0.12),
            (if cut { c * 0.08 } else { c * 0.4 }, 3.0),
            (-c * 0.48, 3.0),
            (-c * 0.52, -t * 0.05),
            (-c * 0.38, -t * 0.3),
            (-c * 0.46 - 1.5 * s, -t * 0.55),
            (-c * 0.5 - 6.0 * s, -t * 0.78),
            (-c * 0.36 - 4.0 * s, -t + 3.0 - 2.0 * s),
            (-4.5 + 3.0 * s, -t - 2.0),
        ]
    }
}

/// The torso, upright, hip joint at (0, 0).
pub fn torso(b: &Build, o: &Outfit, breath: f32) -> Svgr<'static> {
    let woman = matches!(o.coat, Coat::Dress | Coat::LongCoat);
    let bulk = match o.coat {
        Coat::Great => 1.12,
        Coat::Outgrown => 1.14,
        Coat::Nightshirt => 1.02,
        _ => 1.0,
    };
    let pts = torso_points(b, woman, bulk, o.coat == Coat::Tails);
    let body = path(&pts);
    let t = b.torso;
    let c = b.chest * bulk;
    let s = b.stoop;
    let k = 1.0 + 0.008 * breath;
    let back_shade = path(&[
        pts[pts.len() - 1],
        pts[pts.len() - 2],
        pts[pts.len() - 3],
        pts[pts.len() - 4],
        pts[pts.len() - 5],
        pts[pts.len() - 6],
        (-c * 0.18, 2.0),
        (-c * 0.16, -t * 0.4),
        (-c * 0.1, -t * 0.85),
    ]);
    let seams = format!(
        "M{} {} Q{} {} {} {} M{} -2 L{} -2",
        n(-c * 0.08), n(-t * 0.92), n(-c * 0.2), n(-t * 0.5), n(-c * 0.12), n(0.0),
        n(-c * 0.46), n(c * 0.4)
    );
    let detail: Svgr<'static> = match o.coat {
        Coat::Frock | Coat::Tails | Coat::Great | Coat::Jacket => {
            let front_x = |frac: f32| -> f32 {
                // x of the coat's front edge at height `frac` of the torso
                let a = c * 0.5 + 1.5 * s;
                let w = c * 0.47 + b.belly;
                if frac > 0.66 { lerp(c * 0.36, a, (1.0 - frac) / 0.34) } else { lerp(w, a, (frac - 0.38).max(0.0) / 0.28) }
            };
            let wedge = format!(
                "M{} {} L{} {} L{} {} L{} {} Z",
                n(front_x(0.86) - 0.6), n(-t * 0.86), n(front_x(0.86) - 4.2), n(-t * 0.84),
                n(front_x(0.4) - 2.4), n(-t * 0.36), n(front_x(0.4) - 0.4), n(-t * 0.38)
            );
            let lapel = format!(
                "M{} {} L{} {} L{} {} L{} {} L{} {} Z",
                n(4.0 + 5.0 * s), n(-t - 1.0), n(front_x(0.86) + 1.4), n(-t * 0.86), n(front_x(0.8) - 2.2), n(-t * 0.8),
                n(front_x(0.62) + 0.6), n(-t * 0.6), n(front_x(0.86) - 4.6), n(-t * 0.84)
            );
            let mut buttons = String::new();
            for i in 0..4 {
                let frac = 0.56 - i as f32 * 0.12;
                let x = front_x(frac.max(0.2)) - 1.4;
                let _ = write!(buttons, "M{} {} m-1.1 0 a1.1 1.1 0 1 0 2.2 0 a1.1 1.1 0 1 0 -2.2 0 ", n(x), n(-t * frac));
            }
            let mut wbuttons = String::new();
            for i in 0..4 {
                let frac = 0.78 - i as f32 * 0.1;
                let x = front_x(frac) - 2.2;
                let _ = write!(wbuttons, "M{} {} m-0.6 0 a0.6 0.6 0 1 0 1.2 0 a0.6 0.6 0 1 0 -1.2 0 ", n(x), n(-t * frac));
            }
            let chain = if o.chain {
                format!("M{} {} Q{} {} {} {}", n(front_x(0.5) - 2.4), n(-t * 0.5), n(c * 0.18), n(-t * 0.36), n(c * 0.08), n(-t * 0.44))
            } else {
                String::new()
            };
            let pocket = format!("M{} {} L{} {} L{} {} L{} {} Z", n(c * 0.02), n(-t * 0.24), n(c * 0.34), n(-t * 0.25), n(c * 0.33), n(-t * 0.17), n(c * 0.03), n(-t * 0.16));
            let cape = if o.coat == Coat::Great {
                let cape = path(&[(3.4, -t - 1.4), (c * 0.48, -t * 0.84), (c * 0.56, -t * 0.62), (c * 0.2, -t * 0.56), (-c * 0.36, -t * 0.58), (-c * 0.56, -t * 0.66), (-c * 0.44, -t + 2.6), (-4.6, -t - 2.4)]);
                svgr!(<g>
                    <path d={cape.clone()} fill={lit(o.coat_color, 0.05)} stroke={INK} stroke-width="0.9" />
                    <path d={cape} fill="url(#hatch-1)" opacity="0.3" />
                    <path d={format!("M{} {} q{} 4 {} 10 M{} {} q2 3 1 9", n(-c * 0.2), n(-t * 0.9), n(-c * 0.1), n(-c * 0.18), n(c * 0.2), n(-t * 0.88))} stroke={dark(o.coat_color, 0.4)} stroke-width="0.6" fill="none" />
                </g>)
            } else {
                Svgr::default()
            };
            let flower = o.flower.map_or_else(Svgr::default, |f| {
                let (fx, fy) = (front_x(0.8) - 1.0, -t * 0.79);
                svgr!(<g>
                    <circle cx={fx} cy={fy} r="2.2" fill={f.to_owned()} stroke={INK} stroke-width="0.45" />
                    <circle cx={fx - 0.6} cy={fy - 0.5} r="0.8" fill={lit(f, 0.4)} />
                    <path d={format!("M{} {} l-1.6 2.4", n(fx - 0.6), n(fy + 1.8))} stroke="#3f6b2a" stroke-width="0.7" />
                </g>)
            });
            svgr!(<g>
                <path d={wedge} fill={o.waistcoat.to_owned()} stroke={INK} stroke-width="0.6" />
                <path d={wbuttons} fill={o.buttons.to_owned()} />
                <path d={chain} fill="none" stroke={GOLD} stroke-width="0.7" stroke-dasharray="1 0.4" />
                <path d={lapel} fill={dark(o.coat_color, 0.12)} stroke={INK} stroke-width="0.7" stroke-linejoin="round" />
                <path d={pocket} fill={dark(o.coat_color, 0.08)} stroke={INK} stroke-width="0.6" />
                <path d={buttons} fill={o.buttons.to_owned()} stroke={INK} stroke-width="0.35" />
                {cape}
                {flower}
            </g>)
        }
        Coat::Outgrown => {
            let collar = path(&[(2.0, -t - 3.0), (c * 0.42, -t - 1.0), (c * 0.46, -t * 0.82), (c * 0.2, -t * 0.86), (-c * 0.2, -t * 0.94), (-c * 0.46, -t * 0.88), (-c * 0.3, -t - 2.0)]);
            let mut buttons = String::new();
            for (i, frac) in [0.66, 0.5, 0.34].iter().enumerate() {
                let x = c * 0.46 - 1.2;
                let r = if i == 1 { 1.5 } else { 1.1 };
                let _ = write!(buttons, "M{} {} m-{r} 0 a{r} {r} 0 1 0 {} 0 a{r} {r} 0 1 0 -{} 0 ", n(x), n(-t * frac), 2.0 * r, 2.0 * r);
            }
            let patch = format!("M{} {} l{} -0.8 l0.8 {} l{} 0.8 Z", n(-c * 0.36), n(-t * 0.38), n(c * 0.3), n(c * 0.3), n(-c * 0.3));
            let rope = format!("M{} {} Q{} {} {} {}", n(-c * 0.52), n(-t * 0.28), n(0.0), n(-t * 0.24), n(c * 0.5), n(-t * 0.28));
            svgr!(<g>
                <path d={patch.clone()} fill={lit(o.coat_color, 0.25)} stroke={INK} stroke-width="0.55" />
                <path d={patch} fill="none" stroke={INK} stroke-width="0.35" stroke-dasharray="0.9 0.9" transform="translate(0.8 0.8) scale(0.92)" />
                <path d={rope.clone()} fill="none" stroke="#8a7350" stroke-width="2.0" />
                <path d={rope} fill="none" stroke={INK} stroke-width="0.3" stroke-dasharray="1.2 0.8" />
                <path d={buttons} fill={o.buttons.to_owned()} stroke={INK} stroke-width="0.4" />
                <path d={collar} fill={dark(o.coat_color, 0.1)} stroke={INK} stroke-width="0.75" />
                <path d={format!("M{} {} l1.6 1.4 M{} {} l1.2 1.8", n(-c * 0.4), n(-t * 0.9), n(c * 0.3), n(-t * 0.9))} stroke={INK} stroke-width="0.4" />
            </g>)
        }
        Coat::Waistcoat => {
            let vest = path(&[(c * 0.3, -t * 0.88), (c * 0.48, -t * 0.66), (c * 0.46, -t * 0.3), (c * 0.42, -t * 0.12), (-c * 0.46, -t * 0.12), (-c * 0.48, -t * 0.5), (-c * 0.44, -t * 0.82), (-c * 0.2, -t * 0.92)]);
            let apron = path(&[(c * 0.36, -t * 0.82), (c * 0.5, -t * 0.6), (c * 0.52, -t * 0.2), (c * 0.5, 4.0), (c * 0.05, 4.0), (c * 0.05, -t * 0.8)]);
            let mut vb = String::new();
            for i in 0..4 {
                let _ = write!(vb, "M{} {} m-0.6 0 a0.6 0.6 0 1 0 1.2 0 a0.6 0.6 0 1 0 -1.2 0 ", n(c * 0.44), n(-t * (0.62 - i as f32 * 0.1)));
            }
            svgr!(<g>
                <path d={vest} fill={o.waistcoat.to_owned()} stroke={INK} stroke-width="0.75" />
                <path d={vb} fill={o.buttons.to_owned()} />
                <path d={apron.clone()} fill={o.extra.to_owned()} stroke={INK} stroke-width="0.8" />
                <path d={apron} fill="url(#hatch-1)" opacity="0.2" />
                <path d={format!("M{} {} L{} {}", n(c * 0.36), n(-t * 0.82), n(-c * 0.2), n(-t))} stroke={dark(o.extra, 0.3)} stroke-width="1.0" />
                <path d={format!("M{} {} q{} 2 0 6", n(c * 0.28), n(-t * 0.4), n(c * 0.06))} stroke={dark(o.extra, 0.4)} stroke-width="0.5" fill="none" />
            </g>)
        }
        Coat::Dress => {
            let apron = path(&[(c * 0.3, -t * 0.62), (c * 0.48, -t * 0.5), (c * 0.46, -t * 0.12), (c * 0.1, -t * 0.1), (c * 0.06, -t * 0.6)]);
            let shawl = path(&[(3.2, -t - 2.0), (c * 0.38, -t * 0.86), (c * 0.52, -t * 0.66), (c * 0.36, -t * 0.5), (c * 0.1, -t * 0.42), (-c * 0.3, -t * 0.4), (-c * 0.5, -t * 0.5), (-c * 0.5, -t * 0.74), (-c * 0.36, -t + 2.4), (-3.8, -t - 2.6)]);
            let fringe: String = (0..7)
                .map(|i| {
                    let u = i as f32 / 6.0;
                    let x = lerp(c * 0.1, -c * 0.5, u);
                    let y = lerp(-t * 0.42, -t * 0.5, u);
                    format!("M{} {} l-0.4 3 ", n(x), n(y))
                })
                .collect();
            svgr!(<g>
                <path d={apron} fill={o.extra.to_owned()} stroke={INK} stroke-width="0.6" />
                <path d={shawl.clone()} fill={o.waistcoat.to_owned()} stroke={INK} stroke-width="0.8" />
                <path d={shawl} fill="url(#hatch-1)" opacity="0.35" />
                <path d={fringe} stroke={dark(o.waistcoat, 0.3)} stroke-width="0.6" />
            </g>)
        }
        Coat::LongCoat => {
            let belt = format!("M{} {} L{} {} L{} {} L{} {} Z", n(-c * 0.5), n(-t * 0.3), n(c * 0.38), n(-t * 0.32), n(c * 0.38), n(-t * 0.24), n(-c * 0.5), n(-t * 0.22));
            let collar = path(&[(3.0, -t - 4.0), (c * 0.36, -t - 1.0), (c * 0.44, -t * 0.86), (c * 0.1, -t * 0.9), (-c * 0.36, -t * 0.92), (-c * 0.3, -t - 3.0)]);
            let mut buttons = String::new();
            for i in 0..4 {
                let _ = write!(buttons, "M{} {} m-0.9 0 a0.9 0.9 0 1 0 1.8 0 a0.9 0.9 0 1 0 -1.8 0 ", n(c * 0.34), n(-t * (0.72 - i as f32 * 0.14)));
            }
            svgr!(<g>
                <path d={belt} fill={dark(o.coat_color, 0.4)} stroke={INK} stroke-width="0.5" />
                <path d={format!("M{} {} l3 0 l0 2.6 l-3 0 Z", n(c * 0.14), n(-t * 0.31))} fill={o.buttons.to_owned()} stroke={INK} stroke-width="0.4" />
                <path d={buttons} fill={o.buttons.to_owned()} />
                <path d={collar} fill={dark(o.coat_color, 0.1)} stroke={INK} stroke-width="0.7" />
            </g>)
        }
        Coat::Nightshirt => {
            svgr!(<path d={format!("M{} {} Q{} {} {} {}", n(c * 0.3), n(-t * 0.9), n(c * 0.36), n(-t * 0.7), n(c * 0.3), n(-t * 0.5))} stroke={dark(o.coat_color, 0.3)} stroke-width="0.6" fill="none" />)
        }
    };
    let fill = match o.coat {
        Coat::Waistcoat => o.shirt,
        _ => o.coat_color,
    };
    svgr!(<g transform={format!("scale({k})")}>
        <path d={body.clone()} fill={fill.to_owned()} stroke={INK} stroke-width="1.0" stroke-linejoin="round" />
        <path d={back_shade} fill="url(#hatch-2)" opacity="0.32" />
        <path d={seams} fill="none" stroke={dark(fill, 0.4)} stroke-width="0.55" />
        {detail}
    </g>)
}

/// The skirt of a coat or a dress, in figure coordinates, hanging from the waist and swung
/// by the knees.
pub fn skirt(b: &Build, o: &Outfit, j: &Joints, lean: f32) -> Svgr<'static> {
    let t = b.torso;
    let c = b.chest;
    let to_fig = |p: P| {
        let q = lean_point(p, lean);
        (j.hip.0 + q.0, j.hip.1 + q.1)
    };
    let front_knee = if j.near_knee.0 > j.far_knee.0 { j.near_knee } else { j.far_knee };
    let back_knee = if j.near_knee.0 > j.far_knee.0 { j.far_knee } else { j.near_knee };
    let ground = j.near_ankle.1.max(j.far_ankle.1) + b.ankle;
    let fill = o.coat_color;
    let (pts, ragged): (Vec<P>, bool) = match o.coat {
        Coat::Frock | Coat::Great | Coat::Outgrown => {
            let drop = match o.coat {
                Coat::Great => 0.55,
                Coat::Outgrown => 0.2,
                _ => 0.08,
            };
            let hem_y = |k: P| k.1 + drop * b.shin;
            let wf = to_fig((c * 0.45, -t * 0.16));
            let wb = to_fig((-c * 0.48, -t * 0.16));
            let front = (front_knee.0 + 7.0 * b.limb + 4.0, hem_y(front_knee) + 3.0);
            let back = (back_knee.0.min(j.hip.0) - 13.0 * b.limb - 5.0, hem_y(back_knee) + 2.0);
            (vec![wb, (wb.0 - 3.0, (wb.1 + back.1) * 0.5), back, ((back.0 + front.0) * 0.5, front.1.max(back.1) + 1.5), front, (wf.0 + 1.0, (wf.1 + front.1) * 0.5), wf], o.coat == Coat::Outgrown)
        }
        Coat::Tails => {
            let ws = to_fig((c * 0.1, -t * 0.14));
            let wb = to_fig((-c * 0.48, -t * 0.16));
            let tail = (back_knee.0.min(j.hip.0) - 7.0, back_knee.1 - 2.0);
            let tail2 = (tail.0 + 10.0, tail.1 - 2.0);
            (vec![wb, (wb.0 - 3.0, (wb.1 + tail.1) * 0.5), tail, tail2, (j.hip.0 + 1.0, j.hip.1 + 4.0), ws], false)
        }
        Coat::Dress | Coat::LongCoat | Coat::Nightshirt => {
            let wf = to_fig((c * 0.42, -t * 0.14));
            let wb = to_fig((-c * 0.5, -t * 0.14));
            let front = (front_knee.0.max(j.near_ankle.0.max(j.far_ankle.0)) + 12.0 * b.limb, ground - b.ankle * 0.6);
            let back = (back_knee.0.min(j.near_ankle.0.min(j.far_ankle.0)) - 13.0 * b.limb, ground - b.ankle * 0.6);
            (vec![wb, (wb.0 - 4.0, (wb.1 + back.1) * 0.5), back, ((back.0 + front.0) * 0.5, ground - b.ankle * 0.3), front, (wf.0 + 3.0, (wf.1 + front.1) * 0.5), wf], false)
        }
        Coat::Waistcoat => {
            // the work apron hangs to the knee in front
            let wf = to_fig((c * 0.5, -t * 0.1));
            let wm = to_fig((c * 0.05, -t * 0.1));
            let hem = (front_knee.0 + 4.0, front_knee.1 + 4.0);
            let apron = path(&[wm, wf, (hem.0 + 2.0, (wf.1 + hem.1) * 0.5), hem, (hem.0 - 16.0 * b.limb, hem.1 + 1.0), (wm.0 - 1.0, (wm.1 + hem.1) * 0.5)]);
            return svgr!(<g>
                <path d={apron.clone()} fill={o.extra.to_owned()} stroke={INK} stroke-width="0.8" />
                <path d={apron} fill="url(#hatch-1)" opacity="0.18" />
            </g>);
        }
        Coat::Jacket => return Svgr::default(),
    };
    // straight-sided panels: waist, hem, waist, with a gentle bow to the sides
    let d = {
        let (wb, back, front, wf) = (pts[0], pts[2], pts[4], pts[pts.len() - 1]);
        if o.coat == Coat::Tails {
            let (tail, tail2, cut) = (pts[2], pts[3], pts[4]);
            format!(
                "M{} {} C{} {} {} {} {} {} L{} {} L{} {} L{} {} L{} {} C{} {} {} {} {} {} Z",
                n(wb.0), n(wb.1), n(wb.0 - 3.0), n(wb.1 + 10.0), n(tail.0 - 1.0), n(tail.1 - 14.0), n(tail.0), n(tail.1),
                n(tail.0 + 4.4), n(tail.1 - 3.0), n(tail.0 + 5.6), n(tail.1 + 0.5), n(tail2.0), n(tail2.1),
                n(cut.0 - 1.0), n(cut.1 - 4.0), n(cut.0 + 1.0), n(cut.1 - 10.0), n(wf.0 - 3.0), n(wf.1 + 6.0), n(wf.0), n(wf.1)
            )
        } else {
            format!(
                "M{} {} C{} {} {} {} {} {} Q{} {} {} {} C{} {} {} {} {} {} Z",
                n(wb.0), n(wb.1), n(wb.0 - 3.0), n(lerp(wb.1, back.1, 0.4)), n(back.0 + 1.5), n(lerp(wb.1, back.1, 0.75)), n(back.0), n(back.1),
                n((back.0 + front.0) * 0.5), n(back.1.max(front.1) + 1.2), n(front.0), n(front.1),
                n(front.0 - 1.0), n(lerp(wf.1, front.1, 0.7)), n(wf.0 + 2.5), n(lerp(wf.1, front.1, 0.35)), n(wf.0), n(wf.1)
            )
        }
    };
    let mut folds = String::new();
    let (wb, wf) = (pts[0], pts[pts.len() - 1]);
    let (hb, hf) = if o.coat == Coat::Tails { (pts[2], pts[3]) } else { (pts[2], pts[4]) };
    let dress = matches!(o.coat, Coat::Dress | Coat::LongCoat | Coat::Nightshirt);
    let fold_count = if dress { 4 } else { 2 };
    for i in 1..fold_count {
        // coats drape in a fold or two behind; dresses fall in several
        let u = if dress { i as f32 / fold_count as f32 } else { 0.16 + 0.14 * i as f32 };
        let x0 = lerp(wb.0, wf.0, u);
        let y0 = lerp(wb.1, wf.1, u) + if dress { 6.0 } else { 14.0 };
        let x1 = lerp(hb.0, hf.0, u);
        let y1 = lerp(hb.1, hf.1, u) - 1.5;
        let _ = write!(folds, "M{} {} Q{} {} {} {} ", n(x0), n(y0), n((x0 + x1) * 0.5 + 1.2), n((y0 + y1) * 0.5), n(x1), n(y1));
    }
    let fray = if ragged {
        let (a, z) = (pts[2], pts[4]);
        let mut f = format!("M{} {}", n(a.0), n(a.1));
        for i in 1..10 {
            let u = i as f32 / 10.0;
            let _ = write!(f, " L{} {}", n(lerp(a.0, z.0, u)), n(lerp(a.1, z.1, u) + if i % 2 == 0 { 0.0 } else { 2.2 }));
        }
        svgr!(<path d={f} fill="none" stroke={INK} stroke-width="0.5" />)
    } else {
        Svgr::default()
    };
    let skirt_fill = match o.coat {
        Coat::Dress | Coat::LongCoat => {
            if o.coat == Coat::Dress { o.skirt } else { fill }
        }
        _ => fill,
    };
    let apron = if o.coat == Coat::Dress {
        let wf = to_fig((c * 0.46, -t * 0.12));
        let wm = to_fig((c * 0.04, -t * 0.12));
        let hem = (pts[4].0 - 2.0, pts[4].1 - 10.0);
        let ap = path(&[wm, wf, (hem.0 + 1.0, (wf.1 + hem.1) * 0.5), hem, (hem.0 - 14.0 * b.limb, hem.1 + 0.6), (wm.0, (wm.1 + hem.1) * 0.5)]);
        svgr!(<path d={ap} fill={o.extra.to_owned()} stroke={INK} stroke-width="0.6" />)
    } else {
        Svgr::default()
    };
    // the outline leaves the waist open so the skirt runs on from the torso without a seam
    let open = d.trim_end_matches(" Z").to_owned();
    svgr!(<g>
        <path d={d.clone()} fill={skirt_fill.to_owned()} />
        <path d={d} fill="url(#hatch-1)" opacity="0.22" />
        <path d={open} fill="none" stroke={INK} stroke-width="1.0" stroke-linejoin="round" />
        <path d={folds} fill="none" stroke={dark(skirt_fill, 0.4)} stroke-width="0.6" stroke-linecap="round" />
        {apron}
        {fray}
    </g>)
}

/// Collar and cravat, scarf or neckerchief, drawn over the neck (torso coordinates).
pub fn neckwear(b: &Build, o: &Outfit) -> Svgr<'static> {
    let t = b.torso;
    let s = b.stoop;
    let (nx, ny) = (2.8 + 5.0 * s, -t - 3.0);
    match o.coat {
        Coat::Frock | Coat::Tails | Coat::Jacket | Coat::Waistcoat => {
            let collar = format!("M{} {} L{} {} L{} {} L{} {} Z", n(nx - 6.0), n(ny + 1.0), n(nx + 1.6), n(ny - 3.6), n(nx + 4.0), n(ny + 0.4), n(nx - 1.0), n(ny + 3.4));
            let cravat = format!(
                "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
                n(nx - 1.0), n(ny + 0.4), n(nx + 3.6), n(ny - 1.0), n(nx + 6.0), n(ny + 2.6), n(nx + 4.6), n(ny + 6.4),
                n(nx + 3.6), n(ny + 8.8), n(nx + 1.2), n(ny + 6.6), n(nx - 1.0), n(ny + 0.4)
            );
            let pin = if o.chain && o.coat == Coat::Tails {
                svgr!(<circle cx={nx + 3.6} cy={ny + 3.8} r="0.9" fill={GOLD} stroke={INK} stroke-width="0.3" />)
            } else {
                Svgr::default()
            };
            svgr!(<g>
                <path d={collar} fill={o.shirt.to_owned()} stroke={INK} stroke-width="0.6" />
                <path d={cravat} fill={o.neck.to_owned()} stroke={INK} stroke-width="0.6" />
                <path d={format!("M{} {} q1.6 1 2 3", n(nx + 1.4), n(ny + 1.6))} stroke={dark(o.neck, 0.4)} stroke-width="0.4" fill="none" />
                {pin}
            </g>)
        }
        Coat::Outgrown | Coat::Great | Coat::LongCoat => {
            let wrap = format!(
                "M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
                n(nx - 9.0), n(ny + 1.0), n(nx - 4.0), n(ny - 3.6), n(nx + 4.0), n(ny - 3.0), n(nx + 5.6), n(ny + 1.6),
                n(nx + 6.4), n(ny + 4.6), n(nx + 1.0), n(ny + 6.0), n(nx - 3.0), n(ny + 5.0),
                n(nx - 6.0), n(ny + 4.6), n(nx - 9.6), n(ny + 4.0), n(nx - 9.0), n(ny + 1.0)
            );
            let tail = if o.coat == Coat::Outgrown {
                svgr!(<path d={format!("M{} {} l-4 10 l3 0.6 l3 -9.6 Z", n(nx - 6.0), n(ny + 3.0))} fill={o.neck.to_owned()} stroke={INK} stroke-width="0.5" />)
            } else {
                Svgr::default()
            };
            svgr!(<g>
                {tail}
                <path d={wrap} fill={o.neck.to_owned()} stroke={INK} stroke-width="0.6" />
                <path d={format!("M{} {} q4 -2 9 0 M{} {} q4 -1 8 1", n(nx - 7.0), n(ny + 1.6), n(nx - 6.4), n(ny + 3.6))} stroke={dark(o.neck, 0.35)} stroke-width="0.4" fill="none" />
            </g>)
        }
        Coat::Dress => Svgr::default(),
        Coat::Nightshirt => {
            svgr!(<path d={format!("M{} {} L{} {} L{} {} Z", n(nx - 4.0), n(ny + 1.0), n(nx + 2.4), n(ny - 1.6), n(nx + 1.0), n(ny + 4.0))} fill={o.coat_color.to_owned()} stroke={INK} stroke-width="0.5" />)
        }
    }
}
