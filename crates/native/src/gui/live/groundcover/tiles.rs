//! Keep only the visible two-metre squares in memory. The triangle index
//! persists across camera moves, as do the sprouts in overlapping squares.
use super::{Patch, Rng, Transform, Vec3, sprout};
use std::collections::HashMap;

type Tile = [i32; 2];
const ROWS: i32 = 28;
const PITCH: f32 = 2. / ROWS as f32;

#[derive(Default)]
pub(super) struct Beds {
    patches: Vec<Patch>,
    index: HashMap<Tile, Vec<usize>>,
    active: HashMap<Tile, Vec<Transform>>,
    height: Option<[f32; 2]>,
}

impl Beds {
    pub(super) fn is_empty(&self) -> bool {
        self.patches.is_empty()
    }

    pub(super) fn insert(&mut self, t: Patch) {
        let [x0, z0] = t.min.map(|v| (v * 0.5).floor() as i32);
        let [x1, z1] = t.max.map(|v| (v * 0.5).floor() as i32);
        let bounds = self.height.get_or_insert([t.a.y; 2]);
        for y in [t.a.y, t.a.y + t.u.y, t.a.y + t.v.y] {
            bounds[0] = bounds[0].min(y);
            bounds[1] = bounds[1].max(y);
        }
        for z in z0..=z1 {
            for x in x0..=x1 {
                self.index
                    .entry([x, z])
                    .or_default()
                    .push(self.patches.len());
            }
        }
        self.patches.push(t);
    }

    pub(super) fn populate(
        &mut self,
        [cx, cy, cz]: [i32; 3],
        seed: u32,
        grass: bool,
        out: &mut Vec<Transform>,
    ) {
        out.clear();
        let Some([low, high]) = self.height else {
            return;
        };
        // The camera can move a metre either way on every axis before
        // the next update. Test against the entire cell to avoid popping.
        let range = super::range(if grass { 84 } else { 81 });
        let y = cy as f32 * 2.;
        let dy = (low - y - 1.01).max(y - high - 1.01).max(0.);
        let r2 = range * range - dy * dy;
        if r2 <= 0. {
            self.active.clear();
            return;
        }
        let x = cx as f32 * 2.;
        let z = cz as f32 * 2.;
        let distance = |a: f32, b: f32, margin: f32| {
            ((a - x).abs() - margin).max(0.).powi(2) + ((b - z).abs() - margin).max(0.).powi(2)
        };
        let near = |[a, b]: Tile| distance(2. * a as f32 + 1., 2. * b as f32 + 1., 2.) <= r2;
        self.active.retain(|&key, _| near(key));
        let span = (range * 0.5).ceil() as i32 + 1;
        for j in cz - span..cz + span {
            for i in cx - span..cx + span {
                let key = [i, j];
                if !near(key) {
                    continue;
                }
                let Some(indices) = self.index.get(&key) else {
                    continue;
                };
                let roots = self.active.entry(key).or_insert_with(|| {
                    let mut roots = Vec::new();
                    let mut occupied = [false; (ROWS * ROWS) as usize];
                    for &k in indices {
                        let patch = &self.patches[k];
                        if grass {
                            turf(patch, key, seed, &mut roots, &mut occupied);
                        } else {
                            let mut rng = Rng::new(patch.seed);
                            for _ in 0..patch.count {
                                let p = patch.sample(&mut rng);
                                let root = sprout(p, patch.colour, &mut rng);
                                if [p.x, p.z].map(|a| (a * 0.5).floor() as i32) == key {
                                    roots.push(root);
                                }
                            }
                        }
                    }
                    roots
                });
                // Both the tile and the camera cell have half-width one.
                // At the far corner their margins cancel, so a centre
                // distance test suffices to copy an entire interior tile.
                if distance(2. * i as f32 + 1., 2. * j as f32 + 1., 0.) <= r2 {
                    out.extend_from_slice(roots);
                } else {
                    out.extend(roots.iter().filter(|v| distance(v[0], v[2], 1.) <= r2));
                }
            }
        }
    }
}

// A single jittered site per 7 cm square in world space. Interpolate the
// actual soil height there, even on a crossfall or across a mesh diagonal.
fn turf(t: &Patch, [i, j]: Tile, seed: u32, out: &mut Vec<Transform>, occupied: &mut [bool]) {
    let floor = |v: f32| (v / PITCH).floor() as i32;
    let [x0, z0] = t.min.map(floor);
    let [x1, z1] = t.max.map(floor);
    let det = t.u.x * t.v.z - t.u.z * t.v.x;
    for z in z0.max(j * ROWS)..=z1.min((j + 1) * ROWS - 1) {
        for x in x0.max(i * ROWS)..=x1.min((i + 1) * ROWS - 1) {
            let slot = ((z - j * ROWS) * ROWS + x - i * ROWS) as usize;
            if occupied[slot] {
                continue;
            }
            let salt =
                seed ^ (x as u32).wrapping_mul(0x9e37_79b9) ^ (z as u32).wrapping_mul(0x85eb_ca6b);
            let mut rng = Rng::new(salt);
            let a = (x as f32 + rng.range(0.08, 0.92)) * PITCH;
            let b = (z as f32 + rng.range(0.08, 0.92)) * PITCH;
            let (dx, dz) = (a - t.a.x, b - t.a.z);
            let u = (dx * t.v.z - dz * t.v.x) / det;
            let v = (dz * t.u.x - dx * t.u.z) / det;
            if u < 0. || v < 0. || u + v > 1. {
                continue;
            }
            occupied[slot] = true;
            let p = Vec3::new(a, t.a.y + u * t.u.y + v * t.v.y, b);
            let mut root = sprout(p, t.colour, &mut rng);
            // The same moisture patch affects a few neighbouring tufts.
            // Short shoots below the local canopy receive less skylight.
            let wet = moisture(seed, a * 3.4, b * 3.4);
            let canopy = 0.66 + 0.62 * wet;
            let light = (0.54 + 0.43 * root[6]).min(1.04);
            root[6] *= canopy;
            root[8] *= light * (1.25 - 0.46 * wet);
            root[9] *= light * (0.86 + 0.23 * wet);
            root[10] *= light;
            out.push(root);
        }
    }
}

fn moisture(seed: u32, x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor() as i32, z.floor() as i32);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t * t * (3. - 2. * t);
    let row = |r| {
        mix(
            urban::hash_u32(seed, i, r),
            urban::hash_u32(seed, i + 1, r),
            x - i as f32,
        )
    };
    mix(row(j), row(j + 1), z - j as f32)
}
