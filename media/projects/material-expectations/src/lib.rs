//! MATERIAL EXPECTATIONS: or, the personal history of Thallium Fenn, foundling.
//!
//! A short film drawn as the engraved plates of a Victorian novel and told without chapter
//! breaks: after the title page each section's plate dissolves into the next under one book
//! frame, narrated line by line. The timings come from `narration.rs`, which
//! `tools/narrate.py` writes from the script.
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, Ducking, FFramesContext, Frame,
    Overlap, Scene, Scenes, Svgr, Video, include_media_dir, svgr,
};

pub mod book;
pub mod cast;
pub mod figures;
pub mod lattice;
pub mod narration;
pub mod scenery;
pub mod scenes;
pub mod sets;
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

/// A narrated section of the story: its plate and its captions. Sections follow one another
/// without breaks; each new plate dissolves in over the last one.
pub struct Chapter {
    pub timing: &'static SceneTiming,
    pub art: fn(&Art) -> Svgr<'static>,
    /// The last section dissolves out to the coda instead of being covered by a plate.
    pub last: bool,
}

impl std::fmt::Debug for Chapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.timing.id)
    }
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
        // The plate dissolves in over the one before it, which stays opaque underneath until
        // it ends; only the last one fades out, to the coda.
        let fade_in = ramp(t, 0.0, self.timing.overlap);
        let fade_out = if self.last {
            1.0 - ramp(t, self.timing.length - narration::XFADE, narration::XFADE)
        } else {
            1.0
        };
        let art = Art { t, timing: self.timing, global_frame: frame.global_index };
        let texture = ctx.get_image("paper.jpg").map_or_else(Svgr::default, |image| {
            svgr!(<image href={image.href()} x={-PLATE_X} y={-PLATE_Y} width="1920" height="1080" opacity="0.6" style="mix-blend-mode:multiply" />)
        });
        let plate = book::plate_content((self.art)(&art), fade_in * fade_out, texture);
        let captions = book::captions(&mut frame, ctx, self.timing.lines, t, INK);
        svgr!(<g>{plate}{captions}</g>)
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
    pub fn new(timing: &'static SceneTiming, art: fn(&Art) -> Svgr<'static>) -> Self {
        Self { timing, art, last: false }
    }

    pub fn last(mut self) -> Self {
        self.last = true;
        self
    }
}

/// How much of the book frame shows at film second `t`: it comes in with the first section
/// and leaves with the last.
fn frame_opacity(t: f32) -> f32 {
    use narration::{CH01, CODA};
    ramp(t, CH01.start, CH01.overlap) * (1.0 - ramp(t, CODA.start, CODA.overlap))
}

/// How gilded the frame is: Mr. Glister's section turns it to gold.
fn gilt(t: f32) -> f32 {
    use narration::{CH06, CH07};
    if t < CH06.start {
        return 0.0;
    }
    scenes::ch06::gilt(t - CH06.start) * (1.0 - ramp(t, CH07.start, CH07.overlap + 0.6))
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
        let opacity = frame_opacity(t);
        let frame_svg = if opacity > 0.001 {
            book::plate_frame(opacity, gilt(t))
        } else {
            Svgr::default()
        };
        svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" width={WIDTH} height={HEIGHT} viewBox="0 0 1920 1080">
                {book::defs()}
                {paper}
                {ctx.render_scenes(&frame)}
                {frame_svg}
                <rect x="0" y="0" width="1920" height="1080" fill="url(#vignette)" />
                <rect x="0" y="0" width="1920" height="1080" fill="#000000" opacity={black} />
            </svg>
        )
    }
}
