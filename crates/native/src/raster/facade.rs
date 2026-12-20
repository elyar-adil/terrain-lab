//! Resolve the exact elevation used to place the projecting bays, balconies
//! and AC platforms. U is measured in metres, V in storeys.
use super::{V, hash, street::noise, vec};
use city_scene::facades::cn_grammar::*;

fn srgb(t: V) -> V {
    V::new(t.x.sqrt(), t.y.sqrt(), t.z.sqrt()) * 235.
}

pub(super) fn shade(e: &Elevation, uv: V, tint: V, p: V, view: V, n: V, tangent: V) -> (V, bool) {
    let tile = (uv.x / e.width).floor();
    let mirror = tile.rem_euclid(2.) > 0.5;
    let mut u = uv.x.rem_euclid(e.width);
    if mirror {
        u = e.width - u;
    }
    let v = uv.y.rem_euclid(1.) * e.storey_m;
    let seed = hash((n.dot(p) * 3.).round() + tile * 11., uv.y);
    let mut wall = srgb(tint * 0.86);
    let module = e.module_m.max(0.06);
    let grime = noise(uv.x * 5., p.y * 0.65) * 0.27 + noise(uv.x * 0.76, p.y * 0.31) * 0.25;
    let tile_tone = match e.skin {
        Skin::Paint => 1.,
        Skin::Render => 0.93 + 0.12 * hash(uv.x * 100., p.y * 100.),
        _ => {
            let w = match e.skin {
                Skin::Brick => 0.245,
                Skin::Tile => module * 1.95,
                Skin::Panel => 1.25,
                _ => module * 1.6,
            };
            let y = p.y / module;
            let x = (uv.x
                + if e.skin == Skin::Brick {
                    y.floor().rem_euclid(2.) * 0.5 * w
                } else {
                    0.
                })
                / w;
            let joint = x.rem_euclid(1.) * w < 0.009 || y.rem_euclid(1.) * module < 0.009;
            if e.skin == Skin::Brick {
                wall = wall.lerp(V::new(152., 83., 61.), 0.55)
            }
            if joint {
                if e.skin == Skin::Brick { 1.13 } else { 0.75 }
            } else {
                0.94 + 0.11 * hash(x, y)
            }
        }
    };
    wall = wall * (tile_tone * (1. - grime * e.weather));
    if e.flags & FLAG_SLAB_BAND != 0 && v < 0.14 {
        wall = srgb(vec(e.trim)) * 0.86;
    }
    let Some(span) = e.spans.iter().find(|s| s.x0 <= u && u < s.x1) else {
        return (wall, false);
    };
    let (x, w) = (u - span.x0, span.x1 - span.x0);
    let trim = srgb(vec(e.trim));
    let frame = srgb(vec(e.frame));
    let (sill, head, panes, sash) = match span.part {
        Part::Wall => return (wall, false),
        Part::Strip | Part::Pier => return (trim * tile_tone, false),
        Part::Panel => return (wall * if x < 0.02 || v < 0.03 { 0.62 } else { 1. }, false),
        Part::Window {
            sill,
            head,
            panes,
            sash,
        } => (sill, head, panes, sash),
        Part::Bay { panes, sash } => (BAY_SILL_M, bay_head(e.storey_m), panes, sash),
        Part::AcNiche => {
            return (
                if v < LOUVRE_TOP_M {
                    frame
                        * if v.rem_euclid(0.079) < 0.026 {
                            0.28
                        } else {
                            0.81
                        }
                } else {
                    wall
                },
                false,
            );
        }
        Part::Stair => (1.35, e.storey_m - 0.25, 2, Sash::Sliding),
        Part::Balcony { .. } | Part::Loggia { .. } => (0., door_head(e.storey_m), 3, Sash::Sliding),
        Part::Curtain { module } => (
            0.82,
            e.storey_m,
            (w / module).round().max(1.) as u8,
            Sash::Fixed,
        ),
    };
    let curtain = matches!(span.part, Part::Curtain { .. });
    if v < sill || v > head {
        if curtain {
            return (srgb(vec(e.tint)) * 0.44, true);
        }
        if (v - sill).abs() < 0.07 || (e.flags & FLAG_SURROUND != 0 && (v - head).abs() < 0.14) {
            return (trim, false);
        }
        if v < sill {
            wall = wall * (1. - 0.26 * (-(sill - v) * 3.).exp());
        }
        return (wall, false);
    }
    // Intersect a recessed glazing plane. Side reveals occlude the frame
    // at grazing angles and lower sills catch more sky than upper returns.
    let ray = view / view.dot(n).max(0.008);
    let depth = if curtain {
        0.025
    } else if e.flags & FLAG_DEEP_REVEAL != 0 {
        0.21
    } else {
        0.105
    };
    let a = x - ray.dot(tangent) * depth * if mirror { -1. } else { 1. };
    let b = v - ray.y * depth;
    if a <= 0. || a >= w || b < sill || b > head {
        return (wall * if b < sill { 0.92 } else { 0.55 }, false);
    }
    let edge = a.min(w - a).min(b - sill).min(head - b);
    let pane = w / panes.max(1) as f32;
    let mid = ((a + 0.5 * pane).rem_euclid(pane) - pane * 0.5).abs();
    let cross = match sash {
        Sash::Fixed if !curtain => head - 0.46,
        Sash::Casement => sill + 0.48,
        _ => -1.,
    };
    if edge < 0.06
        || mid < 0.031
        || (b - cross).abs() < 0.028
        || (sash == Sash::Lattice && a.rem_euclid(0.24) < 0.022)
    {
        return (frame * if edge < 0.013 { 0.46 } else { 0.94 }, false);
    }
    if uv.y < e.grille_storeys as f32 && (a.rem_euclid(0.135) < 0.012 || b.rem_euclid(0.52) < 0.018)
    {
        return (V::new(127., 126., 121.), false);
    }
    let room = hash(seed * 1000., span.x0 * 2.);
    let base = match e.glass {
        Glass::Residential => V::new(46., 57., 62.),
        Glass::Office => V::new(36., 64., 75.),
        _ => srgb(vec(e.tint)) * 0.54,
    };
    let blind = if curtain || e.glass == Glass::Office {
        b > head - (head - sill) * (room - 0.56).max(0.) * 1.95
    } else {
        a.min(w - a) < w * (room - 0.39).max(0.) * 0.68
    };
    let mut c = base * (0.69 + 0.56 * seed);
    if blind {
        let cloth = if curtain {
            0.75 + 0.17 * (b * 91.).sin()
        } else {
            0.84 + 0.16 * (a * 39.).sin()
        };
        c = c.lerp(
            V::new(170., 155., 130.) * cloth,
            if curtain { 0.28 } else { 0.59 },
        );
    }
    (c, true)
}
