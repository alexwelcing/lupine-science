//! Crystal lattices in perspective, the "dreams" of the machines: atoms as glowing beads,
//! bonds as engraved lines, turned in three dimensions and drawn back to front.
#![allow(dead_code)]

use crate::style::*;
use fframes::{Svgr, svgr};
use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Structure {
    /// Rock salt: two kinds of atom alternating on a cube.
    RockSalt,
    /// Body-centred cubic.
    Bcc,
    /// Perovskite: a cube of octahedra.
    Perovskite,
    /// A framework of open cages, the crystal sponge.
    Cage,
    /// A layered, hexagonal sheet stack.
    Layers,
}

#[derive(Debug, Clone)]
pub struct Lattice {
    pub atoms: Vec<([f32; 3], u8)>,
    pub bonds: Vec<(usize, usize)>,
}

impl Lattice {
    pub fn new(structure: Structure, cells: i32) -> Self {
        let mut atoms: Vec<([f32; 3], u8)> = Vec::new();
        let mut bonds = Vec::new();
        let span = cells as f32;
        let center = |v: f32| v - span / 2.0;
        match structure {
            Structure::RockSalt | Structure::Bcc | Structure::Perovskite => {
                for x in 0..=cells {
                    for y in 0..=cells {
                        for z in 0..=cells {
                            let kind = if structure == Structure::RockSalt { ((x + y + z) % 2) as u8 } else { 0 };
                            atoms.push(([center(x as f32), center(y as f32), center(z as f32)], kind));
                        }
                    }
                }
                let idx = |x: i32, y: i32, z: i32| ((x * (cells + 1) + y) * (cells + 1) + z) as usize;
                for x in 0..=cells {
                    for y in 0..=cells {
                        for z in 0..=cells {
                            if x < cells {
                                bonds.push((idx(x, y, z), idx(x + 1, y, z)));
                            }
                            if y < cells {
                                bonds.push((idx(x, y, z), idx(x, y + 1, z)));
                            }
                            if z < cells {
                                bonds.push((idx(x, y, z), idx(x, y, z + 1)));
                            }
                        }
                    }
                }
                if structure != Structure::RockSalt {
                    let corner_count = atoms.len();
                    for x in 0..cells {
                        for y in 0..cells {
                            for z in 0..cells {
                                let c = atoms.len();
                                atoms.push(([center(x as f32 + 0.5), center(y as f32 + 0.5), center(z as f32 + 0.5)], 1));
                                if structure == Structure::Bcc {
                                    for (dx, dy, dz) in [(0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1), (1, 1, 0), (1, 0, 1), (0, 1, 1), (1, 1, 1)] {
                                        bonds.push((c, idx(x + dx, y + dy, z + dz)));
                                    }
                                } else {
                                    // octahedron of face centres around the body centre
                                    for (dx, dy, dz) in [(0.5, 0.0, 0.0), (-0.5, 0.0, 0.0), (0.0, 0.5, 0.0), (0.0, -0.5, 0.0), (0.0, 0.0, 0.5), (0.0, 0.0, -0.5)] {
                                        let f = atoms.len();
                                        atoms.push(([center(x as f32 + 0.5 + dx), center(y as f32 + 0.5 + dy), center(z as f32 + 0.5 + dz)], 2));
                                        bonds.push((c, f));
                                    }
                                }
                            }
                        }
                    }
                    let _ = corner_count;
                }
            }
            Structure::Cage => {
                // truncated cubes: a cage of eight-atom rings at every cell
                for x in 0..cells {
                    for y in 0..cells {
                        for z in 0..cells {
                            let base = atoms.len();
                            let o = [center(x as f32 + 0.5), center(y as f32 + 0.5), center(z as f32 + 0.5)];
                            let s = 0.32;
                            let pts = [
                                [s, s, s], [-s, s, s], [-s, -s, s], [s, -s, s],
                                [s, s, -s], [-s, s, -s], [-s, -s, -s], [s, -s, -s],
                            ];
                            for p in pts {
                                atoms.push(([o[0] + p[0], o[1] + p[1], o[2] + p[2]], 0));
                            }
                            for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)] {
                                bonds.push((base + a, base + b));
                            }
                            // linkers to the next cage
                            if x + 1 < cells {
                                bonds.push((base, base + 8 * (cells * cells) as usize + 1));
                            }
                        }
                    }
                }
                bonds.retain(|(a, b)| *a < atoms.len() && *b < atoms.len());
            }
            Structure::Layers => {
                for layer in 0..cells {
                    for i in -cells..=cells {
                        for j in -cells..=cells {
                            let x = i as f32 * 0.866;
                            let z = j as f32 + if i % 2 == 0 { 0.0 } else { 0.5 };
                            if x * x + z * z > (span * 0.9).powi(2) {
                                continue;
                            }
                            atoms.push(([x * 0.8, center(layer as f32) * 1.2, z * 0.8], (layer % 2) as u8));
                        }
                    }
                }
                for a in 0..atoms.len() {
                    for b in a + 1..atoms.len() {
                        let (p, q) = (atoms[a].0, atoms[b].0);
                        let d2 = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2);
                        if (p[1] - q[1]).abs() < 0.01 && d2 < 0.75 {
                            bonds.push((a, b));
                        }
                    }
                }
            }
        }
        Self { atoms, bonds }
    }

    /// Draws the lattice centred on (cx, cy), `size` pixels per cell, turned by `yaw`
    /// and `pitch` (radians). `colors` are the bead colours by atom kind.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        cx: f32,
        cy: f32,
        size: f32,
        yaw: f32,
        pitch: f32,
        colors: &[&str],
        bond: &str,
        glow: f32,
        reveal: f32,
    ) -> Svgr<'static> {
        let (sy, cyw) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let project = |p: [f32; 3]| -> (f32, f32, f32) {
            let x = p[0] * cyw + p[2] * sy;
            let z = -p[0] * sy + p[2] * cyw;
            let y = p[1] * cp - z * sp;
            let z = p[1] * sp + z * cp;
            let persp = 4.5 / (4.5 + z);
            (cx + x * size * persp, cy + y * size * persp, z)
        };
        let projected: Vec<_> = self.atoms.iter().map(|(p, k)| (project(*p), *k)).collect();
        let shown = ((self.atoms.len() as f32) * clamp01(reveal)).ceil() as usize;
        let mut lines = String::new();
        for (a, b) in &self.bonds {
            if *a >= shown || *b >= shown {
                continue;
            }
            let (pa, pb) = (projected[*a].0, projected[*b].0);
            let _ = write!(lines, "M{} {} L{} {} ", n(pa.0), n(pa.1), n(pb.0), n(pb.1));
        }
        let mut order: Vec<usize> = (0..shown.min(projected.len())).collect();
        order.sort_by(|a, b| projected[*b].0.2.partial_cmp(&projected[*a].0.2).unwrap_or(std::cmp::Ordering::Equal));
        let mut beads = Vec::with_capacity(order.len());
        for i in order {
            let ((x, y, z), kind) = projected[i];
            let depth = clamp01(0.5 - z / 4.0);
            let r = size * (0.11 + 0.05 * f32::from(kind == 0)) * (0.75 + depth * 0.5);
            let color = colors[(kind as usize).min(colors.len() - 1)];
            beads.push(svgr!(<g>
                <circle cx={x} cy={y} r={r} fill={color.to_owned()} stroke={INK} stroke-width="1" opacity={0.55 + depth * 0.45} />
                <circle cx={x - r * 0.3} cy={y - r * 0.35} r={r * 0.28} fill="#ffffff" opacity={0.55 * depth} />
            </g>));
        }
        let halo = if glow > 0.01 {
            svgr!(<circle cx={cx} cy={cy} r={size * 3.2} fill="url(#glow-blue)" opacity={glow} />)
        } else {
            Svgr::default()
        };
        svgr!(<g>
            {halo}
            <path d={lines} stroke={bond.to_owned()} stroke-width="1.4" fill="none" opacity="0.85" />
            {beads}
        </g>)
    }
}

/// A tiny lattice glyph (a cube in perspective) for skies full of dreamed crystals.
pub fn glyph(x: f32, y: f32, s: f32, angle: f32, color: &str, opacity: f32) -> Svgr<'static> {
    let (sa, ca) = angle.sin_cos();
    let rot = |px: f32, py: f32| (x + (px * ca - py * sa) * s, y + (px * sa + py * ca) * s);
    let a = rot(-1.0, -0.6);
    let b = rot(0.0, -1.1);
    let c = rot(1.0, -0.6);
    let d = rot(1.0, 0.6);
    let e = rot(0.0, 1.1);
    let f = rot(-1.0, 0.6);
    let o = rot(0.0, 0.0);
    let path = format!(
        "M{} {} L{} {} L{} {} L{} {} L{} {} L{} {} Z M{} {} L{} {} M{} {} L{} {} M{} {} L{} {}",
        n(a.0), n(a.1), n(b.0), n(b.1), n(c.0), n(c.1), n(d.0), n(d.1), n(e.0), n(e.1), n(f.0), n(f.1),
        n(o.0), n(o.1), n(a.0), n(a.1), n(o.0), n(o.1), n(c.0), n(c.1), n(o.0), n(o.1), n(e.0), n(e.1)
    );
    svgr!(<path d={path} stroke={color.to_owned()} stroke-width="1.1" fill="none" opacity={opacity} />)
}
