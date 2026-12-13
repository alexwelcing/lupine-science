#[cfg(all(
    not(test),
    feature = "dynamic-linking",
    any(target_os = "macos", target_os = "linux"), not(target_feature = "crt-static"),
))]
use fframes_dylib as _;
use fframes::cli::clap; // the derive below expands to `clap::...`
use fframes::{AudioMixOptions, EncoderOptions, LimiterOptions, RenderOptions, StaticMediaProvider, cli};
use material_expectations::{Film, FilmMedia};
use std::process::ExitCode;

/// The film has no flags of its own; see `cargo run --release -- --help` for the standard
/// commands of `fframes::cli` (render, frame, strip, inspect, audio, timeline, ...).
#[derive(Debug, clap::Args)]
struct FilmArgs {}

fn main() -> ExitCode {
    let args = cli::parse::<FilmArgs>();
    let media = FilmMedia::prepare().expect("media");
    let film = Film::new(&media);

    cli::new(
        &film,
        RenderOptions {
            media: Some(&media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                codec_params: Some(&[("crf", "19"), ("preset", "medium"), ("tune", "animation")]),
                ..Default::default()
            },
            // The narration sits at about -17 LUFS; lift the master to about -15 LUFS and let
            // the limiter keep the peaks under -1 dBFS.
            audio_mix: AudioMixOptions {
                master_gain_db: 2.0,
                limiter: Some(LimiterOptions { ceiling_db: -1.6, ..Default::default() }),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .args(args)
    .run()
}
