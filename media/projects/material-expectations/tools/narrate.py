#!/usr/bin/env python3
"""Synthesize the narration and lay out the film's timeline.

Reads script/narration.json and writes:
  media/vo_<scene>.ogg   one narration track per scene (24 kHz mono Ogg Vorbis, via ffmpeg)
  src/narration.rs       scene durations and caption cues for the fframes video
  script/layout.json     the same timeline in seconds, read by tools/score.py
  script/material-expectations.en.srt   subtitles for the whole film

The narration voice is Kokoro-82M (Apache-2.0) through kokoro-onnx. Download the model
files `kokoro-v1.0.onnx` and `voices-v1.0.bin` from the kokoro-onnx GitHub releases and
pass their folder with --model-dir.

    python3 tools/narrate.py --model-dir /path/to/kokoro-model
    python3 tools/narrate.py --captions-only    # new caption cuts, same narration
"""
import argparse
import json
import re
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parent.parent
SR = 24000

# Timeline constants shared with src/lib.rs (written into narration.rs).
XFADE = 1.2  # seconds each scene overlaps the previous one (cross-dissolve)
LEAD_IN = 1.9  # local second at which a scene's narration starts
HEADING_GAP = 1.0  # pause after a spoken chapter heading
LINE_GAP = 0.62  # pause between narration lines
TAIL = 2.6  # seconds a scene holds after its last line
CAPTION_MAX_CHARS = 92

# Scenes without narration, appended after the chapters: (id, seconds).
SILENT_SCENES = [("coda", 13.0), ("credits", 17.0)]

# Extra pauses (seconds) after particular lines, for dramatic weight.
EXTRA_PAUSE = {
    ("ch01", 3): 0.4,
    ("ch02", 4): 0.3,
    ("ch03", 2): 0.3,
    ("ch04", 2): 0.4,
    ("ch05", 0): 0.5,
    ("ch05", 1): 0.6,
    ("ch05", 2): 0.6,
    ("ch05", 3): 0.6,
    ("ch05", 4): 0.4,
    ("ch06", 0): 0.5,
    ("ch06", 3): 0.4,
    ("ch07", 1): 0.4,
    ("ch07", 2): 0.9,
    ("ch07", 3): 0.9,
    ("ch07", 4): 0.5,
    ("ch07", 5): 1.4,
    ("ch08", 0): 0.6,
    ("ch08", 2): 0.5,
    ("ch08", 3): 0.7,
    ("ch09", 0): 0.6,
    ("ch09", 1): 0.6,
    ("ch09", 2): 0.6,
    ("ch10", 1): 0.4,
    ("ch10", 2): 0.5,
    ("ch10", 3): 0.9,
    ("ch10", 4): 1.0,
}


def trim(audio: np.ndarray, margin: float = 0.045) -> np.ndarray:
    """Cuts leading and trailing silence, keeping `margin` seconds around the speech."""
    level = np.abs(audio)
    threshold = max(0.012, 0.04 * float(level.max()))
    loud = np.flatnonzero(level > threshold)
    if loud.size == 0:
        return audio
    pad = int(margin * SR)
    return audio[max(0, loud[0] - pad): min(len(audio), loud[-1] + pad)]


def pauses(audio: np.ndarray, min_len: float = 0.11) -> list:
    """Centers (seconds) of the quiet stretches inside a spoken line."""
    hop = int(0.01 * SR)
    frames = len(audio) // hop
    if frames == 0:
        return []
    energy = np.array([np.sqrt(np.mean(audio[i * hop:(i + 1) * hop] ** 2)) for i in range(frames)])
    quiet = energy < max(0.006, 0.08 * float(np.percentile(energy, 90)))
    centers, start = [], None
    for i, q in enumerate(list(quiet) + [False]):
        if q and start is None:
            start = i
        elif not q and start is not None:
            if (i - start) * 0.01 >= min_len and start > 0 and i < frames:
                centers.append((start + i) / 2 * 0.01)
            start = None
    return centers


def caption_chunks(text: str) -> list:
    """Splits a line into caption chunks of at most CAPTION_MAX_CHARS, at punctuation."""
    if len(text) <= CAPTION_MAX_CHARS:
        return [text]
    # candidate cut points after ; : , — and sentence ends, but not after "Mr." and the like
    parts = []
    for part in re.split(r"(?<=[;:,.!?”])\s+", text):
        if parts and re.search(r"\b(Mr|Mrs|Dr|St)\.$", parts[-1]):
            parts[-1] = f"{parts[-1]} {part}"
        else:
            parts.append(part)
    chunks, current = [], ""
    for part in parts:
        candidate = f"{current} {part}".strip()
        if current and len(candidate) > CAPTION_MAX_CHARS:
            chunks.append(current)
            current = part
        else:
            current = candidate
    if current:
        chunks.append(current)
    # a chunk without punctuation inside can still be long: cut it at the middle space
    result = []
    for chunk in chunks:
        while len(chunk) > CAPTION_MAX_CHARS + 20:
            middle = chunk.rfind(" ", 0, len(chunk) // 2 + 10)
            result.append(chunk[:middle])
            chunk = chunk[middle + 1:]
        result.append(chunk)
    return result


def timed_chunks(text: str, audio: np.ndarray, start: float) -> list:
    """Caption chunks of a line with times, the cuts snapped to the pauses of the speech."""
    chunks = caption_chunks(text)
    duration = len(audio) / SR
    if len(chunks) == 1:
        return [(start, start + duration, text)]
    found = pauses(audio)
    total = sum(len(c) for c in chunks)
    cuts, acc = [], 0
    for chunk in chunks[:-1]:
        acc += len(chunk)
        estimate = duration * acc / total
        near = [p for p in found if abs(p - estimate) < 0.9]
        cuts.append(min(near, key=lambda p: abs(p - estimate)) if near else estimate)
    edges = [0.0] + cuts + [duration]
    return [(start + edges[i], start + edges[i + 1], chunks[i]) for i in range(len(chunks))]


def rust_str(text: str) -> str:
    return json.dumps(text, ensure_ascii=False)


def recaption() -> list:
    """Rebuilds the caption cues of every line from the narration already in media/,
    keeping all timings: for caption changes that need no new speech."""
    layout = json.loads((ROOT / "script/layout.json").read_text())["scenes"]
    for scene in layout:
        if not scene["lines"]:
            continue
        audio, sr = sf.read(ROOT / "media" / scene["audio"], dtype="float32")
        assert sr == SR, sr
        for line in scene["lines"]:
            a = int(round((line["start"] - LEAD_IN) * SR))
            b = int(round((line["end"] - LEAD_IN) * SR))
            line["cues"] = [
                {"start": round(x, 3), "end": round(y, 3), "text": t}
                for x, y, t in timed_chunks(line["text"], audio[a:b], line["start"])
            ]
    return layout


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--model-dir", help="folder of kokoro-v1.0.onnx and voices-v1.0.bin")
    parser.add_argument("--captions-only", action="store_true",
                        help="keep the narration in media/ and only rebuild the caption cues")
    args = parser.parse_args()
    if args.captions_only:
        write_outputs([s for s in recaption()])
        return
    if not args.model_dir:
        parser.error("--model-dir is required unless --captions-only is given")

    from kokoro_onnx import Kokoro

    script = json.loads((ROOT / "script/narration.json").read_text())
    kokoro = Kokoro(f"{args.model_dir}/kokoro-v1.0.onnx", f"{args.model_dir}/voices-v1.0.bin")
    voice, speed = script["voice"], script["speed"]

    def speak(text: str) -> np.ndarray:
        samples, sr = kokoro.create(text, voice=voice, speed=speed, lang="en-gb")
        assert sr == SR, sr
        return trim(samples.astype(np.float32))

    layout = []
    for scene in script["scenes"]:
        sid = scene["id"]
        pieces = []  # (audio, gap_after)
        heading = []
        if "number" in scene:
            heading = [
                {"text": scene["number"] + ".", "pause": 0.42},
                {"text": scene.get("title_say", scene["title"] + ".")},
            ]
        for item in scene.get("heading", heading):
            pieces.append(("heading", item["text"], speak(item["text"]), item.get("pause", 0.55)))
        if pieces:
            last = pieces[-1]
            pieces[-1] = (last[0], last[1], last[2], HEADING_GAP)
        for i, line in enumerate(scene["lines"]):
            gap = LINE_GAP + EXTRA_PAUSE.get((sid, i), 0.0)
            pieces.append(("line", line["text"], speak(line.get("say", line["text"])), gap))

        track, cursor = [], 0.0
        heading_end, lines = 0.0, []
        for idx, (kind, text, audio, gap) in enumerate(pieces):
            start = cursor
            track.append(audio)
            cursor += len(audio) / SR
            if kind == "heading":
                heading_end = cursor
            else:
                local = LEAD_IN + start
                lines.append({
                    "text": text,
                    "start": round(local, 3),
                    "end": round(LEAD_IN + cursor, 3),
                    "cues": [
                        {"start": round(a, 3), "end": round(b, 3), "text": t}
                        for a, b, t in timed_chunks(text, audio, local)
                    ],
                })
            if idx < len(pieces) - 1:
                track.append(np.zeros(int(gap * SR), dtype=np.float32))
                cursor += gap
        audio = np.concatenate(track)
        with tempfile.TemporaryDirectory() as tmp:
            wav = Path(tmp) / "vo.wav"
            sf.write(wav, audio, SR, subtype="PCM_16")
            subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(wav),
                            "-c:a", "libvorbis", "-q:a", "5", str(ROOT / f"media/vo_{sid}.ogg")], check=True)
        spoken = len(audio) / SR
        length = LEAD_IN + spoken + TAIL  # local length including the overlap at the start
        layout.append({
            "id": sid,
            "number": scene.get("number", ""),
            "title": scene.get("title", script["title"]),
            "audio": f"vo_{sid}.ogg",
            "audio_len": round(spoken, 3),
            "heading_end": round(LEAD_IN + heading_end, 3),
            "length": round(length, 3),
            "lines": lines,
        })
        words = sum(len(p[1].split()) for p in pieces)
        print(f"{sid}: {spoken:6.2f}s narration, {words} words, {words / spoken * 60:.0f} wpm")

    for sid, seconds in SILENT_SCENES:
        layout.append({"id": sid, "number": "", "title": "", "audio": "", "audio_len": 0.0,
                       "heading_end": 0.0, "length": seconds, "lines": []})
    write_outputs(layout)


def write_outputs(layout: list) -> None:
    """Places the scenes on the film's timeline and writes layout.json, the SRT and
    narration.rs."""
    # Global placement: every scene but the first starts XFADE before the previous ends.
    t = 0.0
    for i, scene in enumerate(layout):
        overlap = 0.0 if i == 0 else XFADE
        scene["overlap"] = overlap
        scene["start"] = round(t - overlap, 3)  # global second of local second 0
        scene["duration"] = round(scene["length"] - overlap, 3)  # fframes Duration
        t = scene["start"] + scene["length"]
    total = t
    (ROOT / "script/layout.json").write_text(json.dumps(
        {"xfade": XFADE, "lead_in": LEAD_IN, "total": round(total, 3), "scenes": layout},
        indent=2, ensure_ascii=False) + "\n")

    # Subtitles for the whole film.
    def stamp(seconds: float) -> str:
        ms = int(round(seconds * 1000))
        return f"{ms // 3600000:02d}:{ms // 60000 % 60:02d}:{ms // 1000 % 60:02d},{ms % 1000:03d}"

    srt, n = [], 1
    for scene in layout:
        for line in scene["lines"]:
            for cue in line["cues"]:
                srt.append(f"{n}\n{stamp(scene['start'] + cue['start'])} --> "
                           f"{stamp(scene['start'] + cue['end'])}\n{cue['text']}\n")
                n += 1
    (ROOT / "script/material-expectations.en.srt").write_text("\n".join(srt))

    # Rust constants for the video.
    out = [
        "// @generated by tools/narrate.py from script/narration.json. Do not edit by hand.",
        "#![allow(dead_code)]",
        "",
        f"pub const XFADE: f32 = {XFADE};",
        f"pub const LEAD_IN: f32 = {LEAD_IN};",
        f"pub const TOTAL_SECONDS: f32 = {round(total, 3)};",
        "",
        "/// A caption cue, seconds from the start of its scene.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct Cue {",
        "    pub start: f32,",
        "    pub end: f32,",
        "    pub text: &'static str,",
        "}",
        "",
        "/// One narration line, seconds from the start of its scene.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct Line {",
        "    pub start: f32,",
        "    pub end: f32,",
        "    pub text: &'static str,",
        "    pub cues: &'static [Cue],",
        "}",
        "",
        "/// Timing of one scene. Local second 0 is the start of its cross-dissolve.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct SceneTiming {",
        "    pub id: &'static str,",
        "    pub number: &'static str,",
        "    pub title: &'static str,",
        "    pub audio: &'static str,",
        "    pub heading_end: f32,",
        "    /// Local length, the overlap with the previous scene included.",
        "    pub length: f32,",
        "    /// Seconds this scene overlaps the previous one.",
        "    pub overlap: f32,",
        "    /// Global second of local second 0.",
        "    pub start: f32,",
        "    pub lines: &'static [Line],",
        "}",
        "",
    ]
    for scene in layout:
        name = scene["id"].upper()
        out.append(f"pub const {name}: SceneTiming = SceneTiming {{")
        for key in ("id", "number", "title", "audio"):
            out.append(f"    {key}: {rust_str(scene[key])},")
        for key in ("heading_end", "length", "overlap", "start"):
            out.append(f"    {key}: {float(scene[key])!r},")
        out.append("    lines: &[")
        for line in scene["lines"]:
            out.append("        Line {")
            out.append(f"            start: {float(line['start'])!r},")
            out.append(f"            end: {float(line['end'])!r},")
            out.append(f"            text: {rust_str(line['text'])},")
            out.append("            cues: &[")
            for cue in line["cues"]:
                out.append(f"                Cue {{ start: {float(cue['start'])!r}, end: {float(cue['end'])!r}, "
                           f"text: {rust_str(cue['text'])} }},")
            out.append("            ],")
            out.append("        },")
        out.append("    ],")
        out.append("};")
        out.append("")
    (ROOT / "src/narration.rs").write_text("\n".join(out))
    print(f"total {total:.1f}s ({total / 60:.2f} min)")


if __name__ == "__main__":
    main()
