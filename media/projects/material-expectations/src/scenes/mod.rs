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

/// The cast's model sheet (or `faces`, or a settings gallery: `land`, `shop`, `street`),
/// shown in place of the first section when the environment variable `FILM_SHEET` is set:
/// `FILM_SHEET=1 cargo run --release -- frame ch01@5s`.
fn sheet(a: &crate::Art) -> fframes::Svgr<'static> {
    match std::env::var("FILM_SHEET").as_deref() {
        Ok("faces") => crate::cast::people::face_sheet(a.t),
        Ok("land") => crate::sets::land::gallery(a.t),
        Ok("shop") => crate::sets::shop::gallery(a.t),
        Ok("street") => crate::sets::street::gallery(a.t),
        _ => crate::cast::people::model_sheet(a.t),
    }
}

/// The ten sections of the story, told without breaks.
pub fn chapters() -> Vec<Chapter> {
    let first: fn(&crate::Art) -> fframes::Svgr<'static> = if std::env::var_os("FILM_SHEET").is_some() { sheet } else { ch01::art };
    vec![
        Chapter::new(&timing::CH01, first),
        Chapter::new(&timing::CH02, ch02::art),
        Chapter::new(&timing::CH03, ch03::art),
        Chapter::new(&timing::CH04, ch04::art),
        Chapter::new(&timing::CH05, ch05::art),
        Chapter::new(&timing::CH06, ch06::art),
        Chapter::new(&timing::CH07, ch07::art),
        Chapter::new(&timing::CH08, ch08::art),
        Chapter::new(&timing::CH09, ch09::art),
        Chapter::new(&timing::CH10, ch10::art).last(),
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
