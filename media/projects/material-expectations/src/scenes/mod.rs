//! The scenes of the film, in order.
use crate::narration as timing;
use crate::Chapter;

pub mod ch01;
pub mod ch02;
pub mod ch03;
pub mod ch04;
pub mod ch05;
pub mod ch06;
pub mod ch07;
pub mod ch08;
pub mod ch09;
pub mod ch10;
pub mod coda;
pub mod title;

/// The ten chapters. Each card carries an element that belongs to its chapter.
pub fn chapters() -> Vec<Chapter> {
    vec![
        Chapter::new(&timing::CH01, (81, "Tl", "Thallium"), ch01::art),
        Chapter::new(&timing::CH02, (27, "Co", "Cobalt"), ch02::art),
        Chapter::new(&timing::CH03, (14, "Si", "Silicon"), ch03::art),
        Chapter::new(&timing::CH04, (6, "C", "Carbon"), ch04::art),
        Chapter::new(&timing::CH05, (11, "Na", "Sodium"), ch05::art),
        Chapter::new(&timing::CH06, (79, "Au", "Gold"), ch06::art).gilt(ch06::gilt),
        Chapter::new(&timing::CH07, (7, "N", "Nitrogen"), ch07::art),
        Chapter::new(&timing::CH08, (82, "Pb", "Lead"), ch08::art),
        Chapter::new(&timing::CH09, (41, "Nb", "Niobium"), ch09::art),
        Chapter::new(&timing::CH10, (81, "Tl", "Thallium"), ch10::art),
    ]
}

/// Opacity of a shot that dissolves in over `fade` seconds ending at `start` and is cut
/// away at `end`, once the next shot (drawn over it, opaque) has fully dissolved in.
/// `None` when the shot is not on screen, so it is not drawn at all.
pub fn shot(t: f32, start: f32, end: f32, fade: f32) -> Option<f32> {
    if t >= end || t < start - fade {
        return None;
    }
    Some(if start <= 0.0 { 1.0 } else { crate::style::ramp(t, start - fade, fade) })
}

/// Draws the shots that are on screen at `t`, oldest first, each at its opacity.
pub fn cut(t: f32, shots: &[(f32, fn(f32, &crate::Art) -> fframes::Svgr<'static>)], fade: f32, art: &crate::Art) -> fframes::Svgr<'static> {
    let mut out = Vec::new();
    for (i, (start, draw)) in shots.iter().enumerate() {
        let end = shots.get(i + 1).map_or(f32::INFINITY, |(next, _)| *next);
        if let Some(opacity) = shot(t, *start, end, fade) {
            let body = draw(t, art);
            out.push(fframes::svgr!(<g opacity={opacity}>{body}</g>));
        }
    }
    fframes::Svgr::from(out)
}
