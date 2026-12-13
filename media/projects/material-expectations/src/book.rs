//! The book the film is printed in: paper, engraving patterns, the plate frame, chapter
//! cards, element tiles and the captions under each plate.
use crate::narration::{Line, SceneTiming};
use crate::style::*;
use fframes::{BreakLinesOpts, FFramesContext, FontQuery, FontStyle, Frame, Svgr, TextAlign, svgr};

/// Patterns, gradients and filters referenced by every scene (`url(#id)`).
pub fn defs() -> Svgr<'static> {
    svgr!(
        <defs>
            <pattern id="hatch-1" patternUnits="userSpaceOnUse" width="8" height="8" patternTransform="rotate(42)">
                <line x1="0" y1="0" x2="0" y2="8" stroke="#21180f" stroke-width="0.9" />
            </pattern>
            <pattern id="hatch-2" patternUnits="userSpaceOnUse" width="5.5" height="5.5" patternTransform="rotate(42)">
                <line x1="0" y1="0" x2="0" y2="5.5" stroke="#21180f" stroke-width="1.05" />
            </pattern>
            <pattern id="hatch-3" patternUnits="userSpaceOnUse" width="5" height="5" patternTransform="rotate(42)">
                <line x1="0" y1="0" x2="0" y2="5" stroke="#21180f" stroke-width="1" />
                <line x1="0" y1="0" x2="5" y2="0" stroke="#21180f" stroke-width="0.8" />
            </pattern>
            <pattern id="hatch-4" patternUnits="userSpaceOnUse" width="3.6" height="3.6" patternTransform="rotate(38)">
                <line x1="0" y1="0" x2="0" y2="3.6" stroke="#21180f" stroke-width="1.1" />
                <line x1="0" y1="0" x2="3.6" y2="0" stroke="#21180f" stroke-width="1" />
            </pattern>
            <pattern id="hatch-h" patternUnits="userSpaceOnUse" width="10" height="6">
                <line x1="0" y1="3" x2="10" y2="3" stroke="#21180f" stroke-width="0.8" />
            </pattern>
            <pattern id="hatch-h2" patternUnits="userSpaceOnUse" width="10" height="4">
                <line x1="0" y1="2" x2="10" y2="2" stroke="#21180f" stroke-width="1" />
            </pattern>
            <pattern id="hatch-v" patternUnits="userSpaceOnUse" width="6" height="10">
                <line x1="3" y1="0" x2="3" y2="10" stroke="#21180f" stroke-width="0.9" />
            </pattern>
            <pattern id="hatch-light" patternUnits="userSpaceOnUse" width="6" height="6" patternTransform="rotate(-38)">
                <line x1="0" y1="0" x2="0" y2="6" stroke="#f4e9d2" stroke-width="0.8" />
            </pattern>
            <pattern id="bricks" patternUnits="userSpaceOnUse" width="36" height="16">
                <path d="M0 0.5 H36 M0 8.5 H36 M0.5 0 V8 M18.5 8 V16" stroke="#21180f" stroke-width="1" fill="none" />
            </pattern>
            <pattern id="stipple" patternUnits="userSpaceOnUse" width="9" height="9">
                <circle cx="2" cy="2" r="0.8" fill="#21180f" />
                <circle cx="6.5" cy="6" r="0.7" fill="#21180f" />
            </pattern>
            <pattern id="graph-paper" patternUnits="userSpaceOnUse" width="40" height="40">
                <path d="M0 0.5 H40 M0.5 0 V40" stroke="#7b9a8c" stroke-width="1" fill="none" />
                <path d="M0 10.5 H40 M0 20.5 H40 M0 30.5 H40 M10.5 0 V40 M20.5 0 V40 M30.5 0 V40" stroke="#a9bfb3" stroke-width="0.6" fill="none" />
            </pattern>
            <radialGradient id="glow-lamp">
                <stop offset="0" stop-color="#ffe2a8" stop-opacity="0.95" />
                <stop offset="0.35" stop-color="#ffc56b" stop-opacity="0.5" />
                <stop offset="1" stop-color="#e08a2c" stop-opacity="0" />
            </radialGradient>
            <radialGradient id="glow-green">
                <stop offset="0" stop-color="#d7ffc9" stop-opacity="1" />
                <stop offset="0.25" stop-color="#5dff3a" stop-opacity="0.65" />
                <stop offset="1" stop-color="#2a9e1a" stop-opacity="0" />
            </radialGradient>
            <radialGradient id="glow-blue">
                <stop offset="0" stop-color="#e8fbff" stop-opacity="1" />
                <stop offset="0.3" stop-color="#9fe3ff" stop-opacity="0.6" />
                <stop offset="1" stop-color="#3f8fc0" stop-opacity="0" />
            </radialGradient>
            <radialGradient id="glow-gold">
                <stop offset="0" stop-color="#fff2c4" stop-opacity="1" />
                <stop offset="0.35" stop-color="#d9a93b" stop-opacity="0.55" />
                <stop offset="1" stop-color="#9c6b17" stop-opacity="0" />
            </radialGradient>
            <radialGradient id="glow-white">
                <stop offset="0" stop-color="#ffffff" stop-opacity="0.9" />
                <stop offset="1" stop-color="#ffffff" stop-opacity="0" />
            </radialGradient>
            <radialGradient id="glow-red">
                <stop offset="0" stop-color="#ffb199" stop-opacity="0.9" />
                <stop offset="0.4" stop-color="#d2452c" stop-opacity="0.45" />
                <stop offset="1" stop-color="#7d1d12" stop-opacity="0" />
            </radialGradient>
            <radialGradient id="vignette" cx="0.5" cy="0.47" r="0.75">
                <stop offset="0.55" stop-color="#2a1c10" stop-opacity="0" />
                <stop offset="1" stop-color="#2a1c10" stop-opacity="0.55" />
            </radialGradient>
            <radialGradient id="plate-vignette" cx="0.5" cy="0.5" r="0.72">
                <stop offset="0.6" stop-color="#140d06" stop-opacity="0" />
                <stop offset="1" stop-color="#140d06" stop-opacity="0.38" />
            </radialGradient>
            <linearGradient id="sky-night" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#0f141b" />
                <stop offset="0.7" stop-color="#25303d" />
                <stop offset="1" stop-color="#3a4450" />
            </linearGradient>
            <linearGradient id="sky-smog" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#6e6758" />
                <stop offset="0.6" stop-color="#a39a83" />
                <stop offset="1" stop-color="#c9bc9b" />
            </linearGradient>
            <linearGradient id="sky-dusk" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#2b2f45" />
                <stop offset="0.55" stop-color="#7a5a63" />
                <stop offset="1" stop-color="#d9946a" />
            </linearGradient>
            <linearGradient id="sky-day" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#7fb4d6" />
                <stop offset="0.7" stop-color="#cfe3e6" />
                <stop offset="1" stop-color="#f1ead2" />
            </linearGradient>
            <linearGradient id="sky-gold" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#6d87b0" />
                <stop offset="0.55" stop-color="#e8b980" />
                <stop offset="1" stop-color="#f6d79c" />
            </linearGradient>
            <linearGradient id="water-night" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#2a3644" />
                <stop offset="1" stop-color="#0e1218" />
            </linearGradient>
            <linearGradient id="water-day" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#5d97b3" />
                <stop offset="1" stop-color="#2c5b78" />
            </linearGradient>
            <linearGradient id="fade-down" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="#000000" stop-opacity="0" />
                <stop offset="1" stop-color="#000000" stop-opacity="0.55" />
            </linearGradient>
            <linearGradient id="green-line" x1="0" y1="0" x2="1" y2="0">
                <stop offset="0" stop-color="#5dff3a" stop-opacity="0" />
                <stop offset="0.2" stop-color="#5dff3a" stop-opacity="1" />
                <stop offset="0.8" stop-color="#5dff3a" stop-opacity="1" />
                <stop offset="1" stop-color="#5dff3a" stop-opacity="0" />
            </linearGradient>
            <filter id="soft" x="-50%" y="-50%" width="200%" height="200%">
                <feGaussianBlur stdDeviation="3" />
            </filter>
            <filter id="softer" x="-50%" y="-50%" width="200%" height="200%">
                <feGaussianBlur stdDeviation="9" />
            </filter>
            <clipPath id="plate-clip">
                <rect x="0" y="0" width="1620" height="792" />
            </clipPath>
        </defs>
    )
}

/// Draws `content` (laid out on a 1620 x 792 plate) into the page with an engraved border.
/// `gilt` turns the border to gold, for Mr. Glister. `texture` is laid over the content
/// (the paper, multiplied, so the plate looks printed on it).
pub fn plate<'a>(content: Svgr<'a>, opacity: f32, gilt: f32, texture: Svgr<'a>) -> Svgr<'a> {
    let rule = mix(INK, GOLD_DEEP, gilt);
    let inner = mix(INK, GOLD, gilt);
    let gilt_glow = if gilt > 0.01 {
        svgr!(<rect x="-14" y="-14" width={PLATE_W + 28.0} height={PLATE_H + 28.0} fill="none" stroke={GOLD} stroke-width="9" opacity={gilt * 0.55} />)
    } else {
        Svgr::default()
    };
    svgr!(
        <g transform={format!("translate({PLATE_X} {PLATE_Y})")} opacity={opacity}>
            <g clip-path="url(#plate-clip)">
                {content}
                {texture}
                <rect x="0" y="0" width={PLATE_W} height={PLATE_H} fill="url(#plate-vignette)" />
            </g>
            {gilt_glow}
            <rect x="-9" y="-9" width={PLATE_W + 18.0} height={PLATE_H + 18.0} fill="none" stroke={rule.clone()} stroke-width="3.2" />
            <rect x="0" y="0" width={PLATE_W} height={PLATE_H} fill="none" stroke={inner} stroke-width="1.3" />
            {corner(-9.0, -9.0, &rule)}
            {corner(PLATE_W + 9.0, -9.0, &rule)}
            {corner(-9.0, PLATE_H + 9.0, &rule)}
            {corner(PLATE_W + 9.0, PLATE_H + 9.0, &rule)}
        </g>
    )
}

fn corner(x: f32, y: f32, color: &str) -> Svgr<'static> {
    svgr!(
        <g transform={format!("translate({x} {y})")}>
            <rect x="-7" y="-7" width="14" height="14" fill={PAPER} stroke={color.to_owned()} stroke-width="2" />
            <rect x="-3" y="-3" width="6" height="6" fill={color.to_owned()} transform="rotate(45)" />
        </g>
    )
}

/// The ornament under chapter headings: a rule with a diamond and two dots.
pub fn rule(cx: f32, y: f32, half: f32, color: &str, opacity: f32) -> Svgr<'static> {
    svgr!(
        <g opacity={opacity} fill={color.to_owned()} stroke={color.to_owned()}>
            <path d={format!("M{} {y} H{} M{} {y} H{}", cx - half, cx - 22.0, cx + 22.0, cx + half)} stroke-width="1.6" fill="none" />
            <rect x={cx - 7.0} y={y - 7.0} width="14" height="14" transform={format!("rotate(45 {cx} {y})")} stroke="none" />
            <circle cx={cx - half - 9.0} cy={y} r="3" stroke="none" />
            <circle cx={cx + half + 9.0} cy={y} r="3" stroke="none" />
        </g>
    )
}

/// A cell of the periodic table, engraved: number, symbol and name.
#[allow(clippy::too_many_arguments)]
pub fn element_tile(
    x: f32,
    y: f32,
    size: f32,
    number: u32,
    symbol: &'static str,
    name: &'static str,
    ink: &str,
    glow: f32,
) -> Svgr<'static> {
    let s = size / 150.0;
    let glow_svg = if glow > 0.01 {
        svgr!(<circle cx="75" cy="72" r="120" fill="url(#glow-green)" opacity={glow} />)
    } else {
        Svgr::default()
    };
    svgr!(
        <g transform={format!("translate({x} {y}) scale({s})")}>
            {glow_svg}
            <rect x="0" y="0" width="150" height="150" fill={PAPER} fill-opacity="0.85" stroke={ink.to_owned()} stroke-width="3" />
            <rect x="7" y="7" width="136" height="136" fill="none" stroke={ink.to_owned()} stroke-width="1" />
            <text x="16" y="36" font-family={SERIF} font-size="24" fill={ink.to_owned()}>{number.to_string()}</text>
            <text x="75" y="104" text-anchor="middle" font-family={CANON} font-size="74" fill={ink.to_owned()}>{symbol}</text>
            <text x="75" y="133" text-anchor="middle" font-family={SERIF_SC} font-size="17" letter-spacing="1.5" fill={ink.to_owned()}>{name}</text>
        </g>
    )
}

/// The chapter card: number, rule, title and the chapter's element.
pub fn chapter_card(
    t: f32,
    timing: &SceneTiming,
    tile: (u32, &'static str, &'static str),
) -> Svgr<'static> {
    let a = ramp(t, 0.15, 1.1);
    let b = ramp(t, 0.9, 1.2);
    let c = ramp(t, 1.6, 1.3);
    let rise = |p: f32| (1.0 - p) * 18.0;
    let number = timing.number.to_uppercase();
    svgr!(
        <g>
            <text x="960" y={372.0 + rise(a)} text-anchor="middle" font-family={DISPLAY_SC} font-size="46" letter-spacing="9" fill={INK} opacity={a}>{number}</text>
            {rule(960.0, 424.0, 250.0 * b, INK, b)}
            <text x="960" y={548.0 + rise(b)} text-anchor="middle" font-family={SERIF} font-style="italic" font-size="84" fill={INK} opacity={b}>{timing.title}</text>
            <g opacity={c}>
                {element_tile(885.0, 640.0 + rise(c), 150.0, tile.0, tile.1, tile.2, INK, 0.0)}
            </g>
        </g>
    )
}

/// The caption cue of `lines` showing at scene second `t`, set below the plate.
pub fn captions<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    lines: &'static [Line],
    t: f32,
    color: &'a str,
) -> Svgr<'a> {
    let cues: Vec<_> = lines.iter().flat_map(|line| line.cues.iter()).collect();
    let mut out = Vec::new();
    for (i, cue) in cues.iter().enumerate() {
        let show_start = cue.start - 0.12;
        let natural_end = cue.end + 0.55;
        let show_end = cues
            .get(i + 1)
            .map_or(natural_end, |next| natural_end.min(next.start - 0.12));
        if t < show_start - 0.2 || t > show_end + 0.2 {
            continue;
        }
        let opacity = ramp(t, show_start, 0.16) * (1.0 - ramp(t, show_end - 0.16, 0.16));
        if opacity <= 0.001 {
            continue;
        }
        let font = FontQuery {
            family: SERIF,
            size: 41,
            weight: 400,
            style: FontStyle::Italic,
            ..Default::default()
        };
        // `x` is the left edge of the wrapping box; `TextAlign::Center` centres each line in it.
        let opts = BreakLinesOpts {
            font,
            width: 1540,
            line_height: 1.24,
            x: 190_usize,
            y: CAPTION_Y as usize,
            align: TextAlign::Center,
            fill: color,
            dominant_baseline: "auto",
            text_anchor: "start",
            opacity,
        };
        if let Some(text) = frame.text_break_lines(ctx, cue.text, opts) {
            out.push(text);
        }
    }
    // The wrapped text carries family, size and weight; the italic is inherited from here.
    svgr!(<g font-style="italic">{out}</g>)
}

/// Overall opacity of a scene: dissolves in over its overlap and out before it ends.
pub fn scene_fade(t: f32, timing: &SceneTiming, last: bool) -> f32 {
    let fade_in = if timing.overlap > 0.0 { ramp(t, 0.0, timing.overlap) } else { 1.0 };
    let fade_out = if last {
        1.0
    } else {
        1.0 - ramp(t, timing.length - crate::narration::XFADE, crate::narration::XFADE)
    };
    fade_in * fade_out
}

/// When the chapter card gives way to the plate (scene seconds): starts and duration.
pub fn card_to_plate(timing: &SceneTiming) -> (f32, f32) {
    (timing.heading_end + 0.15, 1.1)
}

/// The start (scene seconds) of narration line `i`, or the scene end if there is none.
pub fn beat(timing: &SceneTiming, i: usize) -> f32 {
    timing.lines.get(i).map_or(timing.length, |line| line.start)
}

/// The end (scene seconds) of narration line `i`.
pub fn beat_end(timing: &SceneTiming, i: usize) -> f32 {
    timing.lines.get(i).map_or(timing.length, |line| line.end)
}

/// A glowing vertical stroke of thallium green, centred on (x, cy), `height` tall.
pub fn green_line_vertical(x: f32, cy: f32, height: f32, opacity: f32) -> Svgr<'static> {
    if height < 0.5 || opacity <= 0.001 {
        return Svgr::default();
    }
    let y = cy - height / 2.0;
    svgr!(
        <g opacity={opacity}>
            <rect x={x - 22.0} y={y} width="44" height={height} fill={THALLIUM} opacity="0.12" />
            <rect x={x - 8.0} y={y} width="16" height={height} fill={THALLIUM} opacity="0.35" />
            <rect x={x - 2.2} y={y} width="4.4" height={height} fill="#d9ffcc" />
        </g>
    )
}

/// A glowing horizontal stroke of thallium green.
pub fn green_line(x: f32, y: f32, width: f32, opacity: f32) -> Svgr<'static> {
    if width < 0.5 || opacity <= 0.001 {
        return Svgr::default();
    }
    svgr!(
        <g opacity={opacity}>
            <rect x={x} y={y - 16.0} width={width} height="32" fill="url(#green-line)" opacity="0.22" />
            <rect x={x} y={y - 6.0} width={width} height="12" fill="url(#green-line)" opacity="0.45" />
            <rect x={x} y={y - 1.6} width={width} height="3.2" fill="url(#green-line)" />
        </g>
    )
}
