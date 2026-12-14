//! Mr. Thrum's shop on Lime Street Wharf, outside and in, at each moment of the story.
//!
//! Outside: a narrow, crooked three-storey shop squeezed between two warehouses, the river
//! and its barges beyond the quay to the left. Draw [`exterior`], then the people on the
//! pavement, then [`exterior_front`] (the lamp post they pass behind). [`FRONT`] says where
//! the door, windows, sign, kerb and lamp are, in plate coordinates; an adult on the
//! pavement stands about 170 units tall with their feet on `FRONT.ground`.
//!
//! Inside: the workshop, its long bench under the window, shelves of jars, the clock, the
//! stove. Draw [`interior_back`], then anyone standing behind the bench, then
//! [`interior_front`] (the bench and all that is on it), then anyone in front of it, then
//! [`interior_light`] (the lamp's glow and the dark of the corners) over everything.
//! [`WORKSHOP`] holds the anchors; an adult stands about 420 units tall on `WORKSHOP.floor`.
#![allow(dead_code)]

use crate::scenery::{self, Era};
use crate::sets::land::{self, Sky};
use crate::sets::street::{self, *};
use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

// ---------------------------------------------------------------------------- exterior

/// The moments the shop is seen from the street.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exterior {
    /// 2042: lamplit dusk, the day Tally is brought to the door.
    Evening2042,
    /// 2048: sunset, Mr. Glister's long shadow.
    Glister2048,
    /// 2048: night; Mr. Thrum ill upstairs, the workshop lit cold blue below.
    Night2048,
    /// 2048: a snowy winter night, one candle upstairs.
    Winter2048,
    /// 2074: a bright morning; the sign repainted Fenn & Thrum, flowers at the sills.
    Sunny2074,
    /// 2074: the same street at dusk; the lamp lit, the windows warm, stars over the river.
    Dusk2074,
}

/// Where things are on the shop front, in plate coordinates.
#[derive(Debug, Clone, Copy)]
pub struct ShopFront {
    /// The pavement at the building line: the feet of anyone at the door.
    pub ground: f32,
    /// The kerb's edge; the cobbled street starts just below it.
    pub kerb: f32,
    /// The door leaf.
    pub door: Rect,
    /// Where someone stands in the doorway (feet).
    pub threshold: P,
    /// The bow window, glazed part.
    pub bow_window: Rect,
    /// First-floor windows: left (Mr. Thrum's sitting room) and right (his bedroom).
    pub upstairs: [Rect; 2],
    /// The attic window.
    pub attic: Rect,
    /// The fascia board.
    pub sign: Rect,
    /// The hanging sign's board.
    pub hanging_sign: Rect,
    /// The gas lamp's foot.
    pub lamp: P,
    /// The shop's facade.
    pub shop: Rect,
    pub warehouse_left: Rect,
    pub warehouse_right: Rect,
    /// The open river to the left, beyond the quay.
    pub river: Rect,
}

pub const FRONT: ShopFront = ShopFront {
    ground: 668.0,
    kerb: 700.0,
    door: Rect::new(962.0, 456.0, 98.0, 212.0),
    threshold: (1011.0, 668.0),
    bow_window: Rect::new(716.0, 474.0, 214.0, 160.0),
    upstairs: [Rect::new(738.0, 224.0, 88.0, 116.0), Rect::new(934.0, 218.0, 88.0, 116.0)],
    attic: Rect::new(844.0, 128.0, 76.0, 58.0),
    sign: Rect::new(708.0, 362.0, 364.0, 58.0),
    hanging_sign: Rect::new(1104.0, 404.0, 124.0, 74.0),
    lamp: (1270.0, 700.0),
    shop: Rect::new(690.0, 118.0, 400.0, 550.0),
    warehouse_left: Rect::new(372.0, -30.0, 318.0, 698.0),
    warehouse_right: Rect::new(1090.0, -40.0, 392.0, 708.0),
    river: Rect::new(-20.0, 462.0, 410.0, 180.0),
};

fn light_of(m: Exterior) -> Light {
    match m {
        Exterior::Evening2042 => street::DUSK,
        Exterior::Glister2048 => street::SUNSET,
        Exterior::Night2048 => street::NIGHT,
        Exterior::Winter2048 => street::WINTER,
        Exterior::Sunny2074 => street::DAY,
        Exterior::Dusk2074 => street::DUSK,
    }
}

fn sky_of(m: Exterior, t: f32) -> Svgr<'static> {
    match m {
        Exterior::Evening2042 => svgr!(<g>
            {scenery::sky("sky-dusk", 0.18)}
            {scenery::stars(5, 40, t, (0.0, 0.0, 1620.0, 200.0), "#f6efd8")}
            {scenery::cloud(240.0 + t * 1.2, 120.0, 1.3, "#7a5a63", 0.7)}
            {scenery::cloud(1300.0 + t * 0.8, 90.0, 1.6, "#6d5160", 0.6)}
        </g>),
        Exterior::Glister2048 => svgr!(<g>
            {scenery::sky("sky-gold", 0.12)}
            <circle cx="150" cy="380" r="80" fill="url(#glow-gold)" opacity="0.9" />
            <circle cx="150" cy="380" r="30" fill="#fff0c2" opacity="0.9" />
            {scenery::cloud(500.0 + t, 140.0, 1.5, "#c77a55", 0.55)}
            {scenery::cloud(1250.0 + t * 0.7, 100.0, 1.8, "#b7705a", 0.5)}
        </g>),
        Exterior::Night2048 => svgr!(<g>
            {scenery::sky("sky-night", 0.28)}
            {scenery::stars(9, 140, t, (0.0, 0.0, 1620.0, 420.0), "#f3ead2")}
            {scenery::moon(230.0, 120.0, 22.0, 0.8)}
        </g>),
        Exterior::Winter2048 => svgr!(<g>
            {scenery::sky("sky-night", 0.22)}
            <rect x="-20" y="-20" width="1660" height="840" fill="#5a7394" opacity="0.25" />
            {scenery::cloud(300.0 + t, 110.0, 2.0, "#3c4b62", 0.8)}
            {scenery::cloud(1100.0 + t * 0.6, 80.0, 2.2, "#36445a", 0.8)}
        </g>),
        Exterior::Sunny2074 => svgr!(<g>
            {scenery::sky("sky-day", 0.08)}
            {scenery::cloud(300.0 + t * 2.0, 120.0, 1.4, "#f7f2e6", 0.9)}
            {scenery::cloud(1250.0 + t * 1.5, 80.0, 1.2, "#f7f2e6", 0.85)}
        </g>),
        Exterior::Dusk2074 => dusk_sky(t),
    }
}

/// The sky over Lime Street at dusk in 2074: deep blue overhead, violet, then rose and
/// amber low over the river where the sun went down, the first stars, a few lit clouds.
/// It runs far above the roofs, for a camera that looks up.
fn dusk_sky(t: f32) -> Svgr<'static> {
    let l = land::light(Sky::Dusk);
    svgr!(<g>
        <defs>
            <linearGradient id="shop-dusk-sky" gradientUnits="userSpaceOnUse" x1="0" y1="-640" x2="0" y2="470">
                <stop offset="0" stop-color="#121731" />
                <stop offset="0.34" stop-color={l.top} />
                <stop offset="0.62" stop-color="#5a4766" />
                <stop offset="0.8" stop-color={l.mid} />
                <stop offset="0.93" stop-color={l.low} />
                <stop offset="1" stop-color="#f4c58c" />
            </linearGradient>
            <radialGradient id="shop-dusk-glow" gradientUnits="userSpaceOnUse" cx="120" cy="470" r="720">
                <stop offset="0" stop-color={l.sun} stop-opacity="0.7" />
                <stop offset="0.35" stop-color={l.low} stop-opacity="0.35" />
                <stop offset="1" stop-color={l.low} stop-opacity="0" />
            </radialGradient>
        </defs>
        <rect x="-320" y="-900" width="2260" height="1720" fill="url(#shop-dusk-sky)" />
        <rect x="-320" y="-900" width="2260" height="1720" fill="url(#shop-dusk-glow)" />
        {land::stars(t, 120, 2074, (-80.0, -880.0, 1780.0, 560.0))}
        {land::cloud(260.0 + t * 2.2, 210.0, 330.0, Sky::Dusk, 41)}
        {land::cloud(1380.0 + t * 1.6, -150.0, 290.0, Sky::Dusk, 42)}
        {land::cloud(640.0 + t * 1.2, -330.0, 460.0, Sky::Dusk, 43)}
        <rect x="-320" y="-900" width="2260" height="1720" fill="url(#hatch-h)" opacity="0.08" />
    </g>)
}

/// The far bank across the river, the river itself, the quay and the barge.
fn river_view(m: Exterior, light: &Light, t: f32) -> Svgr<'static> {
    let era = if matches!(m, Exterior::Sunny2074 | Exterior::Dusk2074) { Era::Mended } else { Era::Drowned };
    let lit = light.glow();
    let far = light.paint("#55606d");
    let r = FRONT.river;
    let turbines = if !matches!(m, Exterior::Sunny2074 | Exterior::Dusk2074) {
        svgr!(<g>
            {scenery::turbine(90.0, 360.0, 0.45, t, 0.25, &light.paint("#6d7680"))}
            {scenery::turbine(260.0, 380.0, 0.35, t + 2.0, 0.3, &light.paint("#6d7680"))}
        </g>)
    } else {
        svgr!(<g>
            <path d="M-20 455 Q120 430 300 452 L380 452 L380 470 L-20 470 Z" fill={light.paint("#7aa35a")} opacity="0.7" />
        </g>)
    };
    let barge_light = Light { snow: light.snow, ..*light };
    svgr!(<g>
        {scenery::skyline(21, -60.0, 440.0, r.y + 2.0, 150.0, era, &far, &light.bright(LAMP), 0.4 * lit + 0.05, t)}
        {turbines}
        {street::river(r.y, r.bottom(), r.x, r.right(), light, t)}
        {street::barge(205.0, r.y + 128.0, 0.38, &barge_light, t)}
    </g>)
}

/// The quay's edge along the street on the left: granite coping, iron bollards, a chain.
fn quay(light: &Light) -> Svgr<'static> {
    let y = FRONT.river.bottom();
    let mut bollards = String::new();
    for x in [40.0, 170.0, 300.0] {
        let _ = write!(bollards, "M{} {} L{} {} Q{} {} {} {} Q{} {} {} {} L{} {} Z ", n(x - 9.0), n(y + 2.0), n(x - 7.0), n(y - 24.0), n(x - 12.0), n(y - 30.0), n(x), n(y - 32.0), n(x + 12.0), n(y - 30.0), n(x + 7.0), n(y - 24.0), n(x + 9.0), n(y + 2.0));
    }
    let chain = "M40 616 Q105 632 170 616 Q235 632 300 616";
    svgr!(<g>
        <rect x="-20" y={y} width={FRONT.warehouse_left.x + 20.0} height="12" fill={light.paint("#9a917f")} stroke={INK} stroke-width="0.9" />
        {street::brick_wall(Rect::new(-20.0, y + 12.0, FRONT.warehouse_left.x + 20.0, FRONT.ground - y - 12.0), &street::DARK, light, 77)}
        <path d={bollards} fill={light.paint("#25272a")} stroke={INK} stroke-width="0.9" />
        <path d={chain} fill="none" stroke={light.paint("#3a3a3a")} stroke-width="2.2" stroke-dasharray="3 1.5" />
        {street::snow_ledge(-20.0, y, FRONT.warehouse_left.x + 20.0, 5.0 * light.snow, 81)}
    </g>)
}

/// The shop's motto, in gilt on the bow window's glass.
pub const MOTTO: &str = "We Weigh What the Machines Dream";

/// The bow window: a glazed bay of small panes on a panelled stall riser under a lead
/// hood, its stepped shelves of jars lit from within.
fn bow_window(r: Rect, glow: Glow, light: &Light, t: f32) -> Svgr<'static> {
    let paint = light.paint("#2f4a3a");
    let k = match glow {
        Glow::Dark => 0.0,
        Glow::Warm(k) | Glow::Cold(k) | Glow::Candle(k) => k,
    };
    let inside = match glow {
        Glow::Cold(_) => "url(#st-cold)",
        Glow::Candle(_) => "url(#st-candle)",
        Glow::Warm(_) => "url(#st-warm)",
        Glow::Dark => "url(#st-depth)",
    };
    let bulge = 16.0;
    // stepped shelves of jars inside
    let mut jars = Vec::new();
    let mut rng = Rng::new(404);
    let colors = ["#6fb5d6", "#b04a6a", "#e2b04a", "#7fb85a", "#9b6ad1", "#d9e6ee", "#c96a2e"];
    for (row, y) in [r.y + r.h * 0.42, r.y + r.h * 0.72, r.bottom() - 6.0].iter().enumerate() {
        let mut x = r.x + 12.0 + row as f32 * 6.0;
        while x < r.right() - 20.0 {
            let w = rng.range(12.0, 20.0);
            let h = rng.range(22.0, 38.0) - row as f32 * 2.0;
            let c = light.bright(rng.pick(&colors));
            let level = rng.range(0.35, 0.8);
            jars.push(svgr!(<g>
                <rect x={x} y={y - h} width={w} height={h} rx="3" fill="#dfe9ee" fill-opacity="0.25" stroke={INK} stroke-width="0.7" />
                <rect x={x + 1.5} y={y - h * level} width={w - 3.0} height={h * level - 1.5} rx="2" fill={c} opacity="0.85" />
                <rect x={x + w * 0.2} y={y - h - 5.0} width={w * 0.6} height="5" rx="1.5" fill={light.paint("#6b4a2e")} stroke={INK} stroke-width="0.5" />
                <rect x={x + 2.0} y={y - h * 0.55} width={w - 4.0} height="6" fill="#efe6cf" opacity="0.85" />
                <path d={format!("M{} {}v{}", n(x + w * 0.25), n(y - h + 3.0), n(h - 6.0))} stroke="#ffffff" stroke-width="1.2" opacity="0.5" />
            </g>));
            x += w + rng.range(4.0, 10.0);
        }
        jars.push(svgr!(<rect x={r.x + 4.0} y={*y} width={r.w - 8.0} height="4" fill={light.paint("#5b4330")} />));
    }
    // panes: three faces of the bay, the side ones foreshortened
    let mut bars = String::new();
    let faces = [(r.x, r.x + r.w * 0.2), (r.x + r.w * 0.2, r.x + r.w * 0.8), (r.x + r.w * 0.8, r.right())];
    for (i, (x0, x1)) in faces.iter().enumerate() {
        let cols = if i == 1 { 4 } else { 1 };
        for c in 0..=cols {
            let x = x0 + (x1 - x0) * c as f32 / cols as f32;
            rect_to(&mut bars, x - 1.2, r.y, 2.4, r.h);
        }
        for rw in 1..4 {
            let y = r.y + r.h * rw as f32 / 4.0;
            rect_to(&mut bars, *x0, y - 1.0, x1 - x0, 2.0);
        }
    }
    let hood = format!(
        "M{} {} Q{} {} {} {} L{} {} Q{} {} {} {} Z",
        n(r.x - 10.0), n(r.y - 2.0), n(r.cx()), n(r.y - 2.0 - bulge), n(r.right() + 10.0), n(r.y - 2.0),
        n(r.right() + 6.0), n(r.y - 16.0), n(r.cx()), n(r.y - 30.0 - bulge), n(r.x - 6.0), n(r.y - 16.0)
    );
    let riser = Rect::new(r.x - 6.0, r.bottom(), r.w + 12.0, FRONT.ground - r.bottom());
    let spill = if k > 0.0 {
        let grad = if matches!(glow, Glow::Cold(_)) { "url(#glow-blue)" } else { "url(#glow-lamp)" };
        svgr!(<g>
            <circle cx={r.cx()} cy={r.cy()} r={r.w * 0.95} fill={grad} opacity={0.55 * k * light.glow()} />
            <ellipse cx={r.cx()} cy={FRONT.ground + 14.0} rx={r.w * 0.8} ry="22" fill={if matches!(glow, Glow::Cold(_)) { "url(#st-pool-cold)" } else { "url(#st-pool)" }} opacity={0.8 * k * light.glow()} />
        </g>)
    } else {
        Svgr::default()
    };
    let _ = t;
    svgr!(<g>
        {spill}
        <rect x={r.x - 4.0} y={r.y - 4.0} width={r.w + 8.0} height={r.h + 8.0} fill="#0f0a06" />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={inside} opacity={0.3 + 0.7 * k} />
        {jars}
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#st-sheen)" opacity={0.6 * (1.0 - 0.6 * k)} />
        <path d={bars} fill={paint.clone()} stroke={INK} stroke-width="0.35" />
        <rect x={r.x + 3.0} y={r.y + 3.0} width={r.w - 6.0} height="17" fill="#120c07" opacity="0.55" />
        <text x={r.cx()} y={r.y + 15.5} text-anchor="middle" font-family={SERIF} font-style="italic" font-size={street::fit_text(MOTTO, r.w - 16.0, 14.0, 0.43)} fill={light.bright("#e4bf5c")}>{MOTTO}</text>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="none" stroke={INK} stroke-width="1.6" />
        <path d={hood.clone()} fill={light.paint("#5b6168")} stroke={INK} stroke-width="1.0" />
        <path d={hood} fill="url(#hatch-1)" opacity="0.25" />
        {street::snow_ledge(r.x - 8.0, r.y - 16.0, r.w + 16.0, 7.0 * light.snow, 404)}
        <rect x={riser.x} y={riser.y} width={riser.w} height={riser.h} fill={paint.clone()} stroke={INK} stroke-width="1.0" />
        <rect x={riser.x + 10.0} y={riser.y + 6.0} width={riser.w * 0.44} height={riser.h - 12.0} fill="none" stroke={INK} stroke-width="0.7" opacity="0.7" />
        <rect x={riser.x + riser.w * 0.52} y={riser.y + 6.0} width={riser.w * 0.44} height={riser.h - 12.0} fill="none" stroke={INK} stroke-width="0.7" opacity="0.7" />
        <rect x={r.x - 10.0} y={r.bottom()} width={r.w + 20.0} height="7" fill={light.paint("#cbbb9b")} stroke={INK} stroke-width="0.8" />
        {street::snow_ledge(r.x - 10.0, r.bottom(), r.w + 20.0, 6.0 * light.snow, 405)}
    </g>)
}

/// A window box of flowers on a sill (2074).
fn window_box(r: Rect, light: &Light, seed: u64, t: f32) -> Svgr<'static> {
    let mut rng = Rng::new(seed);
    let mut stems = String::new();
    let mut blooms = Vec::new();
    let y = r.bottom() - 14.0;
    for i in 0..9 {
        let x = r.x + 4.0 + (r.w - 8.0) * i as f32 / 8.0;
        let h = 14.0 + rng.f() * 14.0;
        let sway = (t * 1.3 + i as f32).sin() * 1.5;
        let _ = write!(stems, "M{} {} q{} {} {} {}", n(x), n(y), n(sway), n(-h * 0.5), n(sway * 1.5), n(-h));
        let c = rng.pick(&["#d8414a", "#f2c14e", "#f4f0e6", "#c45ac8", "#e9783a"]);
        blooms.push(svgr!(<circle cx={x + sway * 1.5} cy={y - h} r={2.8 + rng.f() * 1.6} fill={light.paint(c)} stroke={INK} stroke-width="0.5" />));
    }
    svgr!(<g>
        <path d={stems} stroke={light.paint("#4f7a35")} stroke-width="1.4" fill="none" />
        {blooms}
        <rect x={r.x - 6.0} y={y} width={r.w + 12.0} height="16" fill={light.paint("#6b4a2e")} stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {}h{}", n(r.x - 4.0), n(y + 5.0), n(r.w + 8.0))} stroke={INK} stroke-width="0.6" opacity="0.5" />
    </g>)
}

/// The shop's facade, door, windows and signs.
fn facade(m: Exterior, light: &Light, t: f32) -> Svgr<'static> {
    let s = FRONT.shop;
    // 2074, morning or dusk: the repainted sign, flowers at the sills, a clean chimney
    let sunny = matches!(m, Exterior::Sunny2074 | Exterior::Dusk2074);
    let mut parts = Vec::new();
    // the gable and roof rising above the third storey
    let roof = [(s.x - 14.0, s.y + 8.0), (s.cx() - 30.0, -60.0), (s.cx() + 30.0, -60.0), (s.right() + 14.0, s.y + 8.0)];
    parts.push(street::slate_roof(&roof, light, 501, if sunny { 1.0 } else { 0.0 }, "shop-roof"));
    parts.push(street::chimney(s.x + 30.0, s.y - 6.0, 58.0, 70.0, 3, light, 502, t, if sunny { 0.0 } else { 1.0 }));
    // storeys: stock brick above a painted shopfront
    parts.push(street::brick_wall(Rect::new(s.x, s.y, s.w, FRONT.sign.y - s.y), &street::STOCK, light, 503));
    parts.push(street::quoins(s.x, s.y, FRONT.sign.y, 22.0, true, light));
    parts.push(street::quoins(s.right() - 22.0, s.y, FRONT.sign.y, 22.0, false, light));
    parts.push(street::string_course(s.x, s.right(), s.y, 8.0, light));
    // windows: dark, lit or with a candle, by moment
    let (left, right, attic) = match m {
        Exterior::Evening2042 => (Glow::Warm(0.7), Glow::Dark, Glow::Dark),
        Exterior::Glister2048 => (Glow::Dark, Glow::Dark, Glow::Dark),
        Exterior::Night2048 => (Glow::Dark, Glow::Candle(0.8), Glow::Dark),
        Exterior::Winter2048 => (Glow::Dark, Glow::Candle(1.0), Glow::Dark),
        Exterior::Sunny2074 => (Glow::Dark, Glow::Dark, Glow::Dark),
        Exterior::Dusk2074 => (Glow::Warm(0.85), Glow::Dark, Glow::Warm(0.6)),
    };
    let sash = Sash { curtains: Some("#7a3a2e"), ..street::SIX_OVER_SIX };
    parts.push(svgr!(<g transform={format!("rotate(-1.4 {} {})", n(FRONT.upstairs[0].cx()), n(FRONT.upstairs[0].cy()))}>
        {street::window(FRONT.upstairs[0], &sash, left, light, 511, t)}
    </g>));
    parts.push(svgr!(<g transform={format!("rotate(1.1 {} {})", n(FRONT.upstairs[1].cx()), n(FRONT.upstairs[1].cy()))}>
        {street::window(FRONT.upstairs[1], &Sash { curtains: Some("#e3d6bc"), ..street::SIX_OVER_SIX }, right, light, 512, t)}
    </g>));
    parts.push(street::window(FRONT.attic, &Sash { cols: 2, rows: 2, frame: "#ece3cf", curtains: None, arch: true }, attic, light, 513, t));
    if sunny {
        parts.push(window_box(FRONT.upstairs[0], light, 61, t));
        parts.push(window_box(FRONT.upstairs[1], light, 62, t));
    }
    // the shopfront: painted pilasters, fascia, bow window, door
    let green = if sunny { "#1f4a35" } else { "#24392f" };
    let pil = |x: f32| {
        svgr!(<g>
            <rect x={x} y={FRONT.sign.y - 4.0} width="18" height={FRONT.ground - FRONT.sign.y + 4.0} fill={light.paint(green)} stroke={INK} stroke-width="0.9" />
            <path d={format!("M{} {}v{}", n(x + 5.0), n(FRONT.sign.bottom() + 8.0), n(FRONT.ground - FRONT.sign.bottom() - 20.0))} stroke={INK} stroke-width="0.6" opacity="0.6" />
            <rect x={x - 3.0} y={FRONT.sign.bottom()} width="24" height="10" fill={light.paint(green)} stroke={INK} stroke-width="0.7" />
        </g>)
    };
    parts.push(svgr!(<rect x={s.x} y={FRONT.sign.y} width={s.w} height={FRONT.ground - FRONT.sign.y} fill={light.paint("#d9cdb2")} />));
    parts.push(svgr!(<rect x={s.x} y={FRONT.sign.y} width={s.w} height={FRONT.ground - FRONT.sign.y} fill="url(#hatch-1)" opacity="0.15" />));
    parts.push(pil(s.x + 2.0));
    parts.push(pil(940.0));
    parts.push(pil(s.right() - 20.0));
    let (title, trade, wear, gilt) = if sunny {
        ("Fenn & Thrum", "Assayers", 0.0, "#f2cf63")
    } else {
        ("A. Thrum", "Assayer of Predicted Matter", 0.55, "#d6ab4a")
    };
    parts.push(street::fascia(FRONT.sign, title, Some(trade), green, gilt, light, wear));
    let bow = match m {
        Exterior::Evening2042 => Glow::Warm(1.0),
        Exterior::Glister2048 => Glow::Warm(0.35),
        Exterior::Night2048 => Glow::Cold(1.0),
        Exterior::Winter2048 => Glow::Warm(0.25),
        Exterior::Sunny2074 => Glow::Dark,
        Exterior::Dusk2074 => Glow::Warm(0.9),
    };
    parts.push(bow_window(FRONT.bow_window, bow, light, t));
    let inside = match m {
        Exterior::Night2048 => Glow::Cold(0.8),
        Exterior::Evening2042 | Exterior::Dusk2074 => Glow::Warm(0.9),
        _ => Glow::Warm(0.4),
    };
    parts.push(street::door(FRONT.door, &DoorStyle { color: green, panels: 4, fanlight: false, knocker: true, letterbox: true }, light, 0.0, inside, t));
    // a little transom light over the door
    parts.push(svgr!(<g>
        <rect x={FRONT.door.x + 6.0} y={FRONT.door.y - 32.0} width={FRONT.door.w - 12.0} height="22" fill="#120c08" stroke={INK} stroke-width="0.8" />
        <rect x={FRONT.door.x + 8.0} y={FRONT.door.y - 30.0} width={FRONT.door.w - 16.0} height="18" fill={if inside == Glow::Cold(0.8) { "url(#st-cold)" } else { "url(#st-warm)" }} opacity={0.3 + 0.5 * light.glow()} />
        <text x={FRONT.door.cx()} y={FRONT.door.y - 16.0} text-anchor="middle" font-family={SERIF_SC} font-size="12" fill={light.bright("#e8c66a")}>"No. 7"</text>
    </g>));
    parts.push(street::hanging_sign(s.right(), FRONT.hanging_sign.y - 14.0, FRONT.hanging_sign.w, FRONT.hanging_sign.h, if sunny { ["Fenn & Thrum", "assays weighed"] } else { ["A. Thrum", "assays weighed"] }, green, gilt, light, t));
    parts.push(street::balance_emblem(s.right() + 18.0 + FRONT.hanging_sign.w * 0.5, FRONT.hanging_sign.bottom() + 26.0, 0.42, light, t));
    parts.push(street::drainpipe(s.right() - 2.0, s.y + 8.0, FRONT.ground, light));
    parts.push(svgr!(<rect x={s.x} y={s.y} width={s.w} height={s.h} fill="none" stroke={INK} stroke-width="1.3" />));
    // the crooked old house leans a little on its neighbour
    Svgr::from(vec![svgr!(<g transform={format!("skewX(-1.0) translate({} 0)", n(FRONT.ground * 0.0175))}>{Svgr::from(parts)}</g>)])
}

/// Long shadows across the street at sunset, from the left.
fn sunset_shadows(light: &Light) -> Svgr<'static> {
    if light.shadow <= 0.01 {
        return Svgr::default();
    }
    let a = light.shadow;
    let wl = FRONT.warehouse_left;
    let shade = format!(
        "M{} {} L{} {} L{} {} L{} {} Z",
        n(wl.right()), n(60.0), n(wl.right() + 160.0), n(60.0), n(wl.right() + 160.0 + FRONT.ground * 0.32), n(FRONT.ground), n(wl.right()), n(FRONT.ground)
    );
    let street_shadow = format!("M{} {} L{} {} L{} {} L{} {} Z", n(wl.right()), n(FRONT.ground), n(wl.right() + 380.0), n(FRONT.ground), n(wl.right() + 520.0), n(792.0), n(wl.right() + 40.0), n(792.0));
    svgr!(<g>
        <path d={shade} fill="#2a1424" opacity={0.32 * a} />
        <path d={street_shadow} fill="#2a1424" opacity={0.3 * a} />
        <rect x={FRONT.shop.right() - 6.0} y={FRONT.shop.y} width="6" height={FRONT.shop.h} fill="#ffd08a" opacity={0.35 * a} />
    </g>)
}

/// The street in front of the shop, at moment `m`: sky, river, warehouses, the shop, the
/// pavement and cobbles. Draw people next, then [`exterior_front`].
pub fn exterior(m: Exterior, t: f32) -> Svgr<'static> {
    exterior_with_sky(m, t, Svgr::default())
}

/// [`exterior`], with `in_sky` drawn over the sky and behind the far bank, the warehouses
/// and the shop: something seen in the sky above the street.
pub fn exterior_with_sky(m: Exterior, t: f32, in_sky: Svgr<'static>) -> Svgr<'static> {
    let light = light_of(m);
    let sunny = matches!(m, Exterior::Sunny2074 | Exterior::Dusk2074);
    let wl = FRONT.warehouse_left;
    let wr = FRONT.warehouse_right;
    let lit_wh = match m {
        Exterior::Evening2042 | Exterior::Night2048 => 0.6,
        Exterior::Dusk2074 => 0.35,
        _ => 0.0,
    };
    let bills: &[(&str, &str)] = if sunny {
        &[("Apprentices Welcome", "Fenn & Thrum, No. 7"), ("River Fete", "Saturday, by the Heap Wood")]
    } else if matches!(m, Exterior::Glister2048) {
        &[("Glisterium!", "lossless at room temperature"), ("Shares Now", "ask at the booth")]
    } else {
        &[("Cell-larks Wanted", "apply at the Heap, Erith"), ("Lost: One Cat", "answers to Boron")]
    };
    let snowing = if m == Exterior::Winter2048 { street::snowfall(t, 0.85) } else { Svgr::default() };
    let bicycle = if sunny { bicycle(wl.right() - 70.0, FRONT.ground, &light) } else { Svgr::default() };
    svgr!(<g>
        {street::defs()}
        {sky_of(m, t)}
        {in_sky}
        {river_view(m, &light, t)}
        {quay(&light)}
        {street::warehouse(wl, "Lime Street Bonded Stores", &light, 611, t, lit_wh)}
        {street::warehouse(wr, "Wharfinger's Warehouse", &light, 612, t, lit_wh)}
        {street::posters(Rect::new(wl.x + 30.0, 470.0, 170.0, 110.0), bills, &light, 613)}
        {facade(m, &light, t)}
        {street::barrel(wl.x + 40.0, FRONT.ground, 1.0, &light, 1)}
        {street::barrel(wl.x + 88.0, FRONT.ground, 0.92, &light, 2)}
        {street::crate_box(wl.x + 120.0, FRONT.ground, 76.0, 52.0, "CELLS", &light)}
        {street::crate_box(wl.x + 132.0, FRONT.ground - 52.0, 56.0, 40.0, "GLASS", &light)}
        {street::sack(wl.x + 220.0, FRONT.ground, 0.9, &light)}
        {bicycle}
        {street::pavement(Rect::new(-20.0, FRONT.ground, 1660.0, FRONT.kerb - FRONT.ground), &light, 621)}
        {street::cobbles(Rect::new(-20.0, FRONT.kerb, 1660.0, 812.0 - FRONT.kerb), &light, 622, if matches!(m, Exterior::Night2048 | Exterior::Evening2042) { 0.6 } else { 0.0 })}
        {sunset_shadows(&light)}
        {snowing}
    </g>)
}

/// What stands between the camera and anyone on the pavement: the gas lamp at the kerb.
pub fn exterior_front(m: Exterior, t: f32) -> Svgr<'static> {
    let light = light_of(m);
    let lit = match m {
        Exterior::Glister2048 | Exterior::Sunny2074 => 0.0,
        _ => 1.0,
    };
    street::gas_lamp(FRONT.lamp.0, FRONT.lamp.1, 330.0, lit, &light, t)
}

fn bicycle(x: f32, ground: f32, light: &Light) -> Svgr<'static> {
    let frame = light.paint("#2f6a8a");
    svgr!(<g transform={format!("translate({} {})", n(x), n(ground))}>
        <circle cx="-30" cy="-26" r="25" fill="none" stroke={light.paint("#25211d")} stroke-width="3" />
        <circle cx="34" cy="-26" r="25" fill="none" stroke={light.paint("#25211d")} stroke-width="3" />
        <path d="M-30 -26 L-4 -26 L18 -58 L-14 -58 Z M-4 -26 L-18 -66 M18 -58 L34 -26 M18 -58 L14 -72 L28 -74" fill="none" stroke={frame} stroke-width="3.2" stroke-linejoin="round" />
        <path d="M-24 -66 h12" stroke={INK} stroke-width="4" stroke-linecap="round" />
        <rect x="26" y="-90" width="24" height="16" fill={light.paint("#8a6a45")} stroke={INK} stroke-width="0.8" />
    </g>)
}

// ---------------------------------------------------------------------------- interior

/// The moments the workshop is seen from within.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interior {
    /// A warm oil lamp on the bench at night.
    Lamplight,
    /// A cold electric bench lamp, frost on the window (the night of the weighing).
    ColdNight,
    /// Daylight through the window, dust in the sunbeam.
    Daylight,
    /// 2074: busier, brighter; a chalkboard, plants, the cat.
    Sunny2074,
}

/// Anchor points of the workshop, in plate coordinates.
#[derive(Debug, Clone, Copy)]
pub struct Workshop {
    /// The floor line: everyone's feet.
    pub floor: f32,
    /// The bench: its top surface is at `bench.y`, it runs from `bench.x` to `bench.right()`.
    pub bench: Rect,
    /// The seat of the tall stool at the bench's right end: anchor a sitting figure's hip.
    pub stool: P,
    /// The window over the bench.
    pub window: Rect,
    /// The shelf boards, top to bottom (y), spanning `shelf_x`.
    pub shelves: [f32; 4],
    pub shelf_x: (f32, f32),
    /// The open Ledger's centre on the bench.
    pub ledger: P,
    /// The balance: the foot of its pillar on the bench.
    pub balance: P,
    /// The bench lamp's flame or bulb.
    pub lamp: P,
    /// The Bunsen burner's flame tip.
    pub burner: P,
    /// The microscope's eyepiece.
    pub microscope: P,
    pub clock: P,
    pub stove: Rect,
    /// The chalkboard (2074).
    pub chalkboard: Rect,
}

pub const WORKSHOP: Workshop = Workshop {
    floor: 764.0,
    bench: Rect::new(250.0, 554.0, 1210.0, 210.0),
    stool: (1540.0, 584.0),
    window: Rect::new(300.0, 120.0, 330.0, 300.0),
    shelves: [176.0, 282.0, 388.0, 494.0],
    shelf_x: (1060.0, 1610.0),
    ledger: (850.0, 540.0),
    balance: (640.0, 554.0),
    lamp: (470.0, 486.0),
    burner: (1018.0, 492.0),
    microscope: (1150.0, 470.0),
    clock: (760.0, 190.0),
    stove: Rect::new(40.0, 520.0, 150.0, 244.0),
    chalkboard: Rect::new(840.0, 120.0, 200.0, 150.0),
};

fn interior_light_of(m: Interior) -> Light {
    match m {
        Interior::Lamplight => Light { day: 0.38, tint: "#e2a058", tint_amount: 0.22, snow: 0.0, sun_dx: 0.0, shadow: 0.0, soot: 0.8 },
        Interior::ColdNight => Light { day: 0.32, tint: "#7fa4c6", tint_amount: 0.34, snow: 0.0, sun_dx: 0.0, shadow: 0.0, soot: 0.8 },
        Interior::Daylight => Light { day: 0.92, tint: "#fff0d2", tint_amount: 0.08, snow: 0.0, sun_dx: 0.0, shadow: 0.0, soot: 0.6 },
        Interior::Sunny2074 => Light { day: 1.0, tint: "#fff6de", tint_amount: 0.05, snow: 0.0, sun_dx: 0.0, shadow: 0.0, soot: 0.2 },
    }
}

/// The room behind the people: ceiling beams, plaster and panelling, the window and its view,
/// the clock, the shelves, the stove, the periodic table (or the 2074 chalkboard).
pub fn interior_back(m: Interior, t: f32) -> Svgr<'static> {
    let light = interior_light_of(m);
    let w = WORKSHOP;
    let wall = light.paint("#cdbb98");
    let mut stains = String::new();
    let mut rng = Rng::new(901);
    for _ in 0..10 {
        let x = rng.f() * 1620.0;
        let y = 60.0 + rng.f() * 360.0;
        let r = 20.0 + rng.f() * 50.0;
        let _ = write!(stains, "M{} {} q{} {} {} {} q{} {} {} {} Z", n(x), n(y), n(r), n(-r * 0.4), n(r * 1.6), n(r * 0.3), n(-r * 0.6), n(r * 0.8), n(-r * 1.6), n(-r * 0.3));
    }
    // panelling below the dado rail
    let dado = 470.0;
    let mut panels = String::new();
    let mut x = 0.0;
    while x < 1640.0 {
        rect_to(&mut panels, x + 10.0, dado + 16.0, 92.0, w.floor - dado - 36.0);
        x += 112.0;
    }
    let beams = {
        let mut b = String::new();
        for i in 0..4 {
            let bx = 120.0 + i as f32 * 470.0;
            let _ = write!(b, "M{} 0 L{} 0 L{} 46 L{} 46 Z ", n(bx), n(bx + 70.0), n(bx + 64.0), n(bx + 6.0));
        }
        b
    };
    let chalk_or_chart = if m == Interior::Sunny2074 { chalkboard(&light) } else { periodic_chart(&light) };
    svgr!(<g>
        {street::defs()}
        <rect x="-20" y="-20" width="1660" height="840" fill={wall.clone()} />
        <rect x="-20" y="-20" width="1660" height="840" fill="url(#stipple)" opacity="0.18" />
        <path d={stains} fill={light.paint("#8a7350")} opacity="0.18" />
        <rect x="-20" y="0" width="1660" height="46" fill={light.paint("#3d2c1d")} />
        <path d={beams} fill={light.paint("#5a4128")} stroke={INK} stroke-width="1" />
        <rect x="-20" y="40" width="1660" height="10" fill={light.paint("#2e2116")} />
        <rect x="-20" y={dado} width="1660" height={w.floor - dado} fill={light.paint("#6b4c30")} />
        <path d={panels} fill={light.paint("#7a5838")} stroke={INK} stroke-width="0.9" />
        <rect x="-20" y={dado} width="1660" height="16" fill={light.paint("#523a24")} stroke={INK} stroke-width="0.9" />
        <rect x="-20" y={w.floor - 20.0} width="1660" height="20" fill={light.paint("#3e2c1b")} stroke={INK} stroke-width="0.8" />
        {window_view(m, &light, t)}
        {chalk_or_chart}
        {wall_clock(w.clock.0, w.clock.1, &light, t)}
        {shelves(m, &light, t)}
        {stove(m, &light, t)}
        {floor(&light)}
    </g>)
}

/// The floorboards in front of the bench.
fn floor(light: &Light) -> Svgr<'static> {
    let y = WORKSHOP.floor;
    let mut boards = String::new();
    let mut x = -40.0;
    while x < 1700.0 {
        let _ = write!(boards, "M{} {} L{} {}", n(x), n(y), n(810.0 + (x - 810.0) * 1.25), n(800.0));
        x += 90.0;
    }
    svgr!(<g>
        <rect x="-20" y={y} width="1660" height="60" fill={light.paint("#6e5034")} />
        <path d={boards} stroke={INK} stroke-width="0.9" opacity="0.6" />
        <rect x="-20" y={y} width="1660" height="60" fill="url(#hatch-h)" opacity="0.2" />
    </g>)
}

/// The window over the bench: frame, panes, and the river beyond, by moment.
fn window_view(m: Interior, light: &Light, t: f32) -> Svgr<'static> {
    let r = WORKSHOP.window;
    let view: Svgr<'static> = match m {
        Interior::Lamplight | Interior::ColdNight => {
            let gl = street::NIGHT;
            svgr!(<g>
                <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#sky-night)" />
                {scenery::stars(41, 30, t, (r.x, r.y, r.w, r.h * 0.5), "#f3ead2")}
                {scenery::skyline(42, r.x - 20.0, r.right() + 20.0, r.y + r.h * 0.62, 70.0, Era::Drowned, "#232c37", LAMP, 0.4, t)}
                {street::river(r.y + r.h * 0.62, r.bottom(), r.x, r.right(), &gl, t)}
            </g>)
        }
        Interior::Daylight => svgr!(<g>
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#sky-day)" />
            {scenery::skyline(42, r.x - 20.0, r.right() + 20.0, r.y + r.h * 0.62, 70.0, Era::Drowned, "#8d98a3", LAMP, 0.0, t)}
            {street::river(r.y + r.h * 0.62, r.bottom(), r.x, r.right(), &street::DAY, t)}
        </g>),
        Interior::Sunny2074 => svgr!(<g>
            <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#sky-day)" />
            {scenery::skyline(43, r.x - 20.0, r.right() + 20.0, r.y + r.h * 0.62, 70.0, Era::Mended, "#8fa3a0", LAMP, 0.0, t)}
            {street::river(r.y + r.h * 0.62, r.bottom(), r.x, r.right(), &street::DAY, t)}
            <path d={format!("M{} {} l40 0 l-8 10 l-26 0 Z M{} {} v-34 l18 30 Z", n(r.x + 200.0), n(r.y + r.h * 0.8), n(r.x + 222.0), n(r.y + r.h * 0.8))} fill="#f4efe2" stroke={INK} stroke-width="0.7" />
        </g>),
    };
    let mut bars = String::new();
    for c in 1..4 {
        let x = r.x + r.w * c as f32 / 4.0;
        rect_to(&mut bars, x - 2.0, r.y, 4.0, r.h);
    }
    for rw in 1..4 {
        let y = r.y + r.h * rw as f32 / 4.0;
        rect_to(&mut bars, r.x, y - 2.0, r.w, 4.0);
    }
    let frost = if m == Interior::ColdNight {
        frost_panes(r, t)
    } else {
        Svgr::default()
    };
    let beam = if m == Interior::Daylight || m == Interior::Sunny2074 {
        // the sunbeam through the window and the dust turning in it
        let d = format!("M{} {} L{} {} L{} {} L{} {} Z", n(r.x), n(r.y), n(r.right()), n(r.y), n(r.right() + 340.0), n(WORKSHOP.bench.y), n(r.x + 260.0), n(WORKSHOP.bench.y));
        let mut motes = String::new();
        let mut rng = Rng::new(77);
        for _ in 0..40 {
            let u = rng.f();
            let v = rng.f();
            let x = lerp(r.x + 40.0, r.right() + 260.0, u) + (t * 0.3 + v * 10.0).sin() * 8.0;
            let y = lerp(r.y + 40.0, WORKSHOP.bench.y - 20.0, v) + ((t * 0.2 + u * 6.0).sin() * 10.0);
            circle_to_str(&mut motes, x, y, 1.2);
        }
        svgr!(<g>
            <path d={d} fill="#fff6d8" opacity="0.16" />
            <path d={motes} fill="#fffbe8" opacity="0.6" />
        </g>)
    } else {
        Svgr::default()
    };
    let plants = if m == Interior::Sunny2074 {
        svgr!(<g>
            {pot_plant(r.x + 40.0, r.bottom() + 2.0, light, t, 1)}
            {pot_plant(r.x + 110.0, r.bottom() + 2.0, light, t, 2)}
            {cat(r.right() - 120.0, r.bottom() + 2.0, light, t)}
        </g>)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <rect x={r.x - 22.0} y={r.y - 22.0} width={r.w + 44.0} height={r.h + 44.0} fill={light.paint("#3e2c1b")} />
        <defs><clipPath id="shop-window-view"><rect x={r.x} y={r.y} width={r.w} height={r.h} /></clipPath></defs>
        <g clip-path="url(#shop-window-view)">{view}</g>
        {frost}
        <path d={bars} fill={light.paint("#4a3423")} stroke={INK} stroke-width="0.4" />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="none" stroke={light.paint("#4a3423")} stroke-width="8" />
        <rect x={r.x - 4.0} y={r.y - 4.0} width={r.w + 8.0} height={r.h + 8.0} fill="none" stroke={INK} stroke-width="1.2" />
        <rect x={r.x - 30.0} y={r.bottom()} width={r.w + 60.0} height="14" fill={light.paint("#5a4128")} stroke={INK} stroke-width="1" />
        {beam}
        {plants}
    </g>)
}

fn circle_to_str(d: &mut String, x: f32, y: f32, r: f32) {
    let _ = write!(d, "M{} {}m-{r:.2} 0a{r:.2} {r:.2} 0 1 0 {:.2} 0a{r:.2} {r:.2} 0 1 0 -{:.2} 0", n(x), n(y), r * 2.0, r * 2.0);
}

/// Feathers of frost creeping in from the corners of every pane.
fn frost_panes(r: Rect, t: f32) -> Svgr<'static> {
    let grow = 0.75 + 0.25 * smooth((t * 0.05).fract());
    let mut d = String::new();
    let mut rng = Rng::new(808);
    for c in 0..4 {
        for rw in 0..4 {
            let x0 = r.x + r.w * c as f32 / 4.0;
            let y0 = r.y + r.h * rw as f32 / 4.0;
            let (pw, ph) = (r.w / 4.0, r.h / 4.0);
            for corner in 0..2 {
                let (cx, cy, dx, dy) = if corner == 0 { (x0 + 2.0, y0 + ph - 2.0, 1.0, -1.0) } else { (x0 + pw - 2.0, y0 + ph - 2.0, -1.0, -1.0) };
                for b in 0..4 {
                    let a = (20.0 + b as f32 * 18.0 + rng.f() * 8.0).to_radians();
                    let len = (10.0 + rng.f() * 22.0) * grow;
                    let ex = cx + dx * a.cos() * len;
                    let ey = cy + dy * a.sin() * len;
                    let _ = write!(d, "M{} {}L{} {}", n(cx), n(cy), n(ex), n(ey));
                    for k in 1..4 {
                        let u = k as f32 / 4.0;
                        let (px, py) = (cx + (ex - cx) * u, cy + (ey - cy) * u);
                        let _ = write!(d, "M{} {}l{} {}M{} {}l{} {}", n(px), n(py), n(dx * 4.0), n(dy * 1.0), n(px), n(py), n(dx * 1.0), n(dy * 4.0));
                    }
                }
            }
        }
    }
    svgr!(<g>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="#e8f3fb" opacity="0.18" />
        <path d={d} stroke="#f4fbff" stroke-width="1.1" opacity="0.75" fill="none" />
    </g>)
}

fn pot_plant(x: f32, y: f32, light: &Light, t: f32, seed: u64) -> Svgr<'static> {
    let mut leaves = String::new();
    let mut rng = Rng::new(seed);
    for i in 0..7 {
        let a = -150.0 + i as f32 * 20.0 + rng.f() * 10.0 + (t + i as f32).sin() * 2.0;
        let (s, c) = a.to_radians().sin_cos();
        let len = 18.0 + rng.f() * 12.0;
        let _ = write!(leaves, "M{} {} q{} {} {} {} q{} {} {} {} Z", n(x), n(y - 22.0), n(c * len * 0.5 - s * 5.0), n(s * len * 0.5 + c * 5.0), n(c * len), n(s * len), n(-c * len * 0.5 - s * 5.0), n(-s * len * 0.5 + c * 5.0), n(-c * len), n(-s * len));
    }
    svgr!(<g>
        <path d={leaves} fill={light.paint("#5f9a3e")} stroke={INK} stroke-width="0.6" />
        <path d={format!("M{} {} L{} {} L{} {} L{} {} Z", n(x - 13.0), n(y - 24.0), n(x + 13.0), n(y - 24.0), n(x + 10.0), n(y), n(x - 10.0), n(y))} fill={light.paint("#b5603c")} stroke={INK} stroke-width="0.8" />
    </g>)
}

/// A cat asleep on the sill, breathing.
fn cat(x: f32, y: f32, light: &Light, t: f32) -> Svgr<'static> {
    let b = 1.0 + 0.03 * (t * 1.4).sin();
    svgr!(<g transform={format!("translate({} {}) scale({} {})", n(x), n(y), 1.0, b)}>
        <path d="M-40 0 C-44 -14 -30 -28 -6 -28 C14 -28 30 -22 34 -10 L40 -14 L44 -4 C44 0 40 0 36 0 Z" fill={light.paint("#d9874a")} stroke={INK} stroke-width="0.9" />
        <path d="M30 -16 l4 -10 l4 8 M38 -14 l6 -8 l2 9" fill={light.paint("#d9874a")} stroke={INK} stroke-width="0.8" />
        <path d="M-30 -14 q10 -6 20 -2 M-18 -22 q10 -4 18 0 M-40 0 C-56 -2 -60 -12 -50 -14" fill="none" stroke={light.paint("#9a5a2a")} stroke-width="1.4" />
        <path d="M36 -8 q2 1 4 0" stroke={INK} stroke-width="0.8" fill="none" />
    </g>)
}

/// A framed periodic table pinned to the wall, its cells tinted by family.
fn periodic_chart(light: &Light) -> Svgr<'static> {
    let r = WORKSHOP.chalkboard;
    let cell = 10.0;
    let mut cells = [String::new(), String::new(), String::new(), String::new()];
    // rows and columns of the table's outline: (row, first col, last col)
    let rows = [(0, 0, 0), (0, 17, 17), (1, 0, 1), (1, 12, 17), (2, 0, 1), (2, 12, 17), (3, 0, 17), (4, 0, 17), (5, 0, 17), (6, 0, 17)];
    for (row, c0, c1) in rows {
        for col in c0..=c1 {
            let k = if col < 2 { 0 } else if col < 12 { 1 } else if col < 17 { 2 } else { 3 };
            rect_to(&mut cells[k], r.x + 8.0 + col as f32 * cell, r.y + 26.0 + row as f32 * cell, cell - 1.4, cell - 1.4);
        }
    }
    let tl = r.x + 8.0 + 13.0 * cell + 2.0;
    let ty = r.y + 26.0 + 5.0 * cell;
    svgr!(<g>
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={light.paint("#efe4c8")} stroke={light.paint("#4a3423")} stroke-width="6" />
        <text x={r.cx()} y={r.y + 18.0} text-anchor="middle" font-family={SERIF_SC} font-size="11" letter-spacing="1" fill={light.paint("#3a2a1c")}>"The Table of the Elements"</text>
        <path d={cells[0].clone()} fill={light.paint("#d8a06a")} />
        <path d={cells[1].clone()} fill={light.paint("#9fb7c9")} />
        <path d={cells[2].clone()} fill={light.paint("#b7c99a")} />
        <path d={cells[3].clone()} fill={light.paint("#c9a9c9")} />
        <rect x={tl - 2.0} y={ty - 1.0} width={cell + 1.0} height={cell + 1.0} fill="none" stroke={THALLIUM} stroke-width="1.6" />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#hatch-1)" opacity="0.12" />
        <circle cx={r.x + 6.0} cy={r.y + 6.0} r="2.5" fill={light.paint("#9c7a35")} />
        <circle cx={r.right() - 6.0} cy={r.y + 6.0} r="2.5" fill={light.paint("#9c7a35")} />
    </g>)
}

/// The apprentices' chalkboard of 2074: a heading, and room below it for names.
fn chalkboard(light: &Light) -> Svgr<'static> {
    let r = WORKSHOP.chalkboard;
    svgr!(<g>
        <rect x={r.x - 8.0} y={r.y - 8.0} width={r.w + 16.0} height={r.h + 16.0} fill={light.paint("#6b4a2e")} stroke={INK} stroke-width="1" />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill={light.paint("#2f3b33")} />
        <rect x={r.x} y={r.y} width={r.w} height={r.h} fill="url(#hatch-light)" opacity="0.08" />
        <text x={r.x + 12.0} y={r.y + 26.0} font-family={SCRIPT} font-size="20" fill="#eae6dc" opacity="0.9">"Choose your own name:"</text>
        <path d={format!("M{} {}h{}", n(r.x + 12.0), n(r.y + 32.0), n(r.w - 30.0))} stroke="#eae6dc" stroke-width="0.8" opacity="0.6" />
        <rect x={r.x + 10.0} y={r.bottom() + 6.0} width={r.w - 20.0} height="5" fill={light.paint("#6b4a2e")} />
        <rect x={r.x + 30.0} y={r.bottom() + 2.0} width="12" height="4" fill="#f4f0e6" />
    </g>)
}

/// A regulator clock on the wall at (x, y) (its dial's centre): the hands move and the
/// pendulum swings behind the glass.
fn wall_clock(x: f32, y: f32, light: &Light, t: f32) -> Svgr<'static> {
    let wood = light.paint("#5e3f24");
    let swing = 9.0 * (t * std::f32::consts::PI).sin();
    let minute = (t * 6.0) % 360.0;
    let hour = 300.0 + t * 0.5;
    let mut ticks = String::new();
    for i in 0..12 {
        let a = (i as f32 * 30.0).to_radians();
        let (s, c) = a.sin_cos();
        let _ = write!(ticks, "M{} {}L{} {}", n(x + s * 26.0), n(y - c * 26.0), n(x + s * 31.0), n(y - c * 31.0));
    }
    svgr!(<g>
        <path d={format!("M{} {} L{} {} L{} {} Z", n(x - 46.0), n(y - 44.0), n(x), n(y - 70.0), n(x + 46.0), n(y - 44.0))} fill={wood.clone()} stroke={INK} stroke-width="1" />
        <rect x={x - 44.0} y={y - 44.0} width="88" height="236" rx="4" fill={wood.clone()} stroke={INK} stroke-width="1.1" />
        <rect x={x - 44.0} y={y - 44.0} width="88" height="236" rx="4" fill="url(#hatch-1)" opacity="0.2" />
        <circle cx={x} cy={y} r="35" fill={light.paint("#efe6cf")} stroke={INK} stroke-width="1.4" />
        <path d={ticks} stroke={INK} stroke-width="1.3" />
        <path d={format!("M{} {} L{} {}", n(x), n(y), n(x + hour.to_radians().sin() * 17.0), n(y - hour.to_radians().cos() * 17.0))} stroke={INK} stroke-width="2.6" stroke-linecap="round" />
        <path d={format!("M{} {} L{} {}", n(x), n(y), n(x + minute.to_radians().sin() * 26.0), n(y - minute.to_radians().cos() * 26.0))} stroke={INK} stroke-width="1.6" stroke-linecap="round" />
        <circle cx={x} cy={y} r="2.5" fill={INK} />
        <rect x={x - 30.0} y={y + 48.0} width="60" height="132" fill="#120c07" stroke={INK} stroke-width="0.9" />
        <g transform={format!("rotate({:.2} {} {})", swing, n(x), n(y + 52.0))}>
            <path d={format!("M{} {} V{}", n(x), n(y + 52.0), n(y + 150.0))} stroke={light.bright("#c89a3c")} stroke-width="1.6" />
            <circle cx={x} cy={y + 156.0} r="10" fill={light.bright("#d6aa48")} stroke={INK} stroke-width="0.8" />
        </g>
        <rect x={x - 30.0} y={y + 48.0} width="60" height="132" fill="url(#st-sheen)" opacity="0.6" />
    </g>)
}

/// The shelves of jars, bottles, books and boxes on the right-hand wall.
fn shelves(m: Interior, light: &Light, t: f32) -> Svgr<'static> {
    let w = WORKSHOP;
    let (x0, x1) = w.shelf_x;
    let mut out = Vec::new();
    // the shelving's uprights and back
    out.push(svgr!(<g>
        <rect x={x0 - 14.0} y={w.shelves[0] - 116.0} width={x1 - x0 + 40.0} height={w.shelves[3] - w.shelves[0] + 126.0} fill={light.paint("#4c3522")} />
        <rect x={x0 - 14.0} y={w.shelves[0] - 116.0} width="14" height={w.shelves[3] - w.shelves[0] + 126.0} fill={light.paint("#6b4a2e")} stroke={INK} stroke-width="0.9" />
        <rect x={x0 - 14.0} y={w.shelves[0] - 128.0} width={x1 - x0 + 40.0} height="14" fill={light.paint("#6b4a2e")} stroke={INK} stroke-width="0.9" />
    </g>));
    let colors = ["#6fb5d6", "#b04a6a", "#e2b04a", "#7fb85a", "#9b6ad1", "#d9e6ee", "#c96a2e", "#3f8f8a", "#e8e0c0"];
    let mut rng = Rng::new(if m == Interior::Sunny2074 { 2074 } else { 1848 });
    for (i, shelf) in w.shelves.iter().enumerate() {
        let mut x = x0 + 6.0;
        while x < x1 - 20.0 {
            let kind = rng.f();
            if kind < 0.16 {
                // a run of books
                let count = 3 + (rng.next_u64() % 5) as usize;
                let mut spines = Vec::new();
                for _ in 0..count {
                    let bw = rng.range(9.0, 15.0);
                    let bh = rng.range(54.0, 84.0);
                    let c = rng.pick(&["#6a2a22", "#2f4a3a", "#3a3f5a", "#7a5a2a", "#4a2f4a"]);
                    spines.push(svgr!(<g>
                        <rect x={x} y={shelf - bh} width={bw} height={bh} fill={light.paint(c)} stroke={INK} stroke-width="0.7" />
                        <path d={format!("M{} {}h{} M{} {}h{}", n(x + 1.0), n(shelf - bh + 8.0), n(bw - 2.0), n(x + 1.0), n(shelf - 10.0), n(bw - 2.0))} stroke={light.bright("#c89a3c")} stroke-width="1" opacity="0.8" />
                    </g>));
                    x += bw + 0.5;
                }
                out.push(Svgr::from(spines));
                x += 6.0;
            } else if kind < 0.3 {
                // a round-bottomed flask on a ring
                let r = rng.range(14.0, 20.0);
                let c = light.bright(rng.pick(&colors));
                out.push(svgr!(<g>
                    <circle cx={x + r} cy={shelf - r - 4.0} r={r} fill="#dfe9ee" fill-opacity="0.25" stroke={INK} stroke-width="0.8" />
                    <path d={format!("M{} {} A{} {} 0 0 0 {} {} Z", n(x + 2.0), n(shelf - r - 2.0), n(r), n(r), n(x + 2.0 * r - 2.0), n(shelf - r - 2.0))} fill={c} opacity="0.8" />
                    <rect x={x + r - 4.0} y={shelf - 2.0 * r - 22.0} width="8" height="20" fill="#dfe9ee" fill-opacity="0.3" stroke={INK} stroke-width="0.7" />
                    <ellipse cx={x + r} cy={shelf - 3.0} rx={r * 0.7} ry="3" fill={light.paint("#3a3530")} />
                    <path d={format!("M{} {} q4 -6 10 -6", n(x + r * 0.5), n(shelf - r - 8.0))} stroke="#ffffff" stroke-width="1.4" opacity="0.5" fill="none" />
                </g>));
                x += 2.0 * r + rng.range(8.0, 14.0);
            } else {
                // an apothecary jar with a label and a stopper
                let jw = rng.range(22.0, 36.0);
                let jh = rng.range(40.0, 74.0);
                let level = rng.range(0.3, 0.85);
                let c = light.bright(rng.pick(&colors));
                let powder = rng.f() < 0.5;
                let label_c = light.paint("#ece2c8");
                let mut lab = String::new();
                let _ = write!(lab, "M{} {}h{}M{} {}h{}", n(x + 6.0), n(shelf - jh * 0.5), n(jw - 12.0), n(x + 8.0), n(shelf - jh * 0.5 + 5.0), n(jw - 16.0));
                out.push(svgr!(<g>
                    <rect x={x} y={shelf - jh} width={jw} height={jh} rx="5" fill="#dfe9ee" fill-opacity="0.22" stroke={INK} stroke-width="0.8" />
                    <rect x={x + 2.0} y={shelf - jh * level} width={jw - 4.0} height={jh * level - 2.0} rx="4" fill={c} opacity={if powder { 0.95 } else { 0.7 }} />
                    <rect x={x + 3.0} y={shelf - jh * 0.62} width={jw - 6.0} height="16" fill={label_c} stroke={INK} stroke-width="0.5" />
                    <path d={lab} stroke={light.paint("#4b3c2c")} stroke-width="0.9" />
                    <path d={format!("M{} {} q{} -12 {} 0 Z", n(x + 3.0), n(shelf - jh), n(jw * 0.5 - 3.0), n(jw - 6.0))} fill="#dfe9ee" fill-opacity="0.35" stroke={INK} stroke-width="0.7" />
                    <circle cx={x + jw * 0.5} cy={shelf - jh - 9.0} r="3.4" fill="#dfe9ee" fill-opacity="0.5" stroke={INK} stroke-width="0.6" />
                    <path d={format!("M{} {}v{}", n(x + jw * 0.22), n(shelf - jh + 6.0), n(jh - 12.0))} stroke="#ffffff" stroke-width="1.6" opacity="0.45" />
                </g>));
                x += jw + rng.range(5.0, 12.0);
            }
        }
        out.push(svgr!(<g>
            <rect x={x0 - 4.0} y={*shelf} width={x1 - x0 + 24.0} height="9" fill={light.paint("#7a5636")} stroke={INK} stroke-width="0.9" />
            <rect x={x0 - 4.0} y={shelf + 9.0} width={x1 - x0 + 24.0} height="5" fill="#000000" opacity="0.3" />
        </g>));
        let _ = i;
    }
    // a stuffed owl keeps watch on the top shelf
    let (ox, oy) = (x1 - 40.0, w.shelves[0]);
    let blink = if (t % 5.0) < 0.12 { 0.1 } else { 1.0 };
    out.push(svgr!(<g transform={format!("translate({} {})", n(ox), n(oy))}>
        <path d="M-14 0 C-18 -20 -14 -42 0 -46 C14 -42 18 -20 14 0 Z" fill={light.paint("#8a6a45")} stroke={INK} stroke-width="0.9" />
        <path d="M-10 -38 l-4 -10 l8 6 M10 -38 l4 -10 l-8 6" fill={light.paint("#8a6a45")} stroke={INK} stroke-width="0.7" />
        <circle cx="-6" cy="-32" r="4.6" fill="#f2d27a" stroke={INK} stroke-width="0.6" />
        <circle cx="6" cy="-32" r="4.6" fill="#f2d27a" stroke={INK} stroke-width="0.6" />
        <ellipse cx="-6" cy="-32" rx="1.8" ry={1.8 * blink} fill={INK} />
        <ellipse cx="6" cy="-32" rx="1.8" ry={1.8 * blink} fill={INK} />
        <path d="M-2 -28 l2 4 l2 -4 Z" fill="#c9a23a" />
        <path d="M-10 -16 q10 6 20 0 M-9 -8 q9 5 18 0" fill="none" stroke={light.paint("#5a4128")} stroke-width="0.8" />
    </g>));
    Svgr::from(out)
}

/// The iron stove in the corner, its fire glowing through the grate, a kettle on top and its
/// pipe climbing to the ceiling.
fn stove(m: Interior, light: &Light, t: f32) -> Svgr<'static> {
    let r = WORKSHOP.stove;
    let iron = light.paint("#2a2726");
    let fire = match m {
        Interior::Lamplight | Interior::ColdNight => 1.0,
        Interior::Daylight => 0.5,
        Interior::Sunny2074 => 0.0,
    };
    let fl = 0.8 + 0.2 * noise(t * 5.0, 13);
    let steam = if fire > 0.0 {
        scenery::smoke(r.cx() + 34.0, r.y - 56.0, t, 5, 0.25, "#e9e2d2", 0.25)
    } else {
        Svgr::default()
    };
    svgr!(<g>
        <rect x={r.cx() - 9.0} y="40" width="18" height={r.y - 40.0} fill={iron.clone()} stroke={INK} stroke-width="0.9" />
        <rect x={r.cx() - 9.0} y="40" width="18" height={r.y - 40.0} fill="url(#st-pole)" />
        <path d={format!("M{} {} C{} {} {} {} {} {} L{} {} C{} {} {} {} {} {} Z", n(r.x + 20.0), n(r.y), n(r.x - 4.0), n(r.y + 60.0), n(r.x - 4.0), n(r.y + 150.0), n(r.x + 18.0), n(r.bottom() - 30.0), n(r.right() - 18.0), n(r.bottom() - 30.0), n(r.right() + 4.0), n(r.y + 150.0), n(r.right() + 4.0), n(r.y + 60.0), n(r.right() - 20.0), n(r.y))} fill={iron.clone()} stroke={INK} stroke-width="1.1" />
        <rect x={r.x + 30.0} y={r.y + 86.0} width={r.w - 60.0} height="56" rx="6" fill="#160c06" stroke={INK} stroke-width="0.9" />
        <rect x={r.x + 30.0} y={r.y + 86.0} width={r.w - 60.0} height="56" rx="6" fill="url(#st-warm)" opacity={0.9 * fire * fl} />
        <path d={format!("M{} {}v{}M{} {}v{}M{} {}v{}M{} {}v{}", n(r.x + 44.0), n(r.y + 86.0), n(56.0), n(r.x + 62.0), n(r.y + 86.0), n(56.0), n(r.x + 80.0), n(r.y + 86.0), n(56.0), n(r.x + 98.0), n(r.y + 86.0), n(56.0))} stroke={iron.clone()} stroke-width="3" />
        <circle cx={r.cx()} cy={r.y + 114.0} r="90" fill="url(#glow-lamp)" opacity={0.5 * fire * fl} />
        <path d={format!("M{} {} h{} l-6 -12 h{} Z", n(r.x + 12.0), n(r.y), n(r.w - 24.0), n(-(r.w - 36.0)))} fill={iron.clone()} stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {} q0 -26 24 -26 q24 0 24 26 Z M{} {} l20 -8", n(r.cx() + 10.0), n(r.y - 12.0), n(r.cx() + 58.0), n(r.y - 26.0))} fill={light.paint("#4a4440")} stroke={INK} stroke-width="0.9" />
        {steam}
        <rect x={r.x + 6.0} y={r.bottom() - 30.0} width="16" height="30" fill={iron.clone()} />
        <rect x={r.right() - 22.0} y={r.bottom() - 30.0} width="16" height="30" fill={iron.clone()} />
        <path d={format!("M{} {} l40 0 l-6 34 l-28 0 Z", n(r.right() + 16.0), n(r.bottom() - 34.0))} fill={light.paint("#3a3633")} stroke={INK} stroke-width="0.9" />
        <path d={format!("M{} {} q10 -10 22 -2 q6 -8 14 0", n(r.right() + 18.0), n(r.bottom() - 34.0))} fill={light.paint("#1c1a18")} stroke={INK} stroke-width="0.6" />
    </g>)
}

/// The long bench and everything on it: crucibles, the lamp, the balance, the Ledger, the
/// burner and its flask, the microscope, the diffractometer, a mortar; drawers and legs.
pub fn interior_front(m: Interior, t: f32) -> Svgr<'static> {
    let light = interior_light_of(m);
    let w = WORKSHOP;
    let b = w.bench;
    let wood = light.paint("#7a5636");
    let mut grain = String::new();
    let mut rng = Rng::new(17);
    for i in 0..10 {
        let y = b.y + 8.0 + i as f32 * 1.6;
        let _ = write!(grain, "M{} {} Q{} {} {} {}", n(b.x + rng.f() * 200.0), n(y), n(b.cx()), n(y + rng.range(-1.0, 1.0)), n(b.right() - rng.f() * 200.0), n(y));
    }
    let mut front = String::new();
    let mut knobs = String::new();
    let mut x = b.x + 30.0;
    while x < b.right() - 160.0 {
        rect_to(&mut front, x, b.y + 30.0, 140.0, 56.0);
        circle_to_str(&mut knobs, x + 70.0, b.y + 58.0, 4.0);
        x += 170.0;
    }
    let lamp = match m {
        Interior::Lamplight => oil_lamp(w.lamp.0, b.y, &light, t, 1.0),
        Interior::ColdNight => cold_lamp(w.lamp.0, b.y, &light, t),
        _ => oil_lamp(w.lamp.0, b.y, &light, t, 0.0),
    };
    let burner_on = m != Interior::Sunny2074;
    svgr!(<g>
        {street::defs()}
        <rect x={b.x - 10.0} y={b.y + 18.0} width={b.w + 20.0} height={w.floor - b.y - 18.0} fill="#000000" opacity="0.25" />
        <rect x={b.x} y={b.y + 18.0} width={b.w} height={b.h - 18.0} fill={light.paint("#5e4128")} stroke={INK} stroke-width="1.1" />
        <path d={front} fill={light.paint("#6b4a2e")} stroke={INK} stroke-width="0.9" />
        <path d={knobs} fill={light.bright("#c89a3c")} stroke={INK} stroke-width="0.6" />
        <rect x={b.x + 6.0} y={b.y + 100.0} width="24" height={b.h - 100.0} fill={light.paint("#4e3520")} stroke={INK} stroke-width="0.9" />
        <rect x={b.right() - 30.0} y={b.y + 100.0} width="24" height={b.h - 100.0} fill={light.paint("#4e3520")} stroke={INK} stroke-width="0.9" />
        <rect x={b.x + 40.0} y={b.y + 100.0} width={b.w - 80.0} height={b.h - 100.0} fill="#0b0705" opacity="0.55" />
        <rect x={b.x - 14.0} y={b.y} width={b.w + 28.0} height="20" fill={wood.clone()} stroke={INK} stroke-width="1.1" />
        <path d={grain} stroke={light.paint("#4e3520")} stroke-width="0.6" opacity="0.7" fill="none" />
        <path d={format!("M{} {}h{}", n(b.x - 12.0), n(b.y + 1.5), n(b.w + 24.0))} stroke="#fff2d2" stroke-width="1.2" opacity={0.15 + 0.2 * light.day} />
        <ellipse cx={b.x + 520.0} cy={b.y + 12.0} rx="26" ry="5" fill="#1a120a" opacity="0.35" />
        {crucibles(b.x + 60.0, b.y, &light)}
        {lamp}
        {balance(w.balance.0, b.y, &light, t)}
        {ledger(w.ledger.0, b.y, &light, m)}
        {burner(w.burner.0, b.y, &light, t, burner_on)}
        {microscope(w.microscope.0, b.y, &light)}
        {diffractometer(1300.0, b.y, &light, t)}
        {mortar(1420.0, b.y, &light)}
        {stool(w.stool.0, w.floor, &light)}
    </g>)
}

/// The light over everything: the lamp's warm pool and the dark of the corners at night, the
/// cold electric glare of the weighing night, a soft daylight.
pub fn interior_light(m: Interior, t: f32) -> Svgr<'static> {
    let w = WORKSHOP;
    match m {
        Interior::Lamplight => {
            let fl = 0.92 + 0.08 * noise(t * 5.0, 21);
            svgr!(<g>
                <circle cx={w.lamp.0} cy={w.lamp.1} r={520.0 * fl} fill="url(#glow-lamp)" opacity="0.45" />
                <rect x="-20" y="-20" width="1660" height="840" fill="url(#plate-vignette)" opacity="1.0" />
                <rect x="-20" y="-20" width="1660" height="840" fill="#120a04" opacity="0.18" />
            </g>)
        }
        Interior::ColdNight => svgr!(<g>
            <circle cx={w.lamp.0 + 30.0} cy={w.lamp.1 + 40.0} r="560" fill="url(#glow-blue)" opacity="0.4" />
            <rect x="-20" y="-20" width="1660" height="840" fill="#0a1220" opacity="0.22" />
            <rect x="-20" y="-20" width="1660" height="840" fill="url(#plate-vignette)" opacity="1.0" />
        </g>),
        Interior::Daylight => svgr!(<g>
            <rect x="-20" y="-20" width="1660" height="840" fill="#fff4dc" opacity="0.05" />
        </g>),
        Interior::Sunny2074 => svgr!(<g>
            <rect x="-20" y="-20" width="1660" height="840" fill="#fff8e6" opacity="0.06" />
        </g>),
    }
}

/// The whole workshop with nobody in it: back, front and light.
pub fn interior(m: Interior, t: f32) -> Svgr<'static> {
    svgr!(<g>
        {interior_back(m, t)}
        {interior_front(m, t)}
        {interior_light(m, t)}
    </g>)
}

fn oil_lamp(x: f32, top: f32, light: &Light, t: f32, lit: f32) -> Svgr<'static> {
    let fl = 0.9 + 0.1 * noise(t * 7.0, 31);
    let glass = if lit > 0.0 { "#ffe9b0" } else { "#dfe9ee" };
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <circle cx="0" cy="-70" r={110.0 * fl} fill="url(#glow-lamp)" opacity={0.8 * lit} />
        <path d="M-22 0 L22 0 L16 -10 L-16 -10 Z" fill={light.bright("#b88a32")} stroke={INK} stroke-width="0.9" />
        <path d="M-4 -10 L-6 -24 L6 -24 L4 -10 Z" fill={light.bright("#b88a32")} stroke={INK} stroke-width="0.8" />
        <ellipse cx="0" cy="-36" rx="20" ry="13" fill={light.bright("#a2452f")} stroke={INK} stroke-width="0.9" />
        <path d="M-12 -46 L12 -46 L9 -52 L-9 -52 Z" fill={light.bright("#b88a32")} stroke={INK} stroke-width="0.8" />
        <path d="M-8 -52 C-14 -62 -12 -76 -6 -84 L-5 -104 L5 -104 L6 -84 C12 -76 14 -62 8 -52 Z" fill={glass} fill-opacity={0.35 + 0.4 * lit} stroke={INK} stroke-width="0.8" />
        <path d="M0 -56 q5 -8 0 -18 q-5 10 0 18 Z" fill="#fff6c8" opacity={lit * fl} />
        <path d="M-4 -80 v-16" stroke="#ffffff" stroke-width="1.4" opacity="0.5" />
    </g>)
}

fn cold_lamp(x: f32, top: f32, light: &Light, t: f32) -> Svgr<'static> {
    let fl = 0.97 + 0.03 * noise(t * 11.0, 32);
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <circle cx="34" cy="-74" r={150.0 * fl} fill="url(#glow-blue)" opacity="0.7" />
        <ellipse cx="0" cy="-3" rx="24" ry="5" fill={light.paint("#2b2d30")} stroke={INK} stroke-width="0.9" />
        <path d="M0 -6 L-14 -70 L30 -96" fill="none" stroke={light.paint("#3a3d42")} stroke-width="5" stroke-linejoin="round" />
        <circle cx="-14" cy="-70" r="4" fill={light.paint("#2b2d30")} />
        <path d="M18 -110 L52 -88 L42 -72 L10 -92 Z" fill={light.paint("#3a3d42")} stroke={INK} stroke-width="0.9" />
        <path d="M42 -72 L10 -92" stroke="#f2fbff" stroke-width="3" opacity={0.9 * fl} />
    </g>)
}

fn crucibles(x: f32, top: f32, light: &Light) -> Svgr<'static> {
    let clay = light.paint("#d8cbb0");
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <path d="M0 0 L4 -26 L30 -26 L34 0 Z" fill={clay.clone()} stroke={INK} stroke-width="0.9" />
        <ellipse cx="17" cy="-26" rx="13" ry="3" fill={light.paint("#5a4636")} stroke={INK} stroke-width="0.6" />
        <path d="M44 0 L47 -18 L65 -18 L68 0 Z" fill={clay.clone()} stroke={INK} stroke-width="0.9" />
        <ellipse cx="56" cy="-18" rx="9" ry="2.2" fill={light.paint("#2f6a8a")} stroke={INK} stroke-width="0.5" />
        <path d="M76 0 L120 -30 M80 0 L124 -28" stroke={light.paint("#3a3a3a")} stroke-width="2.4" stroke-linecap="round" />
        <path d="M140 0 L136 -40 L170 -40 L166 0 Z" fill={light.paint("#9fb2bd")} fill-opacity="0.5" stroke={INK} stroke-width="0.8" />
        <rect x="138" y="-16" width="26" height="14" fill={light.bright("#7fb85a")} opacity="0.6" />
    </g>)
}

fn balance(x: f32, top: f32, light: &Light, t: f32) -> Svgr<'static> {
    let brass = light.bright("#c89a3c");
    let tilt = 2.5 * (t * 0.6).sin() * (0.5 + 0.5 * (t * 0.17).sin());
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <rect x="-60" y="-12" width="120" height="12" rx="2" fill={light.paint("#3e2c1b")} stroke={INK} stroke-width="0.9" />
        <path d="M-6 -12 L-4 -150 L4 -150 L6 -12 Z" fill={brass.clone()} stroke={INK} stroke-width="0.9" />
        <path d="M-3 -146 v130" stroke="#fff3c2" stroke-width="1" opacity="0.5" />
        <g transform={format!("rotate({:.2} 0 -150)", tilt)}>
            <path d="M-92 -150 H92" stroke={brass.clone()} stroke-width="4" stroke-linecap="round" />
            <path d="M0 -150 L-6 -166 L6 -166 Z" fill={brass.clone()} stroke={INK} stroke-width="0.7" />
            <g transform={format!("rotate({:.2} -88 -150)", -tilt)}>
                <path d="M-88 -150 L-112 -84 M-88 -150 L-64 -84" stroke={INK} stroke-width="0.9" />
                <path d="M-118 -84 Q-88 -66 -58 -84 Z" fill={brass.clone()} stroke={INK} stroke-width="0.9" />
            </g>
            <g transform={format!("rotate({:.2} 88 -150)", -tilt)}>
                <path d="M88 -150 L64 -84 M88 -150 L112 -84" stroke={INK} stroke-width="0.9" />
                <path d="M58 -84 Q88 -66 118 -84 Z" fill={brass.clone()} stroke={INK} stroke-width="0.9" />
                <rect x="80" y="-96" width="16" height="12" fill={light.bright("#9fb7c9")} stroke={INK} stroke-width="0.6" />
            </g>
        </g>
        <circle cx="0" cy="-150" r="4.5" fill={brass} stroke={INK} stroke-width="0.8" />
    </g>)
}

fn ledger(x: f32, top: f32, light: &Light, m: Interior) -> Svgr<'static> {
    let page = light.paint("#efe3c8");
    let mut lines = String::new();
    for i in 0..9 {
        let y = -24.0 + i as f32 * 2.2;
        let _ = write!(lines, "M{} {}h{}M{} {}h{}", n(-86.0), n(y), n(70.0 - (i % 3) as f32 * 8.0), n(10.0), n(y), n(72.0 - (i % 4) as f32 * 6.0));
    }
    let volumes = if m == Interior::Sunny2074 { 6 } else { 3 };
    let mut stack = Vec::new();
    for i in 0..volumes {
        let c = ["#6a2a22", "#2f4a3a", "#3a3f5a", "#7a5a2a", "#4a2f4a", "#5a3a22"][i % 6];
        stack.push(svgr!(<rect x="112" y={-14.0 - i as f32 * 14.0} width="74" height="13" rx="1.5" fill={light.paint(c)} stroke={INK} stroke-width="0.8" />));
    }
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <path d="M-100 0 L-96 -34 Q-48 -40 0 -32 Q48 -40 96 -34 L100 0 Z" fill={light.paint("#6a2a22")} stroke={INK} stroke-width="1" />
        <path d="M-94 -6 L-90 -36 Q-46 -42 0 -34 L0 -4 Q-46 -12 -94 -6 Z" fill={page.clone()} stroke={INK} stroke-width="0.8" />
        <path d="M94 -6 L90 -36 Q46 -42 0 -34 L0 -4 Q46 -12 94 -6 Z" fill={page} stroke={INK} stroke-width="0.8" />
        <path d={lines} stroke={light.paint("#3d4a5e")} stroke-width="0.8" opacity="0.75" />
        <path d="M0 -34 V-4" stroke={INK} stroke-width="0.9" />
        <path d="M28 -14 l14 -3" stroke={RED_INK} stroke-width="1.4" opacity="0.8" />
        {Svgr::from(stack)}
    </g>)
}

fn burner(x: f32, top: f32, light: &Light, t: f32, on: bool) -> Svgr<'static> {
    let fl = 0.9 + 0.1 * noise(t * 9.0, 41);
    let flame = if on {
        svgr!(<g>
            <path d={format!("M-6 -60 C-8 -72 -2 -84 0 -{} C2 -84 8 -72 6 -60 Z", n(88.0 + 4.0 * fl))} fill="#6aa8ff" opacity="0.75" />
            <path d="M-3 -60 C-4 -68 -1 -74 0 -78 C1 -74 4 -68 3 -60 Z" fill="#dff0ff" opacity="0.9" />
            <circle cx="0" cy="-74" r="40" fill="url(#glow-blue)" opacity={0.4 * fl} />
        </g>)
    } else {
        Svgr::default()
    };
    let steel = light.paint("#5a5f66");
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <ellipse cx="0" cy="-3" rx="20" ry="5" fill={steel.clone()} stroke={INK} stroke-width="0.9" />
        <rect x="-5" y="-60" width="10" height="56" fill={steel.clone()} stroke={INK} stroke-width="0.8" />
        <rect x="-7" y="-28" width="14" height="6" fill={light.paint("#3a3d42")} />
        <path d="M-20 -3 Q-60 4 -90 0" stroke={light.paint("#a84a2a")} stroke-width="4" fill="none" />
        {flame}
        <path d="M40 0 V-200 M40 -120 H-30" stroke={light.paint("#3a3d42")} stroke-width="4" />
        <ellipse cx="40" cy="-2" rx="24" ry="5" fill={light.paint("#2b2d30")} stroke={INK} stroke-width="0.8" />
        <circle cx="0" cy="-138" r="24" fill="#dfe9ee" fill-opacity="0.3" stroke={INK} stroke-width="0.9" />
        <path d="M-21 -128 A24 24 0 0 0 21 -128 Z" fill={light.bright("#9b6ad1")} opacity="0.7" />
        <rect x="-5" y="-190" width="10" height="30" fill="#dfe9ee" fill-opacity="0.35" stroke={INK} stroke-width="0.8" />
        <path d="M-30 -120 h14 M-14 -124 v8" stroke={light.paint("#3a3d42")} stroke-width="3" />
    </g>)
}

fn microscope(x: f32, top: f32, light: &Light) -> Svgr<'static> {
    let brass = light.bright("#b88a32");
    let black = light.paint("#24221f");
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <path d="M-26 0 L26 0 L20 -10 L-20 -10 Z" fill={black.clone()} stroke={INK} stroke-width="0.9" />
        <path d="M6 -10 C20 -30 22 -60 8 -80" fill="none" stroke={black.clone()} stroke-width="9" stroke-linecap="round" />
        <rect x="-22" y="-44" width="34" height="6" fill={black.clone()} stroke={INK} stroke-width="0.7" />
        <g transform="rotate(-18 0 -80)">
            <rect x="-6" y="-96" width="12" height="60" rx="2" fill={brass.clone()} stroke={INK} stroke-width="0.9" />
            <rect x="-4" y="-112" width="8" height="18" fill={black.clone()} stroke={INK} stroke-width="0.7" />
            <rect x="-4" y="-38" width="8" height="10" fill={black} stroke={INK} stroke-width="0.7" />
        </g>
        <circle cx="16" cy="-64" r="5" fill={brass} stroke={INK} stroke-width="0.7" />
    </g>)
}

/// A small X-ray diffractometer: a lead-lined housing, the tube, and a circular goniometer
/// whose arm creeps round as it scans.
fn diffractometer(x: f32, top: f32, light: &Light, t: f32) -> Svgr<'static> {
    let steel = light.paint("#7d858d");
    let arm = -60.0 + 40.0 * (t * 0.15).sin();
    let lamp_on = (t * 2.0).sin() > 0.0;
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <rect x="-70" y="-110" width="140" height="110" rx="6" fill={steel.clone()} stroke={INK} stroke-width="1" />
        <rect x="-70" y="-110" width="140" height="110" rx="6" fill="url(#hatch-1)" opacity="0.18" />
        <circle cx="0" cy="-60" r="38" fill={light.paint("#e9e4d6")} stroke={INK} stroke-width="1.1" />
        <circle cx="0" cy="-60" r="30" fill="none" stroke={INK} stroke-width="0.5" stroke-dasharray="2 3" />
        <path d={format!("M0 -60 L{} {}", n(arm.to_radians().cos() * 34.0), n(-60.0 + arm.to_radians().sin() * 34.0))} stroke={RED_INK} stroke-width="2.2" stroke-linecap="round" />
        <circle cx="0" cy="-60" r="5" fill={light.paint("#3a3d42")} />
        <rect x="-62" y="-104" width="34" height="14" fill={light.paint("#2b2d30")} />
        <circle cx="54" cy="-96" r="5" fill={if lamp_on { "#ffcc4a" } else { "#5a4a2a" }} stroke={INK} stroke-width="0.7" />
        <text x="-62" y="-12" font-family={MONO} font-size="9" fill={light.paint("#2b2d30")}>"XRD · Cu Ka"</text>
        <path d="M-70 -24 h140" stroke={INK} stroke-width="0.6" opacity="0.5" />
    </g>)
}

fn mortar(x: f32, top: f32, light: &Light) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({} {})", n(x), n(top))}>
        <path d="M-22 -24 Q-22 0 0 0 Q22 0 22 -24 Z" fill={light.paint("#d9d2c2")} stroke={INK} stroke-width="0.9" />
        <ellipse cx="0" cy="-24" rx="22" ry="5" fill={light.paint("#b9b0a0")} stroke={INK} stroke-width="0.8" />
        <path d="M2 -26 L22 -58" stroke={light.paint("#d9d2c2")} stroke-width="7" stroke-linecap="round" />
        <path d="M2 -26 L22 -58" stroke={INK} stroke-width="0.6" fill="none" />
    </g>)
}

fn stool(x: f32, floor: f32, light: &Light) -> Svgr<'static> {
    let wood = light.paint("#6b4a2e");
    let seat = WORKSHOP.stool.1;
    svgr!(<g>
        <path d={format!("M{} {} L{} {} M{} {} L{} {} M{} {} L{} {}", n(x - 26.0), n(floor), n(x - 18.0), n(seat + 8.0), n(x + 26.0), n(floor), n(x + 18.0), n(seat + 8.0), n(x - 22.0), n(floor - 60.0), n(x + 22.0), n(floor - 60.0))} stroke={wood.clone()} stroke-width="6" stroke-linecap="round" />
        <rect x={x - 30.0} y={seat} width="60" height="10" rx="4" fill={wood} stroke={INK} stroke-width="0.9" />
    </g>)
}

/// Each variant of the shop, for review: the five street moments and four workshop moments
/// as a contact sheet on one plate.
pub fn gallery(t: f32) -> Svgr<'static> {
    let ex = [Exterior::Evening2042, Exterior::Glister2048, Exterior::Night2048, Exterior::Winter2048, Exterior::Sunny2074];
    let ins = [Interior::Lamplight, Interior::ColdNight, Interior::Daylight, Interior::Sunny2074];
    let mut cells = Vec::new();
    let (cw, ch) = (1620.0 / 3.0, 792.0 / 3.0);
    for (i, m) in ex.iter().enumerate() {
        let (cx, cy) = ((i % 3) as f32 * cw, (i / 3) as f32 * ch);
        cells.push(svgr!(<g transform={format!("translate({} {}) scale({})", n(cx), n(cy), 1.0 / 3.0)}>
            <svg x="0" y="0" width="1620" height="792" viewBox="0 0 1620 792">
                {exterior(*m, t)}
                {exterior_front(*m, t)}
            </svg>
        </g>));
    }
    for (j, m) in ins.iter().enumerate() {
        let i = j + 5;
        let (cx, cy) = ((i % 3) as f32 * cw, (i / 3) as f32 * ch);
        cells.push(svgr!(<g transform={format!("translate({} {}) scale({})", n(cx), n(cy), 1.0 / 3.0)}>
            <svg x="0" y="0" width="1620" height="792" viewBox="0 0 1620 792">
                {interior(*m, t)}
            </svg>
        </g>));
    }
    svgr!(<g>
        <rect x="0" y="0" width="1620" height="792" fill="#1a1410" />
        {Svgr::from(cells)}
    </g>)
}
