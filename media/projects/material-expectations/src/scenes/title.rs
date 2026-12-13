//! The title page, read aloud.
use crate::book;
use crate::narration::{LEAD_IN, TITLE};
use crate::style::*;
use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Duration, FFramesContext, Frame, Scene, Svgr, svgr};

#[derive(Debug)]
pub struct TitleScene;

impl Scene for TitleScene {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(TITLE.length)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([AudioTrack::new(TITLE.audio, Second(LEAD_IN)..Eof)
            .voice()
            .highpass(70.0)
            .normalize_lufs(-17.0)])
    }

    fn name(&self) -> &'static str {
        "title"
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let fade = book::scene_fade(t, &TITLE, false);
        let a = ramp(t, LEAD_IN - 0.4, 1.4);
        let b = ramp(t, LEAD_IN + 2.0, 1.3);
        let c = ramp(t, TITLE.heading_end - 1.8, 1.2);
        let d = ramp(t, TITLE.heading_end - 0.6, 1.4);
        let pulse = 0.35 + 0.25 * (t * 1.4).sin();
        let tile_glow = ramp(t, 0.4, 2.0) * pulse;
        let spread = 0.82 + 0.18 * ease_out(a);
        svgr!(<g opacity={fade}>
            {book::element_tile(905.0, 58.0, 110.0, 81, "Tl", "Thallium", INK, tile_glow)}
            <g opacity={a}>
                <text x="960" y="318" text-anchor="middle" font-family={DISPLAY_SC} font-size="122" letter-spacing={12.0 * spread} fill={INK}>"Material"</text>
                <text x="960" y="446" text-anchor="middle" font-family={DISPLAY_SC} font-size="122" letter-spacing={12.0 * spread} fill={INK}>"Expectations"</text>
            </g>
            {book::rule(960.0, 500.0, 300.0 * a, INK, a)}
            <g opacity={b}>
                <text x="960" y="572" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="46" fill={INK_SOFT}>"or,"</text>
                <text x="960" y="646" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="58" fill={INK}>"The Personal History of Thallium Fenn, Foundling,"</text>
            </g>
            <text x="960" y="722" text-anchor="middle" font-family={SERIF} font-style="italic" font-size="46" fill={INK} opacity={c}>"Written by Himself."</text>
            <g opacity={d}>
                {book::rule(960.0, 790.0, 110.0, INK_SOFT, 1.0)}
                <text x="960" y="862" text-anchor="middle" font-family={SERIF_SC} font-size="29" letter-spacing="5" fill={INK_SOFT}>"In Ten Chapters, with Illustrations"</text>
                <text x="960" y="912" text-anchor="middle" font-family={SERIF_SC} font-size="25" letter-spacing="5" fill={INK_SOFT}>"London · MMLXXIV"</text>
            </g>
        </g>)
    }
}
