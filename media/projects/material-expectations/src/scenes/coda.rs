//! After the last chapter: the green line becomes the whole spectrum, a note on the
//! element, and the credits.
use crate::book;
use crate::narration::{CODA, CREDITS};
use crate::style::*;
use fframes::{Duration, FFramesContext, Frame, Overlap, Scene, Svgr, svgr};

#[derive(Debug)]
pub struct Coda;

impl Scene for Coda {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(CODA.length - CODA.overlap)
    }

    fn overlap(&self) -> Overlap {
        Overlap::Previous(CODA.overlap)
    }

    fn name(&self) -> &'static str {
        "coda"
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let fade = book::scene_fade(t, &CODA, false);
        // a spectroscope's dark band; the single green line, then the words
        let band = ramp(t, 0.2, 1.6);
        let line = ease_out(progress(t, 1.0, 2.6));
        let words = ramp(t, 3.2, 1.6);
        let finis = ramp(t, 8.6, 1.4);
        let flicker = 0.92 + 0.08 * noise(t * 6.0, 3);
        svgr!(<g opacity={fade}>
            <g opacity={band}>
                <rect x="160" y="196" width="1600" height="150" fill={NIGHT} />
                <rect x="160" y="196" width="1600" height="150" fill="url(#hatch-h2)" opacity="0.4" />
                <rect x="160" y="196" width="1600" height="150" fill="none" stroke={INK} stroke-width="3" />
                <text x="160" y="380" font-family={SERIF_SC} font-size="22" letter-spacing="3" fill={INK_SOFT}>"400 nm"</text>
                <text x="1760" y="380" text-anchor="end" font-family={SERIF_SC} font-size="22" letter-spacing="3" fill={INK_SOFT}>"700 nm"</text>
                <text x="1062" y="380" text-anchor="middle" font-family={SERIF_SC} font-size="22" letter-spacing="3" fill={INK_SOFT}>"535 nm"</text>
            </g>
            <g opacity={flicker}>
                {book::green_line_vertical(1062.0, 271.0, 150.0 * line, line)}
            </g>
            <g opacity={words}>
                <text x="960" y="500" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="44" fill={INK}>"In 1861, the year Great Expectations was published,"</text>
                <text x="960" y="562" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="44" fill={INK}>"William Crookes saw a single bright green line in a flame,"</text>
                <text x="960" y="624" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="44" fill={INK}>"and named the new element from the Greek thallos:"</text>
                <text x="960" y="700" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="54" fill={INK}>"a green shoot."</text>
            </g>
            <g opacity={finis}>
                {book::rule(960.0, 790.0, 120.0, INK, 1.0)}
                <text x="960" y="880" text-anchor="middle" font-family={DISPLAY_SC} font-size="64" letter-spacing="14" fill={INK}>"Finis"</text>
            </g>
        </g>)
    }
}

#[derive(Debug)]
pub struct Credits;

impl Scene for Credits {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(CREDITS.length - CREDITS.overlap)
    }

    fn overlap(&self) -> Overlap {
        Overlap::Previous(CREDITS.overlap)
    }

    fn name(&self) -> &'static str {
        "credits"
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let fade = book::scene_fade(t, &CREDITS, true);
        let row = |i: usize| ramp(t, 0.6 + i as f32 * 0.35, 1.0);
        let entries: [(&str, &str); 6] = [
            ("Written, drawn and timed in code", "a Rust program; every frame is an SVG"),
            ("Built with", "FFrames 1.4.4"),
            ("The narrator", "a synthesized voice: Kokoro-82M, \u{201c}George\u{201d}"),
            ("The score", "original, synthesized note by note"),
            ("Type", "IM FELL by Igino Marini · Pinyon Script · UnifrakturMaguntia · Space Mono"),
            ("The paper", "generated, and as old as you like"),
        ];
        let rows: Vec<Svgr> = entries
            .iter()
            .enumerate()
            .map(|(i, (label, value))| {
                let y = 360.0 + i as f32 * 78.0;
                let o = row(i + 1);
                svgr!(<g opacity={o}>
                    <text x="960" y={y} text-anchor="middle" font-family={SERIF_SC} font-size="24" letter-spacing="4" fill={INK_SOFT}>{label.to_string()}</text>
                    <text x="960" y={y + 36.0} text-anchor="middle" font-family={SERIF} font-style="italic" font-size="34" fill={INK}>{value.to_string()}</text>
                </g>)
            })
            .collect();
        let note = ramp(t, 4.0, 1.4);
        svgr!(<g opacity={fade}>
            <g opacity={row(0)}>
                <text x="960" y="200" text-anchor="middle" font-family={DISPLAY_SC} font-size="70" letter-spacing="10" fill={INK}>"Material Expectations"</text>
                {book::rule(960.0, 250.0, 260.0, INK, 1.0)}
            </g>
            {rows}
            <g opacity={note}>
                <text x="960" y="900" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="30" fill={INK_SOFT}>"All persons in this history are fictitious. Most of its materials are real research;"</text>
                <text x="960" y="942" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="30" fill={INK_SOFT}>"the room-temperature superconductor is still a dream, and still being weighed."</text>
            </g>
        </g>)
    }
}
