//! Cut-paper silhouettes in the Victorian manner. Every figure stands with its feet on
//! (0, 0), faces right and is about its real height in plate pixels at scale 1.
#![allow(dead_code)]

use crate::style::*;
use fframes::{Svgr, svgr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Tally as a child, cap and outgrown coat.
    Boy,
    /// Selenium as a child, in a shawl.
    Girl,
    /// Mr. Thrum: stooped, spectacled, long coat.
    OldMan,
    /// Mr. Glister: top hat, frock coat, cane.
    Gent,
    /// Tally at seventeen.
    Youth,
    /// Tally grown, in a long coat.
    Man,
    /// Selenium grown, with a rolled plan.
    Woman,
    /// A plain man in a bowler.
    Bowler,
    /// A woman in a bonnet.
    Bonnet,
}

#[derive(Debug, Clone)]
pub struct Figure {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    /// Faces left when true.
    pub flip: bool,
    pub fill: String,
    /// Seconds, drives breathing and small sway.
    pub t: f32,
    /// Walk cycle phase in radians, `None` when standing.
    pub walk: Option<f32>,
    /// 0 arm down, 1 arm raised high.
    pub arm: f32,
    pub seed: u32,
}

impl Figure {
    pub fn new(kind: Kind, x: f32, y: f32, scale: f32) -> Self {
        Self {
            kind,
            x,
            y,
            scale,
            flip: false,
            fill: INK.to_owned(),
            t: 0.0,
            walk: None,
            arm: 0.0,
            seed: 1,
        }
    }

    pub fn flip(mut self, flip: bool) -> Self {
        self.flip = flip;
        self
    }

    pub fn fill(mut self, fill: &str) -> Self {
        self.fill = fill.to_owned();
        self
    }

    pub fn time(mut self, t: f32) -> Self {
        self.t = t;
        self
    }

    pub fn walk(mut self, phase: f32) -> Self {
        self.walk = Some(phase);
        self
    }

    pub fn arm(mut self, arm: f32) -> Self {
        self.arm = arm;
        self
    }

    pub fn seed(mut self, seed: u32) -> Self {
        self.seed = seed;
        self
    }

    pub fn draw(&self) -> Svgr<'static> {
        let breath = 1.0 + 0.007 * (self.t * 1.6 + self.seed as f32).sin();
        let sway = noise(self.t * 0.35, self.seed) * 1.2;
        let bob = self.walk.map_or(0.0, |p| -(p.sin().abs()) * 1.6);
        let sx = if self.flip { -self.scale } else { self.scale };
        let transform = format!(
            "translate({} {}) scale({} {}) rotate({})",
            n(self.x),
            n(self.y + bob * self.scale),
            sx,
            self.scale * breath,
            n(sway * 0.4)
        );
        let fill = self.fill.clone();
        let body = match self.kind {
            Kind::Boy => boy(self),
            Kind::Girl => girl(self),
            Kind::OldMan => old_man(self),
            Kind::Gent => gent(self),
            Kind::Youth => youth(self),
            Kind::Man => man(self),
            Kind::Woman => woman(self),
            Kind::Bowler => bowler(self),
            Kind::Bonnet => bonnet(self),
        };
        svgr!(<g transform={transform} fill={fill}>{body}</g>)
    }
}

/// Two legs from the hips at `hip` (y), feet `gap` apart, swinging with the walk phase.
fn legs(f: &Figure, hip: f32, width: f32, gap: f32, shoe: f32) -> Svgr<'static> {
    let swing = f.walk.map_or(0.0, |p| p.sin() * 16.0);
    let leg = |x: f32, angle: f32| -> Svgr<'static> {
        let d = poly(&[
            (x - width / 2.0, hip),
            (x + width / 2.0, hip),
            (x + width / 2.0 + 0.4, -1.5),
            (x - width / 2.0 + 0.2, -1.5),
        ]);
        svgr!(<g transform={format!("rotate({} {} {})", n(angle), n(x), n(hip))}>
            <path d={d} />
            <ellipse cx={x + shoe * 0.35} cy="-1.6" rx={shoe} ry={shoe * 0.42} />
        </g>)
    };
    svgr!(<g>{leg(-gap / 2.0, -swing)}{leg(gap / 2.0, swing)}</g>)
}

fn boy(f: &Figure) -> Svgr<'static> {
    let scarf = (f.t * 3.1).sin() * 2.0;
    let arm_angle = -f.arm * 150.0;
    svgr!(<g>
        {legs(f, -23.0, 4.6, 7.0, 4.6)}
        <path d={blob(&[(3.0, -56.0), (9.0, -52.5), (11.5, -42.0), (12.5, -31.0), (11.0, -21.0), (1.0, -19.0), (-10.0, -20.5), (-11.5, -33.0), (-9.5, -48.0), (-3.5, -56.0)])} />
        <g transform={format!("rotate({} 6 -51)", n(arm_angle))}>
            <path d={blob(&[(5.0, -52.0), (10.0, -47.0), (11.5, -36.0), (10.5, -29.0), (7.0, -30.0), (6.0, -41.0)])} />
            <circle cx="9.5" cy="-28.5" r="2.6" />
        </g>
        <rect x="-1.5" y="-58" width="5" height="5" />
        <circle cx="1.5" cy="-63" r="7.5" />
        <path d="M-7 -64 C-7.5 -72 6 -75.5 9.5 -67.5 L16 -65.5 C12.5 -63.5 6 -64 -7 -63 Z" />
        <path d={format!("M-2 -56 C-6 -55 -9 {} -14 {} L-13 {} C-9 {} -6 -53 -2 -53 Z", n(-53.0 + scarf), n(-50.0 + scarf * 1.5), n(-47.5 + scarf * 1.5), n(-51.0 + scarf))} />
    </g>)
}

fn girl(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 140.0;
    svgr!(<g>
        <ellipse cx="3.5" cy="-1.6" rx="4" ry="1.8" />
        <ellipse cx="-4" cy="-1.6" rx="4" ry="1.8" />
        <path d={blob(&[(-9.0, -31.0), (8.0, -31.0), (11.5, -14.0), (13.5, -2.5), (0.0, -3.5), (-12.5, -2.5), (-11.5, -15.0)])} />
        <path d={blob(&[(-6.5, -49.0), (6.5, -49.0), (8.0, -39.0), (7.0, -29.0), (-7.0, -29.0), (-8.0, -39.0)])} />
        <g transform={format!("rotate({} 7 -48)", n(arm_angle))}>
            <path d={blob(&[(6.0, -48.0), (10.0, -43.0), (11.0, -34.0), (9.0, -30.0), (7.0, -34.0)])} />
            <circle cx="9.5" cy="-30" r="2.4" />
        </g>
        <circle cx="2.5" cy="-60" r="6.6" />
        <path d={blob(&[(0.0, -71.5), (7.5, -68.0), (9.5, -60.5), (13.5, -51.0), (12.5, -41.0), (-12.0, -42.0), (-12.5, -52.0), (-9.5, -63.0)])} opacity="0.97" />
        <path d="M5.5 -63 C9 -62 10.5 -58 9 -55 L7 -56 Z" />
    </g>)
}

fn old_man(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 70.0;
    svgr!(<g>
        {legs(f, -38.0, 5.2, 8.5, 5.6)}
        <path d={blob(&[(6.0, -81.0), (14.5, -75.0), (16.5, -60.0), (15.5, -44.0), (14.5, -33.0), (1.0, -31.0), (-12.5, -32.5), (-14.0, -52.0), (-11.5, -71.0), (-4.0, -83.0)])} />
        <g transform={format!("rotate({} 10 -73)", n(arm_angle))}>
            <path d={blob(&[(9.0, -74.0), (18.0, -65.0), (26.0, -59.0), (27.0, -55.5), (22.5, -54.0), (14.0, -60.0)])} />
            <circle cx="26" cy="-55.5" r="3.1" />
        </g>
        <circle cx="12.5" cy="-87" r="8.6" />
        <path d="M19.5 -89 L24 -84.5 L19.5 -83 Z" />
        <path d="M5 -86 C2 -84 2.5 -80 6 -79 C5 -82 6 -84 7 -85 Z" />
        <path d="M14 -79 C17 -76 20 -77 21 -80 L18 -81 Z" />
        <circle cx="19.2" cy="-88.6" r="2.7" fill="none" stroke={PAPER} stroke-width="0.9" opacity="0.9" />
        <path d="M16.5 -89 L12.5 -89.5" stroke={PAPER} stroke-width="0.7" opacity="0.8" />
    </g>)
}

fn gent(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 120.0;
    svgr!(<g>
        {legs(f, -45.0, 4.2, 7.0, 6.2)}
        <path d={blob(&[(4.0, -87.0), (11.0, -83.0), (12.5, -67.0), (10.5, -51.0), (5.5, -46.0), (-2.0, -45.0), (-9.0, -31.0), (-14.5, -33.0), (-11.5, -51.0), (-10.5, -71.0), (-5.5, -86.0)])} />
        <path d="M2 -78 C5 -72 6 -66 4 -60" fill="none" stroke={GOLD} stroke-width="1.1" />
        <line x1="13.5" y1="-57" x2="20" y2="-1" stroke={INK} stroke-width="2.2" />
        <circle cx="13.3" cy="-58.5" r="2.6" fill={GOLD} />
        <g transform={format!("rotate({} 8 -82)", n(arm_angle))}>
            <path d={blob(&[(7.0, -83.0), (13.5, -72.0), (15.0, -61.0), (12.0, -59.5), (9.0, -68.0)])} />
            <circle cx="13" cy="-59.5" r="2.5" />
        </g>
        <rect x="-1" y="-91" width="5" height="6" />
        <circle cx="2" cy="-95" r="7.2" />
        <path d="M8 -97 L12.5 -93 L8 -92 Z" />
        <path d="M3 -89 L8 -88.5 L5 -83 Z" />
        <path d="M-5.5 -101 L-6.5 -124 L10.5 -124 L9.5 -101 Z" />
        <ellipse cx="2" cy="-100.5" rx="13.5" ry="2.6" />
        <rect x="-6.2" y="-106" width="16.2" height="2.4" fill={GOLD_DEEP} opacity="0.9" />
    </g>)
}

fn youth(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 120.0;
    svgr!(<g>
        {legs(f, -43.0, 5.0, 7.5, 5.6)}
        <path d={blob(&[(4.0, -77.0), (11.0, -72.5), (12.5, -58.0), (11.0, -43.0), (0.0, -41.5), (-9.5, -43.0), (-10.5, -60.0), (-8.5, -72.5), (-3.0, -77.5)])} />
        <g transform={format!("rotate({} 8 -72)", n(arm_angle))}>
            <path d={blob(&[(7.0, -73.0), (12.5, -64.0), (14.5, -50.0), (11.5, -48.5), (8.5, -60.0)])} />
            <circle cx="13" cy="-48" r="2.8" />
        </g>
        <rect x="-1.5" y="-80" width="5.5" height="5" />
        <circle cx="2" cy="-85.5" r="7.6" />
        <path d="M-7 -86.5 C-7.5 -95 6 -98 10 -90 L16.5 -88 C13 -86 6 -86.5 -7 -85.5 Z" />
        <path d="M9 -86 L12 -83 L9 -82 Z" />
    </g>)
}

fn man(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 120.0;
    svgr!(<g>
        {legs(f, -40.0, 5.2, 8.0, 5.8)}
        <path d={blob(&[(4.0, -79.0), (12.0, -74.5), (13.5, -58.0), (13.0, -38.0), (12.5, -30.0), (-11.0, -30.0), (-12.0, -50.0), (-10.0, -72.0), (-3.5, -79.5)])} />
        <g transform={format!("rotate({} 8 -74)", n(arm_angle))}>
            <path d={blob(&[(7.5, -75.0), (13.0, -64.0), (15.0, -50.0), (12.0, -48.5), (9.0, -61.0)])} />
            <circle cx="13.5" cy="-48" r="2.9" />
        </g>
        <rect x="-1.5" y="-82" width="5.5" height="5" />
        <circle cx="2" cy="-88" r="7.8" />
        <path d="M-6.5 -89 C-7 -97 2 -99 8 -95 C6 -93 0 -93 -4 -88 Z" />
        <path d="M9.4 -89.5 L12.4 -86 L9.4 -85 Z" />
        <circle cx="8.3" cy="-89.8" r="2.4" fill="none" stroke={PAPER} stroke-width="0.8" opacity="0.85" />
    </g>)
}

fn woman(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 110.0;
    svgr!(<g>
        <ellipse cx="4" cy="-1.6" rx="4.6" ry="2" />
        <ellipse cx="-4" cy="-1.6" rx="4.6" ry="2" />
        <path d={blob(&[(-8.0, -51.0), (8.0, -51.0), (12.0, -26.0), (14.5, -3.0), (0.0, -4.0), (-14.5, -3.0), (-12.0, -27.0)])} />
        <path d={blob(&[(-6.5, -75.0), (7.0, -75.0), (8.5, -62.0), (7.5, -49.0), (-7.5, -49.0), (-8.5, -62.0)])} />
        <g transform={format!("rotate({} 7 -73)", n(arm_angle))}>
            <path d={blob(&[(6.0, -74.0), (11.5, -66.0), (13.0, -54.0), (10.0, -53.0), (7.5, -63.0)])} />
            <circle cx="11.5" cy="-53" r="2.5" />
            <rect x="9" y="-66" width="5" height="24" rx="2.5" transform="rotate(-25 11.5 -54)" fill={PAPER} stroke={INK} stroke-width="1" />
        </g>
        <rect x="-1.2" y="-79" width="4.6" height="5" />
        <circle cx="1.8" cy="-84" r="6.9" />
        <circle cx="-5.5" cy="-87" r="4.6" />
        <path d="M8.2 -85 L11 -82 L8.2 -81 Z" />
    </g>)
}

fn bowler(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 150.0;
    svgr!(<g>
        {legs(f, -42.0, 5.4, 8.0, 5.6)}
        <path d={blob(&[(4.0, -76.0), (11.5, -71.0), (12.5, -55.0), (11.5, -40.0), (-10.5, -40.0), (-11.5, -56.0), (-9.5, -71.0), (-3.5, -76.5)])} />
        <g transform={format!("rotate({} 8 -71)", n(arm_angle))}>
            <path d={blob(&[(7.0, -72.0), (12.0, -62.0), (13.5, -49.0), (10.5, -48.0), (8.0, -59.0)])} />
            <circle cx="12" cy="-48" r="2.7" />
        </g>
        <circle cx="1.5" cy="-83" r="7.4" />
        <path d="M-7.5 -86 C-7.5 -97 10 -97 10 -86 Z" />
        <ellipse cx="1.3" cy="-86" rx="11.5" ry="2.2" />
    </g>)
}

fn bonnet(f: &Figure) -> Svgr<'static> {
    let arm_angle = -f.arm * 150.0;
    svgr!(<g>
        <ellipse cx="3" cy="-1.6" rx="4.2" ry="1.9" />
        <path d={blob(&[(-7.5, -48.0), (7.5, -48.0), (12.5, -22.0), (14.0, -2.5), (-14.0, -2.5), (-12.0, -23.0)])} />
        <path d={blob(&[(-6.0, -70.0), (6.5, -70.0), (7.5, -57.0), (7.0, -46.0), (-7.0, -46.0), (-7.5, -58.0)])} />
        <g transform={format!("rotate({} 6 -68)", n(arm_angle))}>
            <path d={blob(&[(5.5, -69.0), (10.5, -60.0), (11.5, -49.0), (9.0, -48.5), (7.0, -58.0)])} />
            <circle cx="10.2" cy="-48.5" r="2.4" />
        </g>
        <circle cx="1.6" cy="-78" r="6.6" />
        <path d="M-7.5 -76 C-9 -89 6 -92 11 -82 L12.5 -75 C8 -79 2 -83 -4 -76 Z" />
    </g>)
}

/// A lantern with its glow, hanging at (x, y).
pub fn lantern(x: f32, y: f32, scale: f32, flicker: f32) -> Svgr<'static> {
    let glow = 0.75 + 0.25 * flicker;
    svgr!(<g transform={place(x, y, scale)}>
        <circle cx="0" cy="8" r={46.0 * glow} fill="url(#glow-lamp)" />
        <path d="M-4 -6 L4 -6 L3 -9 L-3 -9 Z" fill={INK} />
        <path d="M0 -9 L0 -14" stroke={INK} stroke-width="1.2" />
        <rect x="-6" y="-6" width="12" height="17" rx="2" fill={LAMP} stroke={INK} stroke-width="1.5" />
        <path d="M-6 0.5 H6 M0 -6 V11" stroke={INK} stroke-width="0.9" />
        <rect x="-7" y="10.5" width="14" height="2.5" fill={INK} />
    </g>)
}
