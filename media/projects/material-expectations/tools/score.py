#!/usr/bin/env python3
"""The score of Material Expectations, synthesized note by note against the film's
timeline (script/layout.json, written by tools/narrate.py).

Everything is generated here from numpy oscillators, filters and noise: a music box,
strings, cello, piano, celesta, a hummed voice, a bell, brass for Mr. Glister, and the
sounds of the places (sleet, wind, the Heap, a clock, a crowd, glass, birds, a flame).

    python3 tools/score.py            # writes media/score.ogg (48 kHz stereo, via ffmpeg)
"""
import json
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, oaconvolve, sosfilt

ROOT = Path(__file__).resolve().parent.parent
SR = 48000
LAYOUT = json.loads((ROOT / "script/layout.json").read_text())
LEAD_IN = LAYOUT["lead_in"]
TOTAL = LAYOUT["total"] + 0.5
N = int(TOTAL * SR)
rng = np.random.default_rng(1861)

SCENES = {s["id"]: s for s in LAYOUT["scenes"]}


def g(scene: str, local: float) -> float:
    """Global seconds of a scene-local second."""
    return SCENES[scene]["start"] + local


def beat(scene: str, i: int) -> float:
    """Global start of narration line `i` of a scene."""
    return g(scene, SCENES[scene]["lines"][i]["start"])


def beat_end(scene: str, i: int) -> float:
    return g(scene, SCENES[scene]["lines"][i]["end"])


def cue_start(scene: str, line: int, cue: int) -> float:
    """Global start of caption cue `cue` of narration line `line`."""
    cues = SCENES[scene]["lines"][line]["cues"]
    return g(scene, cues[min(cue, len(cues) - 1)]["start"])


def scene_end(scene: str) -> float:
    return SCENES[scene]["start"] + SCENES[scene]["length"]


# ----------------------------------------------------------------------------- mixing

dry = np.zeros((2, N), dtype=np.float32)
wet = np.zeros((2, N), dtype=np.float32)


def add(t0: float, sig: np.ndarray, gain: float = 1.0, pan: float = 0.0, send: float = 0.3) -> None:
    """Places a mono signal at `t0` seconds, panned (-1..1), with a reverb send."""
    i = int(t0 * SR)
    if i >= N or len(sig) == 0:
        return
    if i < 0:
        sig = sig[-i:]
        i = 0
    sig = sig[: N - i] * gain
    left = np.cos((pan + 1.0) * np.pi / 4.0)
    right = np.sin((pan + 1.0) * np.pi / 4.0)
    dry[0, i:i + len(sig)] += sig * left
    dry[1, i:i + len(sig)] += sig * right
    wet[0, i:i + len(sig)] += sig * left * send
    wet[1, i:i + len(sig)] += sig * right * send


def mtof(m: float) -> float:
    return 440.0 * 2.0 ** ((m - 69.0) / 12.0)


def times(dur: float) -> np.ndarray:
    return np.arange(int(dur * SR)) / SR


def fade_edges(sig: np.ndarray, a: float = 0.004, r: float = 0.02) -> np.ndarray:
    n = len(sig)
    na, nr = min(n, int(a * SR)), min(n, int(r * SR))
    if na:
        sig[:na] *= np.linspace(0, 1, na)
    if nr:
        sig[-nr:] *= np.linspace(1, 0, nr)
    return sig


def lowpass(x: np.ndarray, hz: float, order: int = 2) -> np.ndarray:
    return sosfilt(butter(order, min(hz, SR * 0.45), "low", fs=SR, output="sos"), x)


def highpass(x: np.ndarray, hz: float, order: int = 2) -> np.ndarray:
    return sosfilt(butter(order, hz, "high", fs=SR, output="sos"), x)


def bandpass(x: np.ndarray, lo: float, hi: float, order: int = 2) -> np.ndarray:
    return sosfilt(butter(order, [lo, min(hi, SR * 0.45)], "band", fs=SR, output="sos"), x)


def saw(f: np.ndarray | float, t: np.ndarray, phase: float = 0.0) -> np.ndarray:
    return 2.0 * ((f * t + phase) % 1.0) - 1.0


def smooth_env(n: int, attack: float, release: float) -> np.ndarray:
    env = np.ones(n)
    na, nr = min(n, int(attack * SR)), min(n, int(release * SR))
    if na:
        env[:na] = 0.5 - 0.5 * np.cos(np.linspace(0, np.pi, na))
    if nr:
        env[-nr:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, nr))
    return env


# ------------------------------------------------------------------------ instruments

def music_box(m: float, dur: float = 1.8, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur)
    sig = (np.sin(2 * np.pi * f * t) * np.exp(-t * 2.1)
           + 0.32 * np.sin(2 * np.pi * 2.0 * f * t + 0.4) * np.exp(-t * 4.0)
           + 0.10 * np.sin(2 * np.pi * 5.4 * f * t) * np.exp(-t * 9.0)
           + 0.04 * np.sin(2 * np.pi * 8.9 * f * t) * np.exp(-t * 15.0))
    return fade_edges(sig * 0.42 * vel, 0.0015, 0.05)


def celesta(m: float, dur: float = 2.6, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur)
    sig = (np.sin(2 * np.pi * f * t) * np.exp(-t * 1.6)
           + 0.22 * np.sin(2 * np.pi * 4.0 * f * t) * np.exp(-t * 5.0)
           + 0.08 * np.sin(2 * np.pi * 9.8 * f * t) * np.exp(-t * 11.0))
    return fade_edges(sig * 0.34 * vel, 0.002, 0.08)


def piano(m: float, dur: float = 2.5, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur)
    sig = np.zeros_like(t)
    for k in range(1, 9):
        fk = f * k * np.sqrt(1 + 0.0004 * k * k)
        if fk > 14000:
            break
        sig += np.sin(2 * np.pi * fk * t + k) * np.exp(-t * (0.9 + 0.55 * k)) / k ** 1.25
    hammer = np.exp(-t * 60) * 0.25
    return fade_edges((sig + hammer * np.sin(2 * np.pi * 3 * f * t)) * 0.36 * vel, 0.002, 0.15)


def strings(notes, dur: float, vel: float = 1.0, attack: float = 1.2, release: float = 1.8,
            bright: float = 1700.0, vibrato: float = 0.0035) -> np.ndarray:
    t = times(dur + release)
    sig = np.zeros_like(t)
    for m in notes:
        f = mtof(m)
        for k, detune in enumerate((-0.0035, 0.0, 0.004)):
            vib = 1.0 + vibrato * np.sin(2 * np.pi * (5.1 + 0.3 * k) * t + k)
            phase = np.cumsum(f * (1 + detune) * vib) / SR
            sig += (2.0 * (phase % 1.0) - 1.0) / 3.0
    sig = lowpass(sig, bright, 2)
    env = smooth_env(len(t), attack, release)
    return (sig * env * 0.16 * vel / max(1, len(notes)) ** 0.5).astype(np.float32)


def cello(m: float, dur: float, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur + 0.5)
    vib = 1.0 + 0.005 * np.sin(2 * np.pi * 5.3 * t) * np.clip(t / 0.6, 0, 1)
    phase = np.cumsum(f * vib) / SR
    sig = lowpass(2.0 * (phase % 1.0) - 1.0, 1100, 2)
    sig = sig + 0.4 * lowpass(sig, 300, 1)
    env = smooth_env(len(t), 0.12, 0.45)
    return (sig * env * 0.22 * vel).astype(np.float32)


def pizz(m: float, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(1.2)
    sig = (np.sin(2 * np.pi * f * t) + 0.35 * np.sin(2 * np.pi * 2 * f * t)) * np.exp(-t * 4.2)
    return fade_edges(sig * 0.32 * vel, 0.003, 0.05)


def hum(m: float, dur: float, vel: float = 1.0) -> np.ndarray:
    """A hummed "ooh": harmonics shaped by two soft formants."""
    f = mtof(m)
    t = times(dur + 0.4)
    vib = 1.0 + 0.006 * np.sin(2 * np.pi * 5.0 * t) * np.clip(t / 0.4, 0, 1)
    phase = 2 * np.pi * np.cumsum(f * vib) / SR
    sig = np.zeros_like(t)
    for k in range(1, 12):
        fk = f * k
        amp = np.exp(-((fk - 320) / 160) ** 2) + 0.5 * np.exp(-((fk - 800) / 220) ** 2) + 0.05
        sig += amp * np.sin(k * phase) / k ** 0.6
    env = smooth_env(len(t), 0.18, 0.35)
    return (sig * env * 0.16 * vel).astype(np.float32)


def brass(m: float, dur: float, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur + 0.2)
    phase = np.cumsum(f * (1 + 0.003 * np.sin(2 * np.pi * 5 * t))) / SR
    raw = 2.0 * (phase % 1.0) - 1.0
    # the filter opens with the attack, the brass "blat"
    bright = lowpass(raw, 2600, 2)
    dull = lowpass(raw, 700, 2)
    open_env = np.clip(t / 0.06, 0, 1) * np.exp(-t * 1.5)
    sig = dull + (bright - dull) * open_env
    env = smooth_env(len(t), 0.03, 0.18)
    return (sig * env * 0.2 * vel).astype(np.float32)


def tuba(m: float, dur: float, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur + 0.15)
    sig = lowpass(saw(f, t), 500, 2) + 0.6 * np.sin(2 * np.pi * f * t)
    env = smooth_env(len(t), 0.02, 0.12) * np.exp(-t * 1.8)
    return (sig * env * 0.3 * vel).astype(np.float32)


def bell(m: float, dur: float = 7.0, vel: float = 1.0) -> np.ndarray:
    f = mtof(m)
    t = times(dur)
    sig = np.zeros_like(t)
    for ratio, amp, decay in ((0.5, 0.6, 0.35), (1.0, 1.0, 0.5), (1.19, 0.5, 0.7), (1.5, 0.45, 0.9),
                              (2.0, 0.4, 1.1), (2.51, 0.25, 1.6), (2.66, 0.2, 1.8), (3.01, 0.15, 2.2)):
        sig += amp * np.sin(2 * np.pi * f * ratio * t) * np.exp(-t * decay)
    return fade_edges(sig * 0.2 * vel, 0.002, 0.3)


def thump(vel: float = 1.0) -> np.ndarray:
    t = times(0.5)
    f = 55 * np.exp(-t * 6) + 38
    sig = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t * 11)
    return fade_edges(sig * 0.7 * vel, 0.002, 0.05)


def blip(m: float, vel: float = 1.0) -> np.ndarray:
    t = times(0.09)
    sig = np.sin(2 * np.pi * mtof(m) * t) * np.exp(-t * 40)
    return fade_edges(sig * 0.18 * vel, 0.001, 0.01)


def noise(dur: float) -> np.ndarray:
    return rng.standard_normal(int(dur * SR)).astype(np.float32)


def slow_lfo(dur: float, rate: float, depth: float) -> np.ndarray:
    """Smooth random modulation around 1."""
    pts = max(4, int(dur * rate) + 3)
    knots = 1.0 + depth * (rng.random(pts) * 2 - 1)
    return np.interp(np.linspace(0, pts - 1, int(dur * SR)), np.arange(pts), knots).astype(np.float32)


def sleet(dur: float) -> np.ndarray:
    hiss = highpass(noise(dur), 3000) * 0.05
    patter = bandpass(noise(dur), 800, 2500) * 0.03
    sig = (hiss + patter) * slow_lfo(dur, 0.6, 0.35)
    return sig * smooth_env(len(sig), 2.5, 3.0)


def wind(dur: float, level: float = 1.0) -> np.ndarray:
    sig = lowpass(noise(dur), 420, 2) * 0.16 * slow_lfo(dur, 0.25, 0.6)
    sig = sig + bandpass(noise(dur), 600, 1400) * 0.015 * slow_lfo(dur, 0.4, 0.8)
    return sig * smooth_env(len(sig), 3.0, 3.0) * level


def rumble(dur: float) -> np.ndarray:
    sig = lowpass(noise(dur), 90, 2) * 0.35 * slow_lfo(dur, 0.2, 0.3)
    return sig * smooth_env(len(sig), 3.0, 3.0)


def clank(vel: float = 1.0) -> np.ndarray:
    base = rng.uniform(380, 900)
    t = times(0.9)
    sig = np.zeros_like(t)
    for ratio in (1.0, 2.76, 4.07, 5.93):
        sig += np.sin(2 * np.pi * base * ratio * rng.uniform(0.98, 1.02) * t) * np.exp(-t * rng.uniform(5, 12)) / ratio
    sig += highpass(noise(0.9), 2000) * np.exp(-t * 60) * 0.3
    return fade_edges(sig * 0.16 * vel, 0.001, 0.05)


def tick(high: bool) -> np.ndarray:
    t = times(0.05)
    f = 3100 if high else 2300
    sig = np.sin(2 * np.pi * f * t) * np.exp(-t * 180) + highpass(noise(0.05), 4000) * np.exp(-t * 400) * 0.5
    return fade_edges(sig * 0.09, 0.0005, 0.005)


def scratch(dur: float) -> np.ndarray:
    sig = bandpass(noise(dur), 2500, 7000) * 0.05
    strokes = np.abs(np.sin(2 * np.pi * 5.5 * times(dur))) ** 3
    return sig * strokes * smooth_env(len(sig), 0.05, 0.1)


def whoosh(dur: float, lo: float = 300, hi: float = 3000, vel: float = 1.0) -> np.ndarray:
    n = int(dur * SR)
    src = noise(dur)
    out = np.zeros(n, dtype=np.float32)
    steps = 24
    for k in range(steps):
        a, b = k * n // steps, (k + 1) * n // steps
        p = np.sin(np.pi * (k + 0.5) / steps)
        centre = lo + (hi - lo) * p
        out[a:b] = bandpass(src, centre * 0.7, centre * 1.4)[a:b]
    env = np.sin(np.linspace(0, np.pi, n)) ** 1.5
    return out * env * 0.22 * vel


def crowd(dur: float) -> np.ndarray:
    n = int(dur * SR)
    out = np.zeros(n, dtype=np.float32)
    t = times(dur)
    for _ in range(14):
        lo = rng.uniform(250, 600)
        voice = bandpass(noise(dur), lo, lo * rng.uniform(2.5, 5))
        syll = np.clip(np.sin(2 * np.pi * rng.uniform(2.5, 4.5) * t + rng.uniform(0, 6)), 0, 1) ** 2
        out += voice * syll * slow_lfo(dur, 0.5, 0.7) * 0.03
    return out * smooth_env(n, 1.5, 2.0)


def cheer(dur: float = 2.5) -> np.ndarray:
    sig = bandpass(noise(dur), 500, 4000) * 0.12
    return sig * np.exp(-times(dur) * 1.2) * smooth_env(len(sig), 0.15, 0.5)


def coins(vel: float = 1.0) -> np.ndarray:
    out = np.zeros(int(0.9 * SR), dtype=np.float32)
    for k in range(6):
        t = times(0.35)
        f = rng.uniform(3800, 6200)
        ping = np.sin(2 * np.pi * f * t) * np.exp(-t * 22) * 0.06
        i = int(k * 0.09 * SR + rng.uniform(0, 0.03) * SR)
        out[i:i + len(ping)] += ping[: len(out) - i]
    return out * vel


def glass(vel: float = 1.0) -> np.ndarray:
    t = times(1.6)
    sig = highpass(noise(1.6), 2500) * np.exp(-t * 18) * 0.4
    for _ in range(9):
        f = rng.uniform(2500, 7500)
        d = rng.uniform(0, 0.25)
        k = int(d * SR)
        ping = np.sin(2 * np.pi * f * t[: len(t) - k]) * np.exp(-t[: len(t) - k] * rng.uniform(6, 14)) * 0.08
        sig[k:] += ping
    return fade_edges(sig * vel, 0.001, 0.1)


def chirp(vel: float = 1.0) -> np.ndarray:
    dur = rng.uniform(0.06, 0.14)
    t = times(dur)
    f0, f1 = rng.uniform(2800, 4200), rng.uniform(4200, 6500)
    if rng.random() < 0.5:
        f0, f1 = f1, f0
    f = np.linspace(f0, f1, len(t))
    sig = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.sin(np.linspace(0, np.pi, len(t)))
    return sig * 0.05 * vel


def birdsong(t0: float, dur: float, density: float = 1.5, pan: float = 0.4) -> None:
    t = t0
    while t < t0 + dur:
        for k in range(int(rng.integers(2, 6))):
            add(t + k * rng.uniform(0.09, 0.16), chirp(), 1.0, pan + rng.uniform(-0.3, 0.3), 0.2)
        t += rng.exponential(1.0 / density) + 0.4


def waves(dur: float) -> np.ndarray:
    n = int(dur * SR)
    out = np.zeros(n, dtype=np.float32)
    t = 0.0
    while t < dur - 2.5:
        w = lowpass(noise(2.8), 900, 2) * 0.25
        w *= np.sin(np.linspace(0, np.pi, len(w))) ** 2 * np.exp(-times(2.8) * 0.6)
        i = int(t * SR)
        out[i:i + len(w)] += w[: n - i]
        t += rng.uniform(2.6, 4.2)
    return out * smooth_env(n, 1.0, 1.5)


def hiss(dur: float, hz: float = 1500) -> np.ndarray:
    sig = bandpass(noise(dur), hz * 0.5, hz * 2.0) * 0.05
    return sig * smooth_env(len(sig), 0.6, 0.8)


def crackle(dur: float, density: float = 22.0) -> np.ndarray:
    """Electric arcs: sparse bright snaps over a thin mains buzz."""
    t = times(dur)
    sig = np.zeros(len(t), dtype=np.float64)
    n_snaps = int(dur * density)
    for _ in range(n_snaps):
        at = int(rng.uniform(0, dur - 0.05) * SR)
        ln = int(rng.uniform(0.004, 0.03) * SR)
        burst = rng.standard_normal(ln) * np.exp(-np.linspace(0, 6, ln)) * rng.uniform(0.2, 1.0)
        sig[at:at + ln] += burst
    sig = highpass(sig, 1800) * 0.22
    buzz = np.sign(np.sin(2 * np.pi * 100 * t)) * 0.012 * (0.6 + 0.4 * np.sin(2 * np.pi * 0.7 * t))
    sig += lowpass(buzz, 1200)
    return fade_edges(sig.astype(np.float32), 0.05, 0.4)


def splash(vel: float = 1.0, dur: float = 0.9) -> np.ndarray:
    """Water: a noisy slap that falls away, with a few droplets."""
    t = times(dur)
    body = bandpass(noise(dur), 300, 4000) * np.exp(-t * 9) * 0.35
    for _ in range(6):
        k = int(rng.uniform(0.05, 0.5) * SR)
        f = rng.uniform(900, 2400)
        drop = np.sin(2 * np.pi * (f + 600 * t[: len(t) - k]) * t[: len(t) - k]) * np.exp(-t[: len(t) - k] * 40) * 0.05
        body[k:] += drop
    return fade_edges((body * vel).astype(np.float32), 0.002, 0.2)


def creak(dur: float = 1.4) -> np.ndarray:
    t = times(dur)
    f = 95 + 40 * np.sin(np.linspace(0, 2.5, len(t))) + 10 * np.sin(2 * np.pi * 7 * t)
    sig = lowpass(saw(np.cumsum(f) / SR, np.ones_like(t)), 1600, 2)
    return sig * smooth_env(len(t), 0.1, 0.3) * 0.05


# ---------------------------------------------------------------------------- the music

# Tally's theme: a waltz in D minor, sixteen bars, as (beat, beats, midi note).
THEME = [
    (0, 1, 69), (1, 2, 74),
    (3, 1, 77), (4, 1, 76), (5, 1, 74),
    (6, 2, 73), (8, 1, 69),
    (9, 3, 74),
    (12, 1, 69), (13, 2, 77),
    (15, 1, 81), (16, 1, 79), (17, 1, 77),
    (18, 2, 76), (20, 1, 73),
    (21, 3, 74),
    (24, 1, 70), (25, 1, 74), (26, 1, 79),
    (27, 2, 77), (29, 1, 74),
    (30, 1, 69), (31, 1, 73), (32, 1, 76),
    (33, 2, 74), (35, 1, 69),
    (36, 1, 70), (37, 1, 74), (38, 1, 79),
    (39, 1, 77), (40, 1, 76), (41, 1, 74),
    (42, 2, 76), (44, 1, 73),
    (45, 3, 74),
]
MINOR_CHORDS = ["Dm", "Dm", "A7", "Dm", "Dm", "Dm", "A7", "Dm", "Gm", "Dm", "A7", "Dm", "Gm", "Dm", "A7", "Dm"]
MAJOR_CHORDS = ["D", "D", "A7", "D", "D", "Bm", "A7", "D", "G", "D", "A7", "D", "G", "D", "A7", "D"]
CHORDS = {
    "Dm": (38, [53, 57, 62]), "D": (38, [54, 57, 62]), "A7": (45, [55, 61, 64]),
    "Gm": (43, [55, 58, 62]), "G": (43, [55, 59, 62]), "Bm": (47, [54, 59, 62]),
    "Bb": (46, [53, 58, 62]), "F": (41, [53, 57, 60]), "Eb": (39, [55, 58, 63]),
    "Cm": (36, [55, 60, 63]), "Bbm": (46, [53, 58, 61]), "Edim": (40, [55, 58, 61]),
}


def major(m: int) -> int:
    """D minor to D major: F becomes F sharp, B flat becomes B."""
    return m + 1 if m % 12 in (5, 10) else m


def theme(t0: float, tempo: float, bars=(0, 16), key="minor", inst=music_box, vel=1.0,
          transpose=0, pan=0.0, send=0.35, accomp=None, accomp_vel=1.0, pad=None, pad_vel=1.0) -> float:
    """Plays bars of the theme from `t0`; returns the time just after the last bar."""
    spb = 60.0 / tempo
    first, last = bars
    chords = MINOR_CHORDS if key == "minor" else MAJOR_CHORDS
    for b, d, m in THEME:
        bar = b // 3
        if not first <= bar < last:
            continue
        note = (m if key == "minor" else major(m)) + transpose
        at = t0 + (b - first * 3) * spb
        if inst in (cello, hum, brass):
            add(at, inst(note, d * spb * 0.95, vel), 1.0, pan, send)
        else:
            add(at, inst(note, max(1.6, d * spb + 1.0), vel), 1.0, pan, send)
    for bar in range(first, last):
        root, voicing = CHORDS[chords[bar]]
        at = t0 + (bar - first) * 3 * spb
        if accomp == "waltz":
            add(at, pizz(root, accomp_vel), 1.0, -0.2, 0.25)
            for k in (1, 2):
                for m in voicing:
                    add(at + k * spb, piano(m + 12, 0.9, 0.35 * accomp_vel), 1.0, 0.25, 0.3)
        elif accomp == "piano":
            add(at, piano(root, 2.6, 0.7 * accomp_vel), 1.0, -0.2, 0.3)
            for k, m in enumerate(voicing):
                add(at + spb * (0.5 + k * 0.5), piano(m + 12, 1.8, 0.4 * accomp_vel), 1.0, 0.2, 0.3)
        elif accomp == "oompah":
            add(at, tuba(root - 12 + 12, spb * 0.9, accomp_vel), 1.0, -0.1, 0.2)
            for k in (1, 2):
                for m in voicing:
                    add(at + k * spb, brass(m + 12, spb * 0.5, 0.35 * accomp_vel), 1.0, 0.3, 0.2)
        if pad is not None:
            add(at, strings([root + 12] + voicing, 3 * spb, pad_vel, attack=0.8, release=1.2, bright=pad), 1.0, 0.0, 0.45)
    return t0 + (last - first) * 3 * spb


def chord_pad(t0: float, dur: float, name: str, vel=1.0, attack=2.0, release=2.5, bright=1500.0, octave=0, pan=0.0) -> None:
    root, voicing = CHORDS[name]
    notes = [root + octave] + [m + octave for m in voicing]
    add(t0, strings(notes, dur, vel, attack, release, bright), 1.0, pan, 0.5)


def arpeggio(t0: float, dur: float, notes, step: float, inst=celesta, vel=0.7, rise=True, pan=0.3) -> None:
    t, k = t0, 0
    seq = notes if rise else notes[::-1]
    while t < t0 + dur:
        add(t, inst(seq[k % len(seq)] + 12 * ((k // len(seq)) % 2), 2.4, vel), 1.0,
            pan * np.sin(k * 0.9), 0.5)
        t += step
        k += 1


def ambience(sig: np.ndarray, t0: float, gain: float = 1.0, pan: float = 0.0, send: float = 0.15) -> None:
    add(t0, sig, gain, pan, send)


def speech_onsets(scene: str, line: int, min_gap: float = 0.2) -> list:
    """Global times where speech resumes after a pause inside a narration line."""
    audio, sr = sf.read(ROOT / f"media/vo_{scene}.ogg", dtype="float32")
    a = SCENES[scene]["lines"][line]["start"] - LEAD_IN
    b = SCENES[scene]["lines"][line]["end"] - LEAD_IN
    seg = audio[int(a * sr): int(b * sr)]
    hop = int(0.01 * sr)
    energy = np.array([np.sqrt(np.mean(seg[i:i + hop] ** 2)) for i in range(0, len(seg) - hop, hop)])
    quiet = energy < 0.08 * np.percentile(energy, 90)
    onsets, run = [beat(scene, line)], 0
    for i, q in enumerate(quiet):
        if q:
            run += 1
        else:
            if run * 0.01 >= min_gap:
                onsets.append(beat(scene, line) + i * 0.01)
            run = 0
    return onsets


# ------------------------------------------------------------------------- the sections

def title() -> None:
    chord_pad(0.6, 11.0, "Dm", 0.6, attack=3.0, release=3.0, bright=1100)
    end = theme(1.4, 72, (0, 4), "minor", music_box, 0.95, send=0.45)
    add(end, music_box(62, 3.0, 0.6), 1.0, -0.3, 0.5)


def chapter_1() -> None:
    s = "ch01"
    ambience(sleet(beat(s, 2) - g(s, 5.0) + 1.5), g(s, 5.0), 1.0, 0.0, 0.05)
    ambience(wind(beat(s, 2) - g(s, 4.0) + 1.0), g(s, 4.0), 0.7)
    chord_pad(g(s, 2.0), beat(s, 2) - g(s, 2.0), "Dm", 0.55, attack=4.0, release=3.0, bright=900, octave=-12)
    theme(beat(s, 0) + 0.4, 64, (4, 8), "minor", music_box, 0.7, send=0.5)
    # the Algorithm: one blip per name as the list scrolls, slowing at T, a chime on thallium
    b2, b3, b4 = beat(s, 2), beat(s, 3), beat(s, 4)

    def ease_in_out(x):
        x = min(1.0, max(0.0, x))
        return 4 * x ** 3 if x < 0.5 else 1 - (-2 * x + 2) ** 3 / 2

    def ease_out(x):
        x = min(1.0, max(0.0, x))
        return 1 - (1 - x) ** 3

    def p(t):
        if t < b3:
            return 8.6 * ease_in_out((t - (b2 - 0.6)) / (b3 - b2 + 0.4))
        return 8.6 + 5.4 * ease_out((t - b3) / (b4 - b3 - 0.4))

    ts = np.arange(b2 - 0.6, b4, 0.005)
    ps = np.array([p(t) for t in ts])
    for k in range(1, 15):
        hit = np.argmax(ps >= k - 0.001)
        if ps[hit] >= k - 0.001:
            add(ts[hit], blip(84 - k * 0.6, 0.9), 1.0, 0.2, 0.2)
    chord_pad(b2 - 0.5, b4 - b2, "A7", 0.35, attack=2.0, release=1.5, bright=1200)
    add(b4 - 0.4, celesta(86, 3.0, 0.9), 1.0, 0.0, 0.5)
    add(b4 - 0.4, celesta(81, 3.0, 0.6), 1.0, 0.0, 0.5)
    # the register: the porter's pen
    for start, dur in ((0.3, 0.9), (1.4, 2.2), (3.8, 1.3)):
        ambience(scratch(dur), b4 + start, 1.0, 0.3, 0.05)
    for k in range(int((beat(s, 5) - b4) / 1.0)):
        add(b4 + k * 1.0, tick(k % 2 == 0), 0.8, -0.5, 0.1)
    chord_pad(b4 - 0.6, beat(s, 5) - b4 + 0.5, "Dm", 0.4, attack=2.0, release=2.0, bright=900)
    theme(b4 + 0.8, 60, (8, 12), "minor", music_box, 0.5, send=0.55, pan=0.2)
    # the green shoot: D major at last
    b5 = beat(s, 5)
    chord_pad(b5 - 0.8, scene_end(s) - b5 + 1.0, "D", 0.75, attack=3.5, release=4.0, bright=1600)
    theme(b5 + 0.4, 66, (0, 4), "major", celesta, 0.7, send=0.55)
    arpeggio(b5 + 6.0, 4.0, [86, 90, 93], 0.18, celesta, 0.35)


def chapter_2() -> None:
    s = "ch02"
    t0, t5 = g(s, 1.0), beat(s, 5)
    ambience(wind(t5 - t0 + 1.0, 1.2), t0)
    ambience(rumble(t5 - t0), t0, 0.8)
    t = g(s, 6.0)
    while t < t5 - 1.0:
        add(t, clank(rng.uniform(0.5, 1.0)), 1.0, rng.uniform(-0.8, 0.8), 0.2)
        t += rng.uniform(1.1, 2.8)
    end = theme(beat(s, 1) - 0.4, 58, (0, 8), "minor", cello, 0.8, send=0.35, pad=900, pad_vel=0.4)
    _ = end
    # paid in soup: a ladle on the pot
    ladle = beat(s, 4) + 3.9
    add(ladle + 1.02, clank(0.55), 1.0, 0.2, 0.3)
    ambience(lowpass(noise(0.55), 900, 2) * np.exp(-times(0.55) * 3.0) * 0.18, ladle + 1.08, 1.0, 0.2, 0.2)
    add(ladle + 2.42, clank(0.85), 1.0, 0.4, 0.3)
    # Selenium sings to the dead cells, under the moon
    chord_pad(t5 - 0.5, scene_end(s) - t5 + 1.5, "Dm", 0.45, attack=3.0, release=3.0, bright=1000)
    theme(t5 + 0.6, 56, (0, 4), "minor", hum, 0.9, send=0.6, pan=-0.15)
    theme(t5 + 0.6 + 4 * 3 * 60 / 56 * 0.5, 112, (12, 14), "minor", music_box, 0.35, transpose=12, send=0.6, pan=0.4)


def chapter_3() -> None:
    s = "ch03"
    ambience(wind(beat(s, 2) - g(s, 1.0), 0.5), g(s, 1.0))
    theme(beat(s, 0) - 0.3, 76, (8, 16), "major", piano, 0.75, send=0.35, accomp="piano", accomp_vel=0.6)
    # the machines begin to dream
    b2, b4 = beat(s, 2), beat(s, 4)
    chord_pad(b2 - 0.5, b4 - b2 + 1.0, "D", 0.6, attack=3.0, release=3.0, bright=2200, octave=12)
    chord_pad(b2 - 0.5, b4 - b2 + 1.0, "D", 0.5, attack=3.0, release=3.0, bright=900)
    arpeggio(b2, b4 - b2 - 0.5, [74, 78, 81, 85, 88], 0.16, celesta, 0.42, True, 0.6)
    # Mr. Thrum's shop: a clock, a few warm chords
    for k in range(int((scene_end(s) - b4 + 50) / 1.0)):
        add(b4 + k * 1.0, tick(k % 2 == 0), 0.8, -0.4, 0.1)
    for k, name in enumerate(["D", "G", "A7", "D"]):
        chord_pad(b4 + k * 2.4, 2.6, name, 0.4, attack=0.4, release=1.6, bright=1300)


def chapter_4() -> None:
    s = "ch04"
    b = [beat(s, i) for i in range(5)]
    # frost: sparse glass notes from the pentatonic scale
    t = b[0]
    while t < b[1] - 0.5:
        add(t, celesta(int(rng.choice([86, 88, 90, 93, 95, 98])), 2.0, rng.uniform(0.2, 0.45)), 1.0, rng.uniform(-0.6, 0.6), 0.55)
        t += rng.uniform(0.25, 0.7)
    chord_pad(b[0] - 1.0, b[2] - b[0] + 1.0, "Dm", 0.4, attack=2.5, release=2.0, bright=900)
    # X-ray rings
    for k in range(6):
        add(b[1] + 0.3 + k * (b[2] - b[1] - 0.6) / 6, bell(86 - k * 2, 3.0, 0.25), 1.0, 0.0, 0.5)
    # the Ledger: a steady chorale
    t = b[2] - 0.3
    for name in ["D", "A7", "Bm", "G", "D", "A7", "D"]:
        chord_pad(t, 3.0, name, 0.55, attack=0.9, release=1.4, bright=1400)
        t += 2.9
    for k in range(3):
        ambience(whoosh(0.35, 800, 2500, 0.5), b[4] + 0.5 + k * 0.45, 1.0, 0.2)
    theme(b[4] + 1.8, 72, (0, 4), "major", music_box, 0.7, send=0.5)


def chapter_5() -> None:
    s = "ch05"
    b = [beat(s, i) for i in range(6)]
    add(b[0] + 0.2, celesta(93, 3.0, 0.8), 1.0, 0.0, 0.5)
    add(b[0] + 0.2, celesta(86, 3.0, 0.6), 1.0, 0.0, 0.5)
    t = theme(b[0] + 3.2, 84, (0, 16), "major", music_box, 0.85, send=0.4, accomp="waltz", accomp_vel=0.8, pad=1700, pad_vel=0.5)
    theme(b[0] + 3.2 + 8 * 3 * 60 / 84, 84, (8, 16), "major", celesta, 0.4, transpose=12, send=0.5, pan=0.4)
    theme(t, 84, (8, 16), "major", strings_melody, 0.9, send=0.45, accomp="waltz", accomp_vel=0.9, pad=2000, pad_vel=0.6)
    for k in range(1, 6):
        ambience(highpass(noise(2.5), 5000) * np.exp(-times(2.5) * 1.6) * 0.06, b[k] - 0.1, 1.0, 0.0, 0.6)
    ambience(waves(b[5] - b[4]), b[4] - 0.5, 1.2, -0.3)
    school = cue_start(s, 1, 1) + 2.2
    for k in range(4):
        add(school + k * 0.42, bell(91, 1.6, 0.35), 1.0, 0.5, 0.4)


def strings_melody(m: float, dur: float, vel: float = 1.0) -> np.ndarray:
    return strings([m], max(0.5, dur - 1.0), vel * 1.6, attack=0.12, release=0.6, bright=3200, vibrato=0.005)


def chapter_6() -> None:
    s = "ch06"
    b = [beat(s, i) for i in range(5)]
    # gold leaf: a glittering run
    arpeggio(b[0] - 0.4, 3.0, [82, 86, 89, 94], 0.07, celesta, 0.35, True, 0.8)
    # Mr. Glister's waltz, in B flat and in brass
    glister_tune = [(0, 1, 70), (1, 1, 74), (2, 1, 77), (3, 2, 82), (5, 1, 81), (6, 1, 79), (7, 1, 77), (8, 1, 75),
                    (9, 3, 74), (12, 1, 72), (13, 1, 75), (14, 1, 79), (15, 2, 84), (17, 1, 82), (18, 1, 81),
                    (19, 1, 79), (20, 1, 77), (21, 3, 77)]
    chords = ["Bb", "Bb", "Eb", "Bb", "F", "F", "Bb", "Bb"]
    spb = 60 / 138
    start = b[1] - 0.6
    rounds = int((b[4] - start) / (24 * spb)) + 1
    for r in range(rounds):
        t0 = start + r * 24 * spb
        for beat_at, d, m in glister_tune:
            add(t0 + beat_at * spb, brass(m, d * spb * 0.92, 0.85), 1.0, 0.15, 0.25)
        for bar, name in enumerate(chords):
            root, voicing = CHORDS[name]
            at = t0 + bar * 3 * spb
            if at > b[4] - 0.3:
                break
            add(at, tuba(root - 12, spb * 0.9, 1.0), 1.0, -0.2, 0.2)
            for k in (1, 2):
                for m in voicing:
                    add(at + k * spb, brass(m, spb * 0.45, 0.3), 1.0, 0.35, 0.2)
            add(at + spb, highpass(noise(0.12), 6000) * np.exp(-times(0.12) * 40) * 0.08, 1.0, 0.5, 0.1)
    arpeggio(b[2] - 0.2, 2.5, [94, 98, 101, 106], 0.06, celesta, 0.3, True, 0.8)
    ambience(crackle(8.5), b[2] + 0.2, 0.9, 0.45, 0.15)
    ambience(crowd(b[4] - b[3] + 1.0), b[3] - 0.5, 1.0)
    add(b[3] + 0.3, cheer(), 1.0, 0.0, 0.3)
    coins_at = cue_start(s, 3, 1)
    for k in range(7):
        t = times(0.3)
        ping = np.sin(2 * np.pi * rng.uniform(4200, 5600) * t) * np.exp(-t * 24) * 0.07
        add(coins_at + 0.15 + k * 0.24 + 0.45, ping.astype(np.float32), 1.0, 0.3, 0.2)
    # the seal: the tune sours
    chord_pad(b[4] - 0.2, scene_end(s) - b[4] + 0.5, "Edim", 0.55, attack=0.8, release=2.0, bright=900, octave=-12)
    add(b[4] - 0.2, brass(46 - 12, 2.5, 0.9), 1.0, -0.2, 0.4)


def chapter_7() -> None:
    s = "ch07"
    b = [beat(s, i) for i in range(7)]
    end = scene_end(s)
    # drone and heartbeat
    t = times(end - g(s, 1.0))
    drone = (np.sin(2 * np.pi * mtof(38) * t) + 0.5 * np.sin(2 * np.pi * mtof(45) * t + 1.0)
             + 0.15 * lowpass(saw(mtof(26), t), 300, 2)) * 0.065
    ambience((drone * smooth_env(len(t), 4.0, 3.0)).astype(np.float32), g(s, 1.0), 1.0, 0.0, 0.3)
    k = 0
    while b[1] + k * 1.05 < end - 1.0:
        at = b[1] + k * 1.05
        if not (b[6] - 0.2 <= at < b[6] + 3.0):
            add(at, thump(0.55), 1.0, 0.0, 0.1)
            add(at + 0.22, thump(0.35), 1.0, 0.0, 0.1)
        k += 1
    # liquid nitrogen and frost
    ambience(hiss(b[2] - b[1] + 2.0, 1800), b[1] + 0.5, 1.0, -0.2)
    tt = b[1] + 2.0
    while tt < b[2] + 1.0:
        add(tt, celesta(int(rng.choice([93, 95, 98, 100])), 1.4, 0.22), 1.0, rng.uniform(-0.7, 0.7), 0.5)
        tt += rng.uniform(0.15, 0.45)
    # it lifts at one corner, and no more: a question
    add(b[2] + 2.2, strings([81, 82], 3.0, 0.5, attack=0.8, release=1.5, bright=2500), 1.0, 0.3, 0.5)
    # fall; and fall; and fall; and never reach nothing
    onsets = speech_onsets(s, 3)
    first = onsets[0]
    falls = [first + 0.55 * ((onsets[1] if len(onsets) > 1 else first + 2.6) - first)]
    falls += [o + 0.3 for o in onsets[1:3]]
    for note, at in zip((57, 53, 50), falls):
        add(at, piano(note, 3.5, 0.95), 1.0, 0.0, 0.45)
    never = onsets[3] if len(onsets) > 3 else falls[-1] + 1.5
    add(never + 0.2, strings([62, 63, 68], 4.5, 0.45, attack=1.0, release=2.0, bright=1800), 1.0, 0.0, 0.5)
    # Mr. Glister at the door
    ambience(creak(), b[4] - 0.6, 1.0, 0.4)
    add(b[4] + 0.6, brass(34, 4.0, 0.7), 1.0, -0.2, 0.4)
    add(b[4] + 0.6, brass(41, 4.0, 0.45), 1.0, -0.2, 0.4)
    add(b[4] + 0.6, brass(46 - 12, 4.0, 0.4), 1.0, -0.2, 0.4)
    # "I would know": the Ledger's warmth
    chord_pad(b[6] - 0.2, end - b[6] + 1.5, "D", 0.7, attack=1.2, release=3.0, bright=1500)
    add(b[6] + 2.0, music_box(74, 3.0, 0.7), 1.0, 0.0, 0.5)


def chapter_8() -> None:
    s = "ch08"
    b = [beat(s, i) for i in range(5)]
    end = scene_end(s)
    # FAILED
    for m in (26, 33, 38, 41):
        add(b[0] + 1.0, piano(m, 4.0, 0.9), 1.0, 0.0, 0.5)
    add(b[0] + 1.0, thump(1.0), 1.0, 0.0, 0.3)
    ambience(scratch(2.8), b[0] + 1.0, 1.0, 0.2)
    chord_pad(b[0] + 1.0, b[1] - b[0], "Dm", 0.4, attack=2.5, release=1.5, bright=700, octave=-12)
    for k in range(4):
        ambience(whoosh(0.7, 500, 3000, 0.6), b[0] + 6.5 + k * 0.6, 1.0, 0.6 - k * 0.4)
    # the bubble bursts
    for k in range(3):
        ambience(whoosh(0.9, 300, 2600, 0.9), b[1] - 0.8 + k * 0.5, 1.0, -0.5 + k * 0.5)
    add(b[1] + 1.4, thump(1.2), 1.0, 0.0, 0.5)
    add(b[1] + 1.4, lowpass(noise(2.0), 200, 2) * np.exp(-times(2.0) * 2.0) * 0.5, 1.0, 0.0, 0.5)
    # stones and letters
    add(b[2] + 2.3, glass(1.0), 1.0, 0.3, 0.3)
    for k in range(4):
        add(b[2] + 3.5 + k * 0.9, thump(0.25), 1.0, -0.3, 0.2)
    theme(b[2] + 1.5, 54, (8, 16), "minor", cello, 0.75, send=0.4, pad=800, pad_vel=0.35)
    # snow, and Mr. Thrum
    ambience(wind(end - b[4] + 1.0, 0.7), b[4] - 1.0)
    theme(b[4] + 0.2, 50, (0, 4), "minor", music_box, 0.6, send=0.6)
    chord_pad(b[4] - 0.5, end - b[4] + 1.0, "Dm", 0.45, attack=3.0, release=2.5, bright=800)
    add(beat_end(s, 4) + 0.2, bell(50, 9.0, 0.9), 1.0, -0.4, 0.6)
    add(beat_end(s, 4) + 0.3, lowpass(noise(0.5), 1200, 2) * np.exp(-times(0.5) * 9) * 0.12, 1.0, -0.6, 0.2)


def chapter_9() -> None:
    s = "ch09"
    b = [beat(s, i) for i in range(4)]
    end = scene_end(s)
    # from silence: one high note, then arpeggios gathering as the marks gather
    add(g(s, 0.8), strings([86], b[0] - g(s, 0.8) + 3.0, 0.5, attack=4.0, release=2.0, bright=3000), 1.0, 0.0, 0.5)
    t, step = b[0], 0.5
    while t < b[1] - 0.6:
        add(t, celesta(int(rng.choice([74, 78, 81, 85, 86, 90])), 2.2, 0.3 + 0.3 * (t - b[0]) / (b[1] - b[0])), 1.0, rng.uniform(-0.6, 0.6), 0.5)
        t += step
        step = max(0.09, step * 0.95)
    chord_pad(b[0] + 3.0, b[1] - b[0], "D", 0.5, attack=6.0, release=2.0, bright=1300)
    # 2061: a new and quieter note
    chord_pad(b[1] - 0.3, b[2] - b[1] + 1.5, "D", 0.85, attack=1.6, release=2.5, bright=2600)
    chord_pad(b[1] - 0.3, b[2] - b[1] + 1.5, "D", 0.6, attack=1.6, release=2.5, bright=2600, octave=12)
    add(b[1] + 4.0, hum(74, 6.0, 0.6), 1.0, -0.2, 0.6)
    add(b[1] + 4.0, hum(81, 6.0, 0.45), 1.0, 0.2, 0.6)
    # the train and the river
    ambience(whoosh(4.0, 200, 1400, 0.8), b[2] - 0.5, 1.0, 0.0)
    add(b[2] + 1.92, splash(0.35, 0.5), 1.0, 0.3, 0.3)
    add(b[2] + 2.74, splash(0.8), 1.0, 0.35, 0.35)
    theme(b[2] - 0.2, 88, (12, 16), "major", music_box, 0.8, send=0.45, accomp="waltz", accomp_vel=0.7, pad=1800, pad_vel=0.5)
    # the forest on the Heap
    birdsong(b[3] - 0.5, end - b[3] + 1.0, 1.6, 0.3)
    chord_pad(b[3] - 0.3, end - b[3] + 1.0, "G", 0.55, attack=1.5, release=2.0, bright=1600)


def chapter_10() -> None:
    s = "ch10"
    b = [beat(s, i) for i in range(6)]
    end = scene_end(s)
    birdsong(g(s, 1.0), b[1] - g(s, 1.0), 0.8, -0.5)
    t = theme(b[0] - 0.6, 80, (0, 16), "major", music_box, 0.8, send=0.45, accomp="waltz", accomp_vel=0.6, pad=1700, pad_vel=0.5)
    _ = t
    for k in range(5):
        ambience(bandpass(noise(0.65), 1500, 5000) * 0.05 * np.abs(np.sin(2 * np.pi * 7 * times(0.65))), b[1] + 0.9 + k * 0.75, 1.0, 0.3)
    # the flame test
    ambience(hiss(b[4] - b[3], 900), b[3], 1.0, 0.1)
    add(b[3] + 2.4, lowpass(noise(0.8), 600, 2) * np.exp(-times(0.8) * 5) * 0.4, 1.0, 0.0, 0.4)
    arpeggio(b[3] + 2.4, 2.4, [81, 86, 90, 93], 0.09, celesta, 0.4, True, 0.5)
    # the machines dream still
    arpeggio(b[4], 4.0, [74, 78, 81, 85, 88], 0.15, celesta, 0.35, True, 0.6)
    # somebody was me: the final cadence
    chord_pad(b[5] - 0.4, end - b[5] + 2.0, "A7", 0.5, attack=0.8, release=0.8, bright=1500)
    arpeggio(b[5] + 1.5, 2.8, [81, 85, 88, 93, 97], 0.16, celesta, 0.26, True, 0.2)
    chord_pad(beat_end(s, 5) - 0.2, end - beat_end(s, 5) + 14.0, "D", 0.8, attack=1.5, release=5.0, bright=1800)
    add(beat_end(s, 5) - 0.1, music_box(74, 4.0, 0.9), 1.0, 0.0, 0.5)
    add(beat_end(s, 5) - 0.1, music_box(81, 4.0, 0.6), 1.0, 0.0, 0.5)


def coda_and_credits() -> None:
    c, r = "coda", "credits"
    arpeggio(g(c, 1.0), 2.8, [93, 97, 100], 0.11, celesta, 0.3, True, 0.4)
    chord_pad(g(c, 2.0), SCENES[c]["length"], "D", 0.55, attack=3.0, release=3.0, bright=1500, octave=12)
    theme(g(c, 3.0), 60, (12, 16), "major", music_box, 0.75, send=0.55)
    theme(g(r, 0.5), 76, (0, 8), "major", music_box, 0.7, send=0.5, pad=1400, pad_vel=0.45)


def transitions() -> None:
    """A soft bed under each dissolve from one section to the next, so the story runs on
    without a break."""
    for scene, chord in (("ch02", "Dm"), ("ch03", "D"), ("ch04", "Dm"), ("ch05", "D"), ("ch06", "Bb"),
                         ("ch07", "Dm"), ("ch08", "Dm"), ("ch10", "D")):
        chord_pad(g(scene, 0.0), SCENES[scene]["overlap"] + 2.0, chord, 0.28, attack=1.0, release=2.0, bright=1000)


def reverb(x: np.ndarray, seconds: float = 2.6, seed: int = 0) -> np.ndarray:
    local = np.random.default_rng(seed)
    t = np.arange(int(seconds * SR)) / SR
    ir = local.standard_normal(len(t)) * np.exp(-6.9 * t / seconds)
    ir = 0.6 * lowpass(ir, 5500, 2) + 0.4 * lowpass(ir * np.exp(-3.0 * t), 2200, 2)
    pre = np.zeros(int(0.022 * SR))
    ir = np.concatenate([pre, ir])
    ir /= np.sqrt(np.sum(ir ** 2))
    return oaconvolve(x, ir)[: len(x)].astype(np.float32)


def main() -> None:
    title()
    chapter_1()
    chapter_2()
    chapter_3()
    chapter_4()
    chapter_5()
    chapter_6()
    chapter_7()
    chapter_8()
    chapter_9()
    chapter_10()
    coda_and_credits()
    transitions()
    out = dry.copy()
    out[0] += reverb(wet[0], seed=1) * 0.55
    out[1] += reverb(wet[1], seed=2) * 0.55
    out = highpass(out, 35, 2).astype(np.float32)
    # loudness: aim the full score at about -21 LUFS, peaks under -2 dBFS
    try:
        import pyloudnorm
        meter = pyloudnorm.Meter(SR)
        loud = meter.integrated_loudness(out.T)
        out *= 10 ** ((-21.0 - loud) / 20)
        print(f"score loudness {loud:.1f} LUFS -> -21.0 LUFS")
    except ImportError:
        out *= 0.1 / (np.sqrt(np.mean(out ** 2)) + 1e-9)
    peak = float(np.max(np.abs(out)))
    if peak > 0.79:
        # a gentle soft clip keeps rare peaks under the ceiling
        out = np.tanh(out / 0.79) * 0.79
    print(f"peak {20 * np.log10(max(peak, 1e-9)):.1f} dBFS, {out.shape[1] / SR:.1f} s")
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "score.wav"
        sf.write(wav, out.T, SR, subtype="PCM_16")
        subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(wav),
                        "-c:a", "libvorbis", "-q:a", "5", str(ROOT / "media/score.ogg")], check=True)


if __name__ == "__main__":
    main()
