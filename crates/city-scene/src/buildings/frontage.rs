//! Configurable retail cladding and roof screens. All dimensions are in metres.
use super::cn_kit::{PAINT, projection};
use super::cn_shopsigns::oriented_quad;
use super::level;
use crate::facades::{GROUND_STOREY_M, cn_signs};
use crate::math::{Vec2, signed_area};
use crate::mesh::{GroupStyle, MeshBuilder};
use urban::BuildingRecipe;

struct Face {
    left: Vec2,
    right: Vec2,
    out: Vec2,
    width: f32,
}
impl Face {
    fn new(ring: &[Vec2], i: usize) -> Self {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let (left, end) = if signed_area(ring) > 0. {
            (b, a)
        } else {
            (a, b)
        };
        let right = (end - left).normalize();
        Self {
            left,
            right,
            out: right.left_normal(),
            width: a.distance(b),
        }
    }
    fn point(&self, x: f32, d: f32) -> Vec2 {
        self.left + self.right * x + self.out * d
    }
    fn panel(
        &self,
        builder: &mut MeshBuilder,
        x: [f32; 2],
        y: [f32; 2],
        d: [f32; 2],
        colour: [f32; 3],
    ) {
        projection(
            builder,
            PAINT,
            Some(colour),
            self.point(x[0], d[0]),
            self.point(x[1], d[0]),
            self.out,
            d[1] - d[0],
            y[0],
            y[1],
            None,
        );
    }
}

const METAL: [f32; 3] = [0.68, 0.72, 0.76];
const STEEL: [f32; 3] = [0.18, 0.205, 0.24];

pub(super) fn screen(ring: &[Vec2], top: f32, r: &BuildingRecipe, builder: &mut MeshBuilder) {
    let h = r.screen_metres;
    let n = r.lettering.chars().count();
    for i in 0..ring.len() {
        if r.entrance_edge.is_some_and(|edge| edge != i) {
            continue;
        }
        let f = Face::new(ring, i);
        let w = f.width;
        if w < 3. {
            continue;
        }
        let spans = (w / 3.4).ceil() as usize;
        for j in 0..=spans {
            let x = 0.36 + (w - 0.72) * j as f32 / spans as f32;
            f.panel(
                builder,
                [x - 0.075, x + 0.075],
                [top, top + h],
                [-0.65, -0.48],
                STEEL,
            );
        }
        if let Some(bow) = r.display_bow_metres {
            // Faceted cabinets follow a shallow parabolic bow. Each chord
            // carries its own bezel and face, with supports on the roof.
            let count = (w / 1.25).ceil() as usize;
            let point = |j: usize| {
                let u = j as f32 / count as f32;
                f.point(0.18 + (w - 0.36) * u, -0.46 + 4. * u * (1. - u) * bow.min(w * 0.15))
            };
            for j in 0..count {
                let (a, b) = (point(j), point(j + 1));
                let panel = Face {
                    left: a,
                    right: (b - a).normalize(),
                    out: (b - a).normalize().left_normal(),
                    width: a.distance(b),
                };
                panel.panel(builder, [0., panel.width], [top, top + h], [0., 0.24], STEEL);
                panel.panel(
                    builder,
                    [0.005, panel.width - 0.005],
                    [top + 0.13, top + h - 0.13],
                    [0.24, 0.27],
                    [0.044, 0.047, 0.059],
                );
            }
            continue;
        }
        let blades = (h / 0.35).round().max(1.) as usize;
        for j in 0..blades {
            let y = top + (j as f32 + 0.24) * h / blades as f32;
            f.panel(
                builder,
                [0.25, w - 0.25],
                [y, y + 0.56 * h / blades as f32],
                [-0.48, -0.27],
                METAL,
            );
        }
        if n == 0 {
            continue;
        }
        builder.style(
            cn_signs::LETTERS,
            GroupStyle {
                cast_shadow: false,
                receive_shadow: true,
                alpha_cutout: true,
                dynamic: false,
            },
        );
        let pitch = (w * 0.92 / n as f32).min(h * 1.13);
        let side = (pitch * 0.96).min(h * 0.84);
        let y = top + 0.51 * h;
        for (j, ch) in r.lettering.chars().enumerate() {
            let Some(uv) = cn_signs::letter_uv(ch) else {
                continue;
            };
            let x = w * 0.5 + (j as f32 + 0.5 - n as f32 * 0.5) * pitch;
            let colour = if r.retail {
                [0.82, 0.035, 0.15]
            } else {
                [0.9, 0.43, 0.22]
            };
            oriented_quad(
                builder,
                cn_signs::LETTERS,
                f.point(x - side * 0.5, -0.11),
                f.point(x + side * 0.5, -0.11),
                y - side * 0.5,
                y + side * 0.5,
                f.out,
                uv,
                Some(colour),
            );
        }
    }
}

pub(super) fn retail(
    plan: &[Vec2],
    ring: &[Vec2],
    top: f32,
    r: &BuildingRecipe,
    builder: &mut MeshBuilder,
) {
    let base = level::GROUND + GROUND_STOREY_M;
    for (&a, &b) in plan.iter().zip(plan.iter().cycle().skip(1)) {
        builder.wall(PAINT, a, b, base, top, Some(r.cladding));
    }
    let Some(i) = r.entrance_edge.filter(|i| *i < ring.len()) else {
        return;
    };
    let f = Face::new(ring, i);
    if f.width < 8. {
        return;
    }
    let w = f.width;
    let h = top - base;
    // Continue the gallery down the long returns on a corner centre.
    // The spandrel conceals floor slabs between the glazed shop levels.
    if r.glazed_returns && h > 4. {
        for j in 0..ring.len() {
            let wall = Face::new(ring, j);
            if j == i || wall.width < 14. {
                continue;
            }
            let n = (wall.width / r.bay_metres.max(2.5)).round().max(2.) as usize;
            let pitch = wall.width / n as f32;
            let floors = (h / r.storey_metres.max(2.5)).round().max(1.) as usize;
            let rise = (h - 1.2) / floors as f32;
            wall.panel(builder, [0., wall.width], [top - 1.2, top], [0., 0.82], METAL);
            wall.panel(builder, [0., wall.width], [base - 0.18, base + 0.2],
                [0., r.canopy_metres.max(0.85)], STEEL);
            for bay in 0..n {
                let x = pitch * bay as f32;
                let end = x + pitch;
                if bay % 5 == 4 {
                    wall.panel(builder, [x, end], [base, top - 1.2], [0., 0.63], METAL);
                    continue;
                }
                wall.panel(builder, [x, x + 0.55], [base, top - 1.2], [0., 0.57], r.cladding);
                for k in 0..floors {
                    let y = base + k as f32 * rise;
                    let tint = r.tint.map(|v| v * (0.32 + 0.18 * super::hash_u32(163, bay as i32, k as i32)));
                    builder.wall("cnres.glass", wall.point(x + 0.55, 0.08), wall.point(end, 0.08),
                        y + 0.55, y + rise - 0.13, Some(tint));
                    wall.panel(builder, [x + 0.55, end], [y, y + 0.55], [0., 0.34], STEEL);
                }
                for m in 1..4 {
                    let u = x + 0.55 + (pitch - 0.55) * m as f32 * 0.25;
                    wall.panel(builder, [u - 0.04, u + 0.04], [base, top - 1.2], [0.08, 0.19], STEEL);
                }
            }
        }
    }
    let split = w * (1. - r.ribbed_fraction);
    let bays = r.poster_count.map_or_else(
        || (split / r.bay_metres).round().max(1.) as usize,
        usize::from,
    );
    let mid = [base + h * 0.13, base + h * 0.72];
    // Stone rainscreen with recessed joints, then poster lightboxes.
    if split > 2. {
        let cols = (split / 2.3).ceil() as usize;
        let rows = (h / 1.65).ceil() as usize;
        for col in 0..cols {
            let x = split / cols as f32;
            for row in 0..rows {
                let y = h / rows as f32;
                let gain = 0.94 + 0.06 * super::hash_u32(139, col as i32, row as i32);
                f.panel(
                    builder,
                    [x * col as f32, x * (col + 1) as f32 - 0.023],
                    [base + y * row as f32, base + y * (row + 1) as f32 - 0.018],
                    [0., 0.085],
                    r.cladding.map(|v| v * gain),
                );
            }
        }
        let pitch = split / bays.max(1) as f32;
        let half = (pitch * 0.3).min(h * 0.145);
        for j in 0..bays {
            let x = (j as f32 + 0.5) * pitch;
            if half < 0.5 {
                continue;
            }
            f.panel(builder, [x - half, x + half], mid, [0.085, 0.32], STEEL);
            let colour = [
                [0.04, 0.042, 0.064],
                [0.02, 0.45, 0.49],
                [0.7, 0.8, 0.83],
                [0.05, 0.04, 0.05],
            ][j % 4];
            f.panel(
                builder,
                [x - half + 0.2, x + half - 0.2],
                [mid[0] + 0.2, mid[1] - 0.2],
                [0.32, 0.36],
                colour,
            );
        }
    }
    if w - split > 4. {
        let count = ((w - split) / 0.95).round() as usize;
        let pitch = (w - split) / count as f32;
        f.panel(builder, [split, w], [base, top], [0., 0.5], STEEL);
        for j in 0..count {
            let x = split + pitch * j as f32;
            f.panel(
                builder,
                [x, x + pitch * 0.62],
                [base, top],
                [0.5, 1.23],
                METAL,
            );
        }
        let x = split + (w - split) * 0.44;
        let half = ((w - split) * 0.215).min(h * 0.405);
        let y = base + h * 0.56;
        let v = half * 0.545;
        f.panel(
            builder,
            [x - half, x + half],
            [y - v, y + v],
            [1.23, 1.56],
            METAL,
        );
        f.panel(
            builder,
            [x - half + 0.26, x + half - 0.26],
            [y - v + 0.26, y + v - 0.26],
            [1.56, 1.61],
            [0.018, 0.024, 0.031],
        );
    }
    if r.canopy_metres > 0. {
        f.panel(
            builder,
            [0., w],
            [base - 0.18, base + 0.12],
            [0., r.canopy_metres],
            STEEL,
        );
        f.panel(
            builder,
            [0., w],
            [base + 0.12, base + 0.22],
            [0., r.canopy_metres],
            METAL,
        );
    }
}
