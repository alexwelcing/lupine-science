//! MATERIAL EXPECTATIONS: or, the personal history of Thallium Fenn, foundling.
//!
//! A short film in eleven scenes, drawn as the engraved plates of a Victorian novel. Each
//! chapter opens on a chapter card, dissolves to its plate and is narrated line by line;
//! the timings come from `narration.rs`, which `tools/narrate.py` writes from the script.
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, Ducking, FFramesContext, Frame,
    Overlap, Scene, Scenes, Svgr, Video, include_media_dir, svgr,
};

pub mod book;
pub mod figures;
pub mod lattice;
pub mod narration;
pub mod scenery;
pub mod scenes;
pub mod style;

use narration::{LEAD_IN, SceneTiming, TOTAL_SECONDS};
use style::*;

// Every file of `media/` is embedded into the binary. Fonts are used by family name.
include_media_dir!(pub struct FilmMedia, "media");

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;

/// What a chapter's art function gets for one frame.
#[derive(Debug, Clone, Copy)]
pub struct Art {
    /// Seconds since the scene started (its dissolve included).
    pub t: f32,
    pub timing: &'static SceneTiming,
    /// Frame index within the whole film, for flicker.
    pub global_frame: usize,
}

impl Art {
    /// Start of narration line `i`, in scene seconds.
    pub fn beat(&self, i: usize) -> f32 {
        book::beat(self.timing, i)
    }

    /// End of narration line `i`, in scene seconds.
    pub fn beat_end(&self, i: usize) -> f32 {
        book::beat_end(self.timing, i)
    }

    /// Seconds since narration line `i` started (negative before).
    pub fn since(&self, i: usize) -> f32 {
        self.t - self.beat(i)
    }
}

/// A narrated chapter: card, plate and captions.
pub struct Chapter {
    pub timing: &'static SceneTiming,
    /// The chapter's element on the card: number, symbol, name.
    pub tile: (u32, &'static str, &'static str),
    pub art: fn(&Art) -> Svgr<'static>,
    /// How gilded the plate border is at scene second `t`.
    pub gilt: fn(f32) -> f32,
}

impl std::fmt::Debug for Chapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.timing.id)
    }
}

fn no_gilt(_: f32) -> f32 {
    0.0
}

impl Scene for Chapter {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(self.timing.length - self.timing.overlap)
    }

    fn overlap(&self) -> Overlap {
        Overlap::Previous(self.timing.overlap)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([AudioTrack::new(self.timing.audio, Second(LEAD_IN)..Eof)
            .voice()
            .highpass(70.0)
            .normalize_lufs(-17.0)])
    }

    fn name(&self) -> &'static str {
        self.timing.id
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let fade = book::scene_fade(t, self.timing, false);
        let (start, dur) = book::card_to_plate(self.timing);
        let card_opacity = 1.0 - ramp(t, start, dur);
        let plate_opacity = ramp(t, start, dur);
        let card = if card_opacity > 0.001 {
            svgr!(<g opacity={card_opacity}>{book::chapter_card(t, self.timing, self.tile)}</g>)
        } else {
            Svgr::default()
        };
        let plate = if plate_opacity > 0.001 {
            let art = Art { t, timing: self.timing, global_frame: frame.global_index };
            let texture = ctx.get_image("paper.jpg").map_or_else(Svgr::default, |image| {
                svgr!(<image href={image.href()} x={-PLATE_X} y={-PLATE_Y} width="1920" height="1080" opacity="0.6" style="mix-blend-mode:multiply" />)
            });
            book::plate((self.art)(&art), plate_opacity, (self.gilt)(t), texture)
        } else {
            Svgr::default()
        };
        let captions = book::captions(&mut frame, ctx, self.timing.lines, t, INK);
        svgr!(<g opacity={fade}>{card}{plate}{captions}</g>)
    }
}

/// The film.
pub struct Film<'a> {
    pub media: &'a FilmMedia,
    title: scenes::title::TitleScene,
    chapters: Vec<Chapter>,
    coda: scenes::coda::Coda,
    credits: scenes::coda::Credits,
}

impl<'a> Film<'a> {
    pub fn new(media: &'a FilmMedia) -> Self {
        Self {
            media,
            title: scenes::title::TitleScene,
            chapters: scenes::chapters(),
            coda: scenes::coda::Coda,
            credits: scenes::coda::Credits,
        }
    }
}

impl std::fmt::Debug for Film<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Material Expectations")
    }
}

impl Chapter {
    pub fn new(
        timing: &'static SceneTiming,
        tile: (u32, &'static str, &'static str),
        art: fn(&Art) -> Svgr<'static>,
    ) -> Self {
        Self { timing, tile, art, gilt: no_gilt }
    }

    pub fn gilt(mut self, gilt: fn(f32) -> f32) -> Self {
        self.gilt = gilt;
        self
    }
}

impl Video for Film<'_> {
    const FPS: usize = 24;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Auto
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([AudioTrack::new("score.ogg", Second(0.0)..Eof)
            .gain_db(-2.0)
            .fade_out(3.0)
            .duck(Ducking { depth_db: -9.0, attack: 0.5, hold: 0.4, release: 1.4, merge_gap: 2.0 })])
    }

    fn define_scenes(&self) -> Scenes<'_> {
        let mut list: Vec<&dyn Scene> = vec![&self.title];
        for chapter in &self.chapters {
            list.push(chapter);
        }
        list.push(&self.coda);
        list.push(&self.credits);
        Scenes::from(list)
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let paper = ctx.get_image("paper.jpg").map_or_else(Svgr::default, |image| {
            svgr!(<image href={image.href()} x="0" y="0" width="1920" height="1080" />)
        });
        let black = 1.0 - ramp(t, 0.2, 2.2) * (1.0 - ramp(t, TOTAL_SECONDS - 3.0, 2.8));
        svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                {book::defs()}
                {paper}
                {ctx.render_scenes(&frame)}
                <rect x="0" y="0" width="1920" height="1080" fill="url(#vignette)" />
                <rect x="0" y="0" width="1920" height="1080" fill="#000000" opacity={black} />
            </svg>
        )
    }
}
