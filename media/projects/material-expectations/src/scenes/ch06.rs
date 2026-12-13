//! Chapter 06 (placeholder plate until the art is drawn).
use crate::scenery::*;
use crate::style::*;
use crate::Art;
use fframes::{Svgr, svgr};

pub fn art(a: &Art) -> Svgr<'static> {
    svgr!(<g>
        {sky("sky-smog", 0.3)}
        <text x="810" y="400" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="40" fill={INK}>{format!("Plate {} · {:.1}s", "06", a.t)}</text>
    </g>)
}

pub fn gilt(_t: f32) -> f32 {
    0.0
}
