//! Picking against plan prisms, using the same camera basis as the GL pass.
use super::*;
use city_scene::math::{Vec2, Vec3, point_in_ring, point_segment_distance};
use edit::local;
use egui::{Pos2, Rect};
use urban::ModernRoadClass as Class;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Selection {
    Building(usize),
    Road(usize),
}

pub(super) struct Projection {
    eye: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    focal: f32,
    lens: crate::lens::Lens,
    rect: Rect,
}
impl Projection {
    pub fn new(v: View, rect: Rect) -> Self {
        let eye = raster::vec(v.eye);
        let forward = (raster::vec(v.target) - eye).normalized_or_up();
        let right = v.lens.right(forward);
        Self {
            lens: v.lens,
            eye,
            forward,
            right,
            up: right.cross(forward),
            focal: rect.height() * 0.5 / (v.fov.to_radians() * 0.5).tan(),
            rect,
        }
    }
    fn ray(&self, pos: Pos2) -> Vec3 {
        let q = (pos - self.rect.center()) / self.focal;
        let q = q * self.lens.inverse_scale(q.length_sq());
        self.forward + self.right * q.x - self.up * q.y
    }
    fn screen(&self, p: Vec3) -> Pos2 {
        let d = p - self.eye;
        let q = vec2(d.dot(self.right), -d.dot(self.up)) / d.dot(self.forward);
        self.rect.center() + q * (self.focal * (1. + self.lens.k1 * q.length_sq()).max(0.66))
    }
    pub fn pick(&self, city: &ModernCity, pos: Pos2) -> Option<Selection> {
        let ray = self.ray(pos);
        let origin = Vec2::new(self.eye.x, self.eye.z);
        let dir = Vec2::new(ray.x, ray.z);
        let mut best = f32::INFINITY;
        let mut selected = None;
        if ray.y < -0.0001 {
            let t = -self.eye.y / ray.y;
            let point = origin + dir * t;
            let mut nearest = f32::INFINITY;
            for (i, r) in city.hd_roads.iter().enumerate() {
                if !editable(r) {
                    continue;
                }
                for s in r.centreline.windows(2) {
                    let dist = point_segment_distance(point, local(city, s[0]), local(city, s[1]));
                    if dist <= r.width_metres * 0.5 && dist < nearest {
                        best = t;
                        nearest = dist;
                        selected = Some(Selection::Road(i));
                    }
                }
            }
        }
        let mut ring = Vec::new();
        for (i, b) in city.buildings.iter().enumerate() {
            ring.clear();
            ring.extend(b.footprint.iter().map(|p| local(city, *p)));
            if let Some(t) = prism(self.eye, ray, &ring, b.height_metres)
                && t < best
            {
                best = t;
                selected = Some(Selection::Building(i));
            }
        }
        selected
    }
    pub fn outline(&self, ui: &Ui, city: &ModernCity, item: Selection) {
        let paint = ui.painter_at(self.rect);
        let line = |mut a: Vec3, mut b: Vec3| {
            let da = (a - self.eye).dot(self.forward);
            let db = (b - self.eye).dot(self.forward);
            if da < 0.1 && db < 0.1 {
                return;
            }
            if da < 0.1 {
                a = a.lerp(b, (0.1 - da) / (db - da))
            }
            if db < 0.1 {
                b = b.lerp(a, (0.1 - db) / (da - db))
            }
            let points = [self.screen(a), self.screen(b)];
            paint.line_segment(points, Stroke::new(4., C::from_black_alpha(100)));
            paint.line_segment(points, Stroke::new(1.8, GREEN));
        };
        match item {
            Selection::Building(i) => {
                let b = &city.buildings[i];
                let h = b.height_metres;
                for j in 0..b.footprint.len() {
                    let a = local(city, b.footprint[j]);
                    let b = local(city, b.footprint[(j + 1) % b.footprint.len()]);
                    for y in [0., h] {
                        line(Vec3::from_plan(a, y), Vec3::from_plan(b, y))
                    }
                    line(Vec3::from_plan(a, 0.), Vec3::from_plan(a, h));
                }
            }
            Selection::Road(i) => {
                let road = &city.hd_roads[i];
                for s in road.centreline.windows(2) {
                    let (a, b) = (local(city, s[0]), local(city, s[1]));
                    let n = (b - a).normalize().left_normal() * (0.5 * road.width_metres);
                    for offset in [n, -n] {
                        line(
                            Vec3::from_plan(a + offset, 0.18),
                            Vec3::from_plan(b + offset, 0.18),
                        )
                    }
                }
            }
        }
    }
}
pub fn editable(r: &urban::HdRoad) -> bool {
    !r.oneway && !r.bridge && r.layer == 0 && r.class != Class::Expressway
}

fn prism(eye: Vec3, ray: Vec3, ring: &[Vec2], h: f32) -> Option<f32> {
    let o = Vec2::new(eye.x, eye.z);
    let d = Vec2::new(ray.x, ray.z);
    let mut best = f32::INFINITY;
    if ray.y < -0.00001 {
        let t = (h - eye.y) / ray.y;
        if t > 0.1 && point_in_ring(o + d * t, ring) {
            best = t
        }
    }
    for i in 0..ring.len() {
        let a = ring[i];
        let edge = ring[(i + 1) % ring.len()] - a;
        let det = d.cross(edge);
        if det.abs() < 0.00001 {
            continue;
        }
        let t = (a - o).cross(edge) / det;
        let u = (a - o).cross(d) / det;
        if t > 0.1
            && t < best
            && (0.0..=1.).contains(&u)
            && (0.0..=h).contains(&(eye.y + t * ray.y))
        {
            best = t
        }
    }
    best.is_finite().then_some(best)
}

#[test]
fn pick_roof_and_wall_from_different_heights() {
    let ring = [[1., -1.], [3., -1.], [3., 1.], [1., 1.]].map(|[x, y]| Vec2::new(x, y));
    assert_eq!(
        prism(Vec3::new(0., 2., 0.), Vec3::new(1., 0., 0.), &ring, 3.),
        Some(1.)
    );
    assert_eq!(
        prism(Vec3::new(2., 7., 0.), Vec3::new(0., -1., 0.), &ring, 3.),
        Some(4.)
    );
    assert!(prism(Vec3::new(0., 4., 0.), Vec3::new(1., 0., 0.), &ring, 3.).is_none());
}
