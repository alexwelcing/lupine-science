# Material Expectations

A short film, about eight and a half minutes long: *Material Expectations, or, The
Personal History of Thallium Fenn, Foundling. Written by Himself.* It is a coming-of-age
story in the manner of Dickens. A foundling, named by a municipal algorithm after a
poison, grows up picking dead batteries on the Heap at Erith in the 2030s. He is
apprenticed to an assayer who tests the crystals that machines dream up, and as the
world is remade by new materials he learns to write every failure down.

The film is drawn and animated entirely in code with
[FFrames](https://fframes.studio) 1.4.4, a Rust video framework: every frame is an SVG
tree, rasterised and encoded to H.264/AAC by the FFrames renderer. Nothing in it is a
generated image. The narration is a synthesized voice and the score is synthesized note
by note; both are disclosed in the credits.

[`SCREENPLAY.md`](SCREENPLAY.md) has the whole text, the shots and the cast. The story
runs straight through, in ten sections that dissolve into one another, with no chapter
cards.

## Layout

| path | what |
| --- | --- |
| `src/lib.rs` | the `Video`: scene list, page and vignette, the narrated `Chapter` scene |
| `src/scenes/` | the title page, one file per section (its plate, shot by shot), coda and credits; the later sections borrow a few helpers from `ch07.rs` and `ch08.rs` |
| `src/book.rs` | paper, engraving patterns and glows, plate frame, captions, the title page's element tile |
| `src/cast/` | the detailed cast: a jointed skeleton with poses (`rig`), faces in profile (`face`), clothes, hands and boots (`wear`), and the people of the story (`people`) |
| `src/sets/` | detailed settings: Lime Street and Mr. Thrum's shop (`street`, `shop`), and land, water, skies and cities (`land`) |
| `src/scenery.rs` | skies, weather, water, reeds, smoke, skylines, wind turbines, the Heap |
| `src/lattice.rs` | crystal lattices in perspective, and the little lattices the machines dream |
| `src/narration.rs` | **generated**: scene lengths and caption cues from the narration |
| `script/narration.json` | the narration text: the source of the story |
| `script/layout.json` | **generated**: the timeline in seconds, read by the score |
| `script/material-expectations.en.srt` | **generated**: subtitles for the whole film |
| `tools/narrate.py` | synthesizes the narration and writes the three generated files |
| `tools/score.py` | synthesizes the score against `script/layout.json` |
| `tools/textures.py` | the paper texture |
| `media/` | everything embedded into the binary: fonts, textures, narration, score |

## Render it

Requirements: Rust 1.100 or newer, `nasm`, `clang`, `pkg-config` and `libx264-dev` to
compile FFmpeg into the binary, and the `ffmpeg` command for the audio tools.
`.cargo/config.toml` sets `FFMPEG_FORCE_BUILD=1`: the prebuilt FFmpeg that
`ffmpeg-sys-fframes` downloads links x264 ABI 163, while Ubuntu 24.04 ships ABI 164. The
first build compiles FFmpeg once, which takes about ten minutes.

```sh
cargo run --release -- timeline              # scenes, durations, audio tracks
cargo run --release -- frame "ch03@30s"      # one frame to frames/
cargo run --release -- strip ch05 -n 12      # a contact sheet of a section
cargo run --release -- audio analyze         # loudness and peaks of the mix
cargo run --release -- render -o material-expectations.mp4
FILM_SHEET=1 cargo run --release -- frame ch01@5s   # the cast's model sheet
FILM_SHEET=faces cargo run --release -- frame ch01@5s   # their faces, large
FILM_SHEET=shop cargo run --release -- frame ch01@5s    # a settings gallery: shop, street or land
```

The film is 12,183 frames (1920 x 1080, 24 fps, 8 min 28 s). With the CPU backend it
renders in about 16 minutes on four cores, to a 273 MB H.264/AAC file.

## Change it

The audio and the timeline are generated, in this order:

```sh
python3 tools/narrate.py --model-dir <kokoro-model>   # narration, narration.rs, layout, SRT
python3 tools/narrate.py --captions-only              # only new caption cuts
python3 tools/score.py                                # media/score.ogg
python3 tools/textures.py                             # media/paper.jpg
```

`narrate.py` needs `kokoro-onnx`, `soundfile` and `numpy`, and the Kokoro-82M model
files (`kokoro-v1.0.onnx`, `voices-v1.0.bin`) from the kokoro-onnx releases on GitHub.
The voice is `bm_george` at 0.9 speed. `score.py` needs `numpy`, `scipy`, `soundfile`
and, for loudness, `pyloudnorm`. After editing the narration, rerun both scripts: every
visual beat and musical cue is keyed to the start of a spoken line, so they follow.

## Credits and licences

- Story, drawings, animation and score: written in this project's code.
- Narrator: Kokoro-82M (Apache-2.0), voice "George".
- Type: IM FELL by Igino Marini (SIL OFL, `licenses/OFL-IM-FELL.txt`), Pinyon Script,
  UnifrakturMaguntia and Space Mono (SIL OFL, `licenses/`), from the Google Fonts
  repository.
- All persons in the story are fictitious. Most of its materials are real research:
  sodium-ion batteries, water-harvesting frameworks, perovskite paints, self-healing
  concrete. The room-temperature superconductor is not.
