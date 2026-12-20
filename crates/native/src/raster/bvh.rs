//! World-space acceleration structure for secondary rays. All instances are
//! transformed by the same code as the rasterizer, before camera clipping.
use super::{V, Vertex, material};

struct Face<'a> {
    v: [Vertex; 3],
    tint: V,
    mat: &'a str,
    centroid: V,
}
#[derive(Default)]
pub(super) struct Scene<'a> {
    faces: Vec<Face<'a>>,
    nodes: Vec<Node>,
}
struct Node {
    lo: V,
    hi: V,
    start: usize,
    end: usize,
    right: usize,
    axis: usize,
}
fn axis(v: V, i: usize) -> f32 {
    [v.x, v.y, v.z][i]
}
fn min(a: V, b: V) -> V {
    V::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}
fn max(a: V, b: V) -> V {
    V::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
}
pub(super) struct Hit {
    pub p: V,
    pub n: V,
    pub color: V,
}

#[derive(Clone, Copy)]
struct Bounds {
    lo: V,
    hi: V,
    count: usize,
}
impl Bounds {
    const EMPTY: Self = Self {
        lo: V::new(f32::MAX, f32::MAX, f32::MAX),
        hi: V::new(f32::MIN, f32::MIN, f32::MIN),
        count: 0,
    };
    fn extend(&mut self, b: Self) {
        self.lo = min(self.lo, b.lo);
        self.hi = max(self.hi, b.hi);
        self.count += b.count;
    }
    fn cost(self) -> f32 {
        if self.count == 0 {
            return 0.;
        }
        let d = self.hi - self.lo;
        (d.x * d.y + d.y * d.z + d.z * d.x) * self.count as f32
    }
}

// Split by estimated ray traversal cost, not just triangle count. A large
// road or roof among many small windows otherwise straddles both children.
fn partition(faces: &mut [Face], lo: V, hi: V) -> (usize, usize) {
    const BINS: usize = 12;
    let mut best = (f32::INFINITY, 0, 0);
    let scale = hi - lo;
    let bin = |f: &Face, a| {
        ((axis(f.centroid - lo, a) * BINS as f32 / axis(scale, a)) as usize).min(BINS - 1)
    };
    for a in 0..3 {
        if axis(scale, a) < 1e-5 {
            continue;
        }
        let mut bins = [Bounds::EMPTY; BINS];
        for f in faces.iter() {
            let b = &mut bins[bin(f, a)];
            for v in &f.v {
                b.lo = min(b.lo, v.p);
                b.hi = max(b.hi, v.p);
            }
            b.count += 1;
        }
        let mut right = [Bounds::EMPTY; BINS];
        let mut r = Bounds::EMPTY;
        for i in (0..BINS).rev() {
            r.extend(bins[i]);
            right[i] = r;
        }
        let mut left = Bounds::EMPTY;
        for i in 1..BINS {
            left.extend(bins[i - 1]);
            if left.count == 0 || right[i].count == 0 {
                continue;
            }
            let cost = left.cost() + right[i].cost();
            if cost < best.0 {
                best = (cost, a, i);
            }
        }
    }
    let (_, a, split) = best;
    let mut mid = 0;
    for i in 0..faces.len() {
        if bin(&faces[i], a) < split {
            faces.swap(i, mid);
            mid += 1;
        }
    }
    if mid == 0 || mid == faces.len() {
        mid = faces.len() / 2;
    }
    (mid, a)
}

impl<'a> Scene<'a> {
    pub fn add(&mut self, v: [Vertex; 3], mat: &'a str, tint: V) {
        // Omit paint, tiny fittings and distant ground from the bounce mesh.
        // The ground outside the mesh is handled analytically at ray miss.
        if mat.ends_with("#leaf")
            || mat.starts_with("marking.")
            || mat == "hinterland"
            || mat.starts_with("rail.")
        {
            return;
        }
        let [a, b, c] = v.map(|v| v.p);
        let area = (b - a).cross(c - a);
        if area.dot(area) < 0.04 {
            return;
        }
        self.faces.push(Face {
            v,
            mat,
            tint,
            centroid: (a + b + c) / 3.,
        });
    }
    pub fn build(&mut self) {
        if !self.faces.is_empty() {
            self.split(0, self.faces.len(), 0);
        }
    }
    fn split(&mut self, start: usize, end: usize, depth: usize) -> usize {
        let mut lo = V::new(f32::MAX, f32::MAX, f32::MAX);
        let mut hi = -lo;
        for f in &self.faces[start..end] {
            for v in f.v {
                lo = min(lo, v.p);
                hi = max(hi, v.p);
            }
        }
        let idx = self.nodes.len();
        self.nodes.push(Node {
            lo,
            hi,
            start,
            end,
            right: 0,
            axis: 0,
        });
        if end - start > 4 && depth < 60 {
            let (offset, a) = partition(&mut self.faces[start..end], lo, hi);
            let mid = start + offset;
            self.nodes[idx].axis = a;
            self.split(start, mid, depth + 1);
            self.nodes[idx].right = self.split(mid, end, depth + 1);
        }
        idx
    }
    pub fn trace(&self, o: V, d: V, mut distance: f32) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv = |x: f32| {
            if x.abs() < 1e-10 {
                1e10_f32.copysign(x)
            } else {
                x.recip()
            }
        };
        let r = V::new(inv(d.x), inv(d.y), inv(d.z));
        let mut stack = [0usize; 64];
        let mut len = 1;
        let mut best = None;
        while len > 0 {
            len -= 1;
            let id = stack[len];
            let node = &self.nodes[id];
            let t0 = super::mul(node.lo - o, r);
            let t1 = super::mul(node.hi - o, r);
            let near = min(t0, t1);
            let far = max(t0, t1);
            if near.x.max(near.y).max(near.z).max(0.) > far.x.min(far.y).min(far.z).min(distance) {
                continue;
            }
            if node.right != 0 {
                let (a, b) = if axis(d, node.axis) > 0. {
                    (id + 1, node.right)
                } else {
                    (node.right, id + 1)
                };
                stack[len] = b;
                stack[len + 1] = a;
                len += 2;
                continue;
            }
            for f in &self.faces[node.start..node.end] {
                let [a, b, c] = f.v;
                let e = b.p - a.p;
                let g = c.p - a.p;
                let h = d.cross(g);
                let det = e.dot(h);
                if det.abs() < 1e-7 {
                    continue;
                }
                let s = o - a.p;
                let u = s.dot(h) / det;
                if !(0. ..=1.).contains(&u) {
                    continue;
                }
                let q = s.cross(e);
                let v = d.dot(q) / det;
                if v < 0. || u + v > 1. {
                    continue;
                }
                let t = g.dot(q) / det;
                if t > 0.015 && t < distance {
                    distance = t;
                    best = Some((f, u, v, e.cross(g)));
                }
            }
        }
        best.map(|(f, u, v, normal)| {
            let n = normal.normalized_or_up();
            let n = if n.dot(d) > 0. { -n } else { n };
            let p = o + d * distance;
            let uv = f.v[0].uv * (1. - u - v) + f.v[1].uv * u + f.v[2].uv * v;
            let (color, _) = material(f.mat, p, n, uv, f.tint);
            Hit { p, n, color }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_hit_is_order_independent_and_two_sided() {
        let mut s = Scene::default();
        for i in (1..20).rev() {
            let p = |x, y| Vertex {
                shading: V::default(),
                p: V::new(x, y, i as f32),
                uv: V::default(),
            };
            s.add([p(-1., -1.), p(1., -1.), p(0., 1.)], "roof", V::default());
        }
        s.build();
        let d = V::new(0., 0., 1.);
        assert!(s.trace(V::default(), d, 0.9).is_none());
        assert_eq!(s.trace(V::default(), d, 50.).unwrap().p.z, 1.);
        assert_eq!(s.trace(d * 20., -d, 50.).unwrap().p.z, 19.);
    }
}
