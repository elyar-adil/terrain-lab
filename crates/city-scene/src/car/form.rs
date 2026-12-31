//! What a design is, and the form it is lofted from.
//!
//! A design (`design.rs` draws them without end) is a profile, a glasshouse
//! and a kit of parts: which lamps, which wheels, which mirrors. The form
//! turns the profile into the lines a car is drawn with (shoulder, sill, roof) as functions of the station along it, and
//! into the rings of the one skin everything else is cut from.
use crate::math::Vec3;

use super::lamps::{Extra, Grille, HeadStyle, TailStyle, Wing};
use super::wheels::{Rim, Tyre};

pub(super) struct Spec {
    /// Top of the body from the tail to the nose: `(x, height)`.
    pub top: Vec<(f32, f32)>,
    /// The glasshouse: `x` of the rear glass's foot and head, the windscreen's head and foot.
    pub cabin: [f32; 4],
    pub roof: f32,
    pub width: f32,
    pub sill: f32,
    pub wheelbase: f32,
    /// Optional measured front/rear axle track, in metres (not body width).
    pub measured_tracks: Option<[f32; 2]>,
    pub wheel_r: f32,
    /// Rows of seats.
    pub rows: usize,
    pub roof_rails: bool,
    /// A boot lid behind the rear glass (a saloon), or a tailgate.
    pub boot: bool,
    /// Unpainted cladding round the arches and along the sills.
    pub cladding: bool,
    /// A glass roof panel.
    pub glass_roof: bool,
    /// Bright window surrounds, or black ones.
    pub bright_trim: bool,
    /// Battery electric: no grille to speak of, no exhaust, flush handles, a green plate.
    pub electric: bool,
    pub exhausts: usize,
    pub head: Wing,
    pub head_style: HeadStyle,
    /// A light bar joining the headlamps: `(height above the face's top, depth)`.
    pub head_bar: Option<(f32, f32)>,
    /// What the headlamp is besides its wing: a hook, a second tier.
    pub head_extra: Extra,
    /// Tail lamps drawn as a C.
    pub tail_notch: bool,
    pub tail: Wing,
    pub tail_style: TailStyle,
    pub tail_bar: Option<(f32, f32)>,
    pub grille: Option<Grille>,
    pub intake: Grille,
    pub tyre: Tyre,
    pub rim: Rim,
    pub mirror: Mirror,
    /// Fog lamps in the corners of the front bumper.
    pub fog: bool,
    /// How far the nose and the tail stand beyond the lofted body.
    pub face: (f32, f32),
    /// Two doors a side, or one.
    pub four_doors: bool,
    /// The rear door hinged at its back edge, so the handles meet.
    pub coach: bool,
    /// The rear door on a rail.
    pub sliding: bool,
    /// No pillar between the doors' glass.
    pub pillarless: bool,
    /// The pillars blacked out, so the glass reads as one band.
    pub wrapped: bool,
    /// The roof and pillars black over the body's colour.
    pub black_roof: bool,
    pub style: Style,
}

/// The hand that drew the body: what makes two cars of one kind and one size
/// different cars. Every number is a freedom of the form, not a part.
#[derive(Clone, Copy)]
pub(super) struct Style {
    /// How far the roof stands in from the body's side: an upright cabin, or
    /// one that leans in.
    pub tumble: f32,
    /// How far the body side leans in at the shoulder.
    pub shoulder: f32,
    /// How far the flank swells over each wheel, and is drawn in between them.
    pub hip: f32,
    pub waist: f32,
    /// How much the roof arches, and where along it the arch peaks (0 over
    /// the middle, positive toward the screen).
    pub crown: f32,
    pub peak: f32,
    /// How the screens run out into the roof: near 1 bowed, higher straight
    /// to an edge.
    pub bow: f32,
    /// How much the body draws in toward the nose and the tail, in plan.
    pub taper: (f32, f32),
    /// The crease along the shoulder: how far under the belt, how much it
    /// rises toward the tail, and how sharp. And the hollow in the doors.
    pub crease_drop: f32,
    pub wedge: f32,
    pub crease: f32,
    pub hollow: f32,
    /// How much the waist line rises from the front wheel to the rear.
    pub waist_rise: f32,
    /// The edge along the sill: its height as relief, and its rise rearward.
    pub skirt: f32,
    pub skirt_rise: f32,
    /// The creases down the bonnet.
    pub bonnet: f32,
    /// How far the middle of the bonnet and the boot stands above their edges.
    pub deck_crown: f32,
    /// How far the body's side bows out between the sill and the shoulder.
    pub barrel: f32,
    /// How far the wings stand out round the wheel arches.
    pub flare: f32,
    /// The arches' shape: 2 a circle, higher squared off.
    pub arch_square: f32,
    /// The height of a lip along the tail's top edge, if it has one.
    pub spoiler: f32,
    pub nose: Face,
    pub tail: Face,
}

/// The shape of an end of the car.
#[derive(Clone, Copy)]
pub(super) struct Face {
    /// How far it sweeps back to its corners in plan.
    pub sweep: f32,
    /// How far the chin tucks under, and the panel over the bumper leans away.
    pub chin: f32,
    pub lean: f32,
    /// How proud the bumper stands.
    pub proud: f32,
    /// How round the edge is: near 1.5 soft, above 2.5 square-shouldered.
    pub square: f32,
    /// How the bonnet or the deck runs into it: near 1.2 in one long curve,
    /// above 2 over an edge.
    pub flow: f32,
}

/// A door mirror: its glass's width and height, and how it is carried.
#[derive(Clone, Copy)]
pub(super) struct Mirror {
    pub wide: f32,
    pub high: f32,
    /// On the sail at the front corner of the side glass, or on the door skin.
    pub on_sail: bool,
    /// Painted, or left black.
    pub painted: bool,
    /// A turn repeater in the housing (otherwise it is on the wing).
    pub repeater: bool,
}

/// A line through control points as a designer's sweep would draw it: a cubic
/// B-spline, which is fair (its curvature has no jumps) where a curve made to
/// pass through every point is lumpy. It starts and ends on the first and last
/// points and is drawn toward the ones between.
fn faired(points: &[(f32, f32)], per: usize) -> Vec<(f32, f32)> {
    let mut control = vec![points[0]; 2];
    control.extend_from_slice(points);
    control.extend_from_slice(&[points[points.len() - 1]; 2]);
    let mut out = Vec::new();
    for w in control.windows(4) {
        for step in 0..per {
            let t = step as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            let b = [
                (1.0 - 3.0 * t + 3.0 * t2 - t3) / 6.0,
                (4.0 - 6.0 * t2 + 3.0 * t3) / 6.0,
                (1.0 + 3.0 * t + 3.0 * t2 - 3.0 * t3) / 6.0,
                t3 / 6.0,
            ];
            out.push((
                (0..4).map(|k| w[k].0 * b[k]).sum(),
                (0..4).map(|k| w[k].1 * b[k]).sum(),
            ));
        }
    }
    out.push(points[points.len() - 1]);
    out
}

pub(super) fn sample_line(line: &[(f32, f32)], x: f32) -> f32 {
    if x <= line[0].0 {
        return line[0].1;
    }
    for w in line.windows(2) {
        if x <= w[1].0 {
            let t = (x - w[0].0) / (w[1].0 - w[0].0).max(1.0e-5);
            return w[0].1 + (w[1].1 - w[0].1) * t;
        }
    }
    line[line.len() - 1].1
}

/// How many quads each stretch of the half-section gets, from the middle of the
/// floor round to the middle of the roof. The count is the same at every
/// station, so a feature of the section (the shoulder, the foot of the glass) is
/// a line of the mesh from one end of the car to the other.
pub(super) const STRETCHES: [usize; 10] = [2, 2, 4, 5, 5, 4, 3, 7, 4, 6];
pub(super) const SIDE_GLASS: usize = 7;
pub(super) const ROOF_RAIL: usize = 8;
pub(super) const ROOF: usize = 9;

/// Where the doors, the bonnet and the boot shut.
pub(super) struct Lines {
    pub front_door: f32,
    pub b_pillar: f32,
    pub rear_door: f32,
    pub boot: f32,
}

pub(super) fn lines_of(spec: &Spec) -> Lines {
    let [rear_foot, rear_head, front_head, front_foot] = spec.cabin;
    let arch = spec.wheel_r + ARCH_GAP;
    let axle = spec.wheelbase * 0.5;
    let front_door = (front_foot - 0.08).min(axle - arch - 0.050);
    // A rear door wraps over the arch at belt height and pinches in at the
    // sill. Referencing the roof header here made a steep C pillar move
    // the handle and door cut forward by as much as half a metre.
    let rear_door = -axle + if spec.sliding { arch + 0.035 } else { 0.055 };
    let b_pillar = if spec.four_doors {
        let share = if spec.sliding { 0.50 } else { 0.472 };
        rear_door + (front_door - rear_door) * share
    } else {
        (rear_head + front_head) * 0.5 - 0.12
    };
    Lines {
        front_door,
        b_pillar,
        rear_door,
        boot: rear_foot - 0.07,
    }
}

/// The gap between a tyre and its arch.
pub(super) const ARCH_GAP: f32 = 0.042;
/// The rings a face is closed with, and how far it stands beyond the last section.
const FACE_RINGS: usize = 18;
/// Where the corner of the car is taken to be, back from its end, when a lamp
/// drawn on the face is carried round onto the wing.
const CORNER_M: f32 = 0.03;

/// The lines a car is drawn with, as functions of the station along it.
pub(super) struct Form<'a> {
    pub spec: &'a Spec,
    belt: Vec<(f32, f32)>,
    roofline: Vec<(f32, f32)>,
    pub tail: f32,
    pub nose: f32,
    /// The lines below, tabulated every few millimetres: the fields that cut
    /// the shell ask for them millions of times.
    table: Vec<[f32; 7]>,
}

/// The spacing of a form's table, and how far it runs past the ends.
const TABLE_STEP_M: f32 = 0.004;
const TABLE_MARGIN_M: f32 = 0.3;

impl<'a> Form<'a> {
    pub fn new(spec: &'a Spec) -> Self {
        let belt = faired(&spec.top, 10);
        let (tail, nose) = (belt[0].0, belt[belt.len() - 1].0);
        let mut form = Self {
            spec,
            belt,
            roofline: Vec::new(),
            tail,
            nose,
            table: Vec::new(),
        };
        // The roof line's control points: the screens' feet on the deck, a
        // point part-way up each screen to keep it a screen, their heads, and
        // the roof's peak between them.
        let [rear_foot, rear_head, front_head, front_foot] = spec.cabin;
        let deck = |x: f32| form.belt_exact(x) + 0.012 + form.deck_crown(x);
        let style = &spec.style;
        let peak = (rear_head + front_head) * 0.5 + (front_head - rear_head) * 0.5 * style.peak;
        let (rear, front) = (deck(rear_foot), deck(front_foot));
        // Keep a distinct header over each screen. A saloon sweeps down
        // toward its boot while a sliding-door van needs full rear headroom.
        let head = spec.roof - style.crown * 0.30;
        let back = spec.roof - style.crown * if spec.boot { 0.55 } else { 0.18 };
        // How far up a screen its guiding point stands: low, and the screen
        // bows into the roof; high, and it runs straight to an edge.
        let screen = 0.38 + 0.16 * (style.bow - 1.25);
        let part =
            |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        form.roofline = faired(
            &[
                (rear_foot, rear),
                part((rear_foot, rear), (rear_head, back), screen),
                // Each head is set a little high, by as much as the curve
                // falls short of it: the roof is at its height there, and
                // turns into the screen over a radius, not at a corner.
                (rear_head, back + (back - rear) * (1.0 - screen) * 0.095),
                (peak, spec.roof + style.crown * 0.32),
                (front_head, head + (head - front) * (1.0 - screen) * 0.12),
                part((front_foot, front), (front_head, head), screen),
                (front_foot, front),
            ],
            12,
        );
        let count = ((nose - tail + 2.0 * TABLE_MARGIN_M) / TABLE_STEP_M).ceil() as usize + 2;
        form.table = (0..count)
            .map(|k| {
                let x = tail - TABLE_MARGIN_M + k as f32 * TABLE_STEP_M;
                let c = form.controls(x);
                [
                    form.belt_exact(x),
                    form.floor_exact(x),
                    form.half_width_exact(x),
                    form.top_exact(x),
                    c[7].1,
                    c[8].0,
                    c[8].1,
                ]
            })
            .collect();
        form
    }
    fn look(&self, x: f32, which: usize) -> f32 {
        let at = ((x - self.tail + TABLE_MARGIN_M) / TABLE_STEP_M)
            .clamp(0.0, (self.table.len() - 2) as f32);
        let k = at as usize;
        let t = at - k as f32;
        self.table[k][which] + (self.table[k + 1][which] - self.table[k][which]) * t
    }
    pub fn belt(&self, x: f32) -> f32 {
        self.look(x, 0)
    }
    pub fn floor(&self, x: f32) -> f32 {
        self.look(x, 1)
    }
    pub fn half_width(&self, x: f32) -> f32 {
        self.look(x, 2)
    }
    pub fn top(&self, x: f32) -> f32 {
        self.look(x, 3)
    }
    /// The side glass at a station: the height of its foot, and its head as `(z, y)`.
    pub fn glass(&self, x: f32) -> (f32, (f32, f32)) {
        (self.look(x, 4), (self.look(x, 5), self.look(x, 6)))
    }
    /// Distance to the nearer end.
    fn to_end(&self, x: f32) -> f32 {
        (x - self.tail).min(self.nose - x).max(0.0)
    }
    /// The shoulder: the top of the body side, which is also the bonnet's and the boot's edge.
    fn belt_exact(&self, x: f32) -> f32 {
        sample_line(&self.belt, x.clamp(self.tail + 0.04, self.nose - 0.04))
    }
    fn floor_exact(&self, x: f32) -> f32 {
        // The underside rises a little toward each end, to clear a ramp.
        self.spec.sill + 0.03 * (1.0 - (self.to_end(x) / 0.6).min(1.0)).powi(2)
    }
    /// Half the width at the widest of the section: full between the wheels,
    /// rounding in to the corners at both ends.
    fn half_width_exact(&self, x: f32) -> f32 {
        // The nose draws in over a short length; the tail over a longer,
        // gentler one, as the air wants it.
        let front = 1.0 - ((self.nose - x).max(0.0) / 0.9).min(1.0);
        let rear = 1.0 - ((x - self.tail).max(0.0) / 1.2).min(1.0);
        let (nose, tail) = self.spec.style.taper;
        // Carry the wing almost straight past the tyre. The bumper itself
        // supplies the final corner radius, especially on a square tailgate.
        let tail_draw = if self.spec.boot { 0.69 } else { 0.45 };
        self.spec.width
            * 0.5
            * (1.0 - nose * 0.72 * front.powf(2.8) - tail * tail_draw * rear.powf(2.8))
    }
    /// How far the flank swells here over a wheel: all of it at an axle, nothing
    /// between them.
    pub fn hip(&self, x: f32) -> f32 {
        let reach = (self.spec.wheel_r + ARCH_GAP) * 1.15;
        let half_base = self.spec.wheelbase * 0.5;
        let near = (x.abs() - half_base).abs() / reach;
        self.spec.style.hip * (-near * near).exp()
    }
    /// How much of a cabin stands on the body here: 0 over the bonnet and the
    /// boot, 1 under the roof, between along the raked glass. It is read off
    /// the roof line, which is one fair curve from the foot of one screen
    /// over the roof to the foot of the other: a car's roof has no corners.
    pub fn cabin(&self, x: f32) -> f32 {
        let [rear_foot, _, _, front_foot] = self.spec.cabin;
        if x <= rear_foot || x >= front_foot {
            return 0.0;
        }
        let deck = self.belt_exact(x) + 0.012 + self.deck_crown(x);
        let line = sample_line(&self.roofline, x);
        ((line - deck) / (self.spec.roof - deck).max(0.05)).clamp(0.0, 1.0)
    }
    /// The top of the car: the deck, or the roof line over the cabin.
    fn top_exact(&self, x: f32) -> f32 {
        let deck = self.belt_exact(x) + 0.012 + self.deck_crown(x);
        let [rear_foot, _, _, front_foot] = self.spec.cabin;
        if x <= rear_foot || x >= front_foot {
            return deck;
        }
        deck.max(sample_line(&self.roofline, x))
    }
    /// How far the middle of the bonnet (or the boot) stands above its edges.
    fn deck_crown(&self, x: f32) -> f32 {
        let fade = (self.to_end(x) / 0.35).min(1.0);
        self.spec.style.deck_crown * (0.75 + 0.25 * fade)
    }
    /// The distance of a point of the flank from an axle, measured the way
    /// this design's wheel arches are drawn: round, or squared off.
    pub fn to_axle(&self, x: f32, y: f32, axle: f32) -> f32 {
        let n = self.spec.style.arch_square;
        let (dx, dy) = ((x - axle).abs(), (y - self.spec.wheel_r).abs());
        (dx.powf(n) + dy.powf(n)).powf(1.0 / n)
    }
    /// The section's control points at a station, as `(z, y)` from the middle
    /// of the floor, up the side and over to the middle of the roof.
    fn controls(&self, x: f32) -> [(f32, f32); 11] {
        let (floor, belt, top, wide, g) = (
            self.floor_exact(x),
            self.belt_exact(x),
            self.top_exact(x),
            self.half_width_exact(x),
            self.cabin(x),
        );
        let style = &self.spec.style;
        let deck = belt + 0.012;
        let roof_half = self.spec.width * 0.5 - style.tumble * 0.82;
        let lerp = |a: f32, b: f32| a + (b - a) * g;
        // The body is not a slab. Its side is a barrel: widest a little above
        // its middle, leaning in to the shoulder above and under to the sill
        // below. It swells further over each wheel and is drawn in between
        // them, most of all along the sill.
        let hip = self.hip(x);
        let waist = style.waist * (1.0 - hip / style.hip.max(1.0e-3));
        let high = belt - floor;
        let barrel = style.barrel;
        // Over the cabin the section goes up the glass to the roof; over the
        // bonnet and the boot it turns in at the shoulder and rises to the
        // crown along the middle of the car.
        let crown = top - deck;
        let rise = (crown - self.deck_crown(x)).max(0.);
        let shoulder = wide - style.shoulder * 0.66 - barrel * 0.30;
        // The top of the section is the same four points whatever stands on
        // the body here. Over the bonnet and the boot they lie on one arc
        // across the car. Under the cabin the first is the foot of the side
        // glass, the second its head and the third the roof's rail; and the
        // head starts out beside the foot, nearly as wide as the body, and
        // leans in as it rises: a pillar grows from the corner of the bonnet
        // up and in to the roof, never the other way.
        // In plan the roof is not a rectangle: widest between the doors and
        // drawn in toward both screens, with round corners.
        let [rear_foot, _, _, front_foot] = self.spec.cabin;
        let along = ((x - rear_foot) / (front_foot - rear_foot).max(0.1)).clamp(0.0, 1.0);
        let drawn = 0.047 * (2.0 * along - 0.95).abs().powf(2.2);
        let roof_z = (roof_half - drawn).min(shoulder - 0.086);
        let head_z = lerp(shoulder - 0.082, roof_z);
        // The rail is a generous radius between the glass and the roof.
        let rail_z = head_z - lerp(0.20, 0.13);
        let on_arc = |z: f32| 1.0 - (z / (shoulder - 0.06)).clamp(0.0, 1.0).powi(2);
        [
            (0.0, floor),
            (wide - 0.14 - waist, floor),
            (wide - 0.035 - waist * 0.85 - barrel * 0.60, floor + 0.070),
            (
                wide - barrel * 0.45 + hip * 0.6 - waist * 0.6,
                floor + high * 0.30,
            ),
            (wide + hip, floor + high * 0.56),
            (wide - barrel * 0.16 + hip * 0.5, belt - high * 0.16),
            (shoulder, belt - 0.004),
            (shoulder - lerp(0.052, 0.033), deck + lerp(0.0, 0.010)),
            (
                head_z,
                deck + self.deck_crown(x) * on_arc(head_z) + 0.89 * rise,
            ),
            (
                rail_z,
                deck + self.deck_crown(x) * on_arc(rail_z) + 0.995 * rise + 0.015 * g,
            ),
            (0.0, lerp(top, top + 0.022)),
        ]
    }
    /// The half-section at a station, as `(z, y)` from the middle of the floor,
    /// up the side and over to the middle of the roof.
    fn half_section(&self, x: f32, detail: usize) -> Vec<(f32, f32)> {
        let control = self.controls(x);
        let at = |i: isize| {
            // Continue the spline across the centre using the mirrored
            // rail. A repeated endpoint leaves a cusp in the highlight.
            if i == control.len() as isize {
                let (z, y) = control[control.len() - 2];
                (-z, y)
            } else {
                control[i.max(0) as usize]
            }
        };
        let mut out = Vec::new();
        for (stretch, quads) in STRETCHES.iter().enumerate() {
            let quads = (quads / detail).max(1);
            let i = stretch as isize;
            let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            // A pillar can be 40 cm tall beside a 12 mm glass seal.
            // Space the knots by chord length so that the long span cannot
            // bend the short one back over itself at the waist or roof rail.
            let distance = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1).max(0.0001);
            let (l, m, r) = (distance(p0, p1), distance(p1, p2), distance(p2, p3));
            for step in 0..quads {
                let t = step as f32 / quads as f32;
                let (t2, t3) = (t * t, t * t * t);
                let spline = |a: f32, b: f32, c: f32, d: f32| {
                    let left = ((b - a) * (m / l) * m + (c - b) * l) / (l + m);
                    let right = ((c - b) * r + (d - c) * (m / r) * m) / (m + r);
                    b + (c - b) * (3. * t2 - 2. * t3)
                        + left * (t - 2. * t2 + t3)
                        + right * (t3 - t2)
                };
                // Mostly the curve, held a little toward the chord: panels are
                // fair, but the shoulder and the glass foot stay edges.
                let chord = |b: f32, c: f32| b + (c - b) * t;
                let blend = 0.92;
                out.push((
                    chord(p1.0, p2.0) * (1.0 - blend) + spline(p0.0, p1.0, p2.0, p3.0) * blend,
                    chord(p1.1, p2.1) * (1.0 - blend) + spline(p0.1, p1.1, p2.1, p3.1) * blend,
                ));
            }
        }
        out.push(control[control.len() - 1]);
        out
    }

    /// The height of the top of the face at an end: what lamps and grilles are
    /// measured down from.
    pub fn face_top(&self, front: bool) -> f32 {
        self.belt(if front { self.nose } else { self.tail })
    }
    pub fn boot_sill(&self) -> f32 {
        if self.spec.boot {
            (self.face_top(false) - 0.385).max(self.floor(self.tail) + 0.247)
        } else {
            self.floor(self.tail) + 0.31
        }
    }
    /// The centre of the pressing in the boot lid or tailgate. The mount,
    /// plate and surrounding metal all use the same height.
    pub fn rear_plate_y(&self) -> f32 {
        let lamp_low = self.face_top(false) + self.spec.tail.y.0 - self.spec.tail.h.0 * 0.5;
        if self.spec.boot {
            self.boot_sill() + 0.155
        } else if self.spec.tail_style == TailStyle::Stack {
            self.face_top(false) - 0.30
        } else {
            (lamp_low - 0.115).max(self.floor(self.tail) + 0.30)
        }
    }
    /// Wrap the deck shut line into the tail lamps and around the narrow
    /// number plate panel. The livery and brightwork follow this same press.
    pub fn lid_half(&self, p: Vec3) -> f32 {
        let outer = self.half_width(p.x.max(self.tail + 0.25));
        if !self.spec.boot {
            return outer - 0.07;
        }
        let upper = ((p.y - self.face_top(false) + 0.195) / 0.22).clamp(0.0, 1.0);
        let inner = self.face_half(false)
            * (0.535 + 0.095 * ((p.y - self.boot_sill()) / 0.21).clamp(0., 1.));
        inner + (outer - 0.126 - inner) * upper * upper * (3.0 - 2.0 * upper)
    }
    /// Half the width of the car at an end's corners.
    pub fn face_half(&self, front: bool) -> f32 {
        self.half_width(if front {
            self.nose - CORNER_M
        } else {
            self.tail + CORNER_M
        })
    }
    /// The station on the wing that lies `wrap` round the corner from an end.
    pub fn wing_x(&self, front: bool, wrap: f32) -> f32 {
        let want = self.face_half(front) + wrap;
        let toward = if front { 1.0 } else { -1.0 };
        let end = if front { self.nose } else { self.tail };
        let (mut near, mut far) = (0.0_f32, 1.6_f32);
        for _ in 0..24 {
            let mid = (near + far) * 0.5;
            let x = end - toward * mid;
            let (s, _) = self.unwrap(front, Vec3::new(x, 0.0, self.half_width(x)));
            if s < want {
                near = mid;
            } else {
                far = mid;
            }
        }
        end - toward * (near + far) * 0.5
    }
    /// A point of an end of the car on that end's drawing: `(s, y)`, with `s`
    /// measured from the centre line out across the face and on round the
    /// corner along the wing. This is how a lamp is drawn once, in elevation,
    /// and wraps the corner it sits on.
    pub fn unwrap(&self, front: bool, p: Vec3) -> (f32, f32) {
        let back = if front {
            self.nose - CORNER_M - p.x
        } else {
            p.x - (self.tail + CORNER_M)
        };
        let k = 0.03_f32;
        let soft = 0.5 * (back + (back * back + k * k).sqrt());
        (p.z.abs() + soft, p.y)
    }
}

/// Stations from the tail to the nose: close enough everywhere for the cuts
/// that will be made, closer where the profile turns down into the ends, and
/// with one exactly on each of `lines`.
pub(super) fn stations(form: &Form, step: f32, lines: &[f32]) -> Vec<f32> {
    let mut marks = vec![form.tail, form.nose];
    marks.extend(lines.iter().filter(|x| **x > form.tail && **x < form.nose));
    marks.sort_by(|a, b| a.total_cmp(b));
    marks.dedup_by(|a, b| (*a - *b).abs() < 5.0e-3);
    let mut xs = Vec::new();
    for w in marks.windows(2) {
        let count = ((w[1] - w[0]) / step).ceil().max(1.0) as usize;
        for k in 0..count {
            xs.push(w[0] + (w[1] - w[0]) * k as f32 / count as f32);
        }
    }
    xs.push(form.nose);
    // Halve any step over which the shoulder or the roof moves far.
    let mut fine = Vec::with_capacity(xs.len() * 2);
    for w in xs.windows(2) {
        let moved = (form.belt(w[1]) - form.belt(w[0]))
            .abs()
            .max((form.top(w[1]) - form.top(w[0])).abs())
            .max((form.half_width(w[1]) - form.half_width(w[0])).abs() * 2.0);
        let parts = ((moved / (step * 0.45)).ceil() as usize).clamp(1, 12);
        for k in 0..parts {
            fine.push(w[0] + (w[1] - w[0]) * k as f32 / parts as f32);
        }
    }
    fine.push(form.nose);
    fine
}

/// One skin for the whole car: body, pillars and roof.
pub(super) struct Shell {
    pub rings: Vec<Vec<Vec3>>,
    pub xs: Vec<f32>,
    /// Quads in half a ring.
    half: usize,
    /// The stretch each quad of the half-ring belongs to, and its place within it.
    stretch: Vec<(usize, usize)>,
}

impl Shell {
    pub fn new(form: &Form, xs: Vec<f32>, detail: usize) -> Self {
        let mut stretch = Vec::new();
        for (index, quads) in STRETCHES.iter().enumerate() {
            for place in 0..(quads / detail).max(1) {
                stretch.push((index, place));
            }
        }
        let half = stretch.len();
        let rings = xs
            .iter()
            .map(|x| {
                let section = form.half_section(*x, detail);
                let mut ring: Vec<Vec3> =
                    section.iter().map(|(z, y)| Vec3::new(*x, *y, *z)).collect();
                for k in (1..half).rev() {
                    ring.push(Vec3::new(*x, section[k].1, -section[k].0));
                }
                ring
            })
            .collect();
        Self {
            rings,
            xs,
            half,
            stretch,
        }
    }
    /// The stretch of the quad starting at ring point `k`, and its place in it.
    pub fn quad(&self, k: usize) -> (usize, usize) {
        if k < self.half {
            self.stretch[k]
        } else {
            self.stretch[2 * self.half - 1 - k]
        }
    }
    pub fn mid_x(&self, i: usize) -> f32 {
        (self.xs[i] + self.xs[i + 1]) * 0.5
    }
    /// How many rings close each end.
    pub fn face_rings(&self) -> usize {
        FACE_RINGS
    }
    /// Closed at both ends by a face: rings drawing in to a point, turning the
    /// corner tightly and then nearly flat across, as a bumper is.
    pub fn closed(&self, form: &Form) -> Vec<Vec<Vec3>> {
        let face = |ring: &Vec<Vec3>, toward: f32| -> Vec<Vec<Vec3>> {
            let x = ring[0].x;
            let (floor, belt) = (form.floor(x), form.belt(x));
            let mid = (floor + belt) * 0.5;
            let half = form.half_width(x);
            // The body arrives at its end still moving: the bonnet falling,
            // the flanks drawing in. The end carries both on, so the bonnet
            // runs into the nose and the wing round the corner without a
            // break in either line.
            let back = x - toward * 0.10;
            // At a hatch the glass can begin within 10 cm of the last
            // station. Continuing its slope here folds the tailgate over.
            let fall = ((form.belt(back) - belt) / 0.10).clamp(-0.04, 0.18);
            let draw = (form.half_width(back) - form.half_width(x)) / 0.10;
            (1..=FACE_RINGS)
                .map(|j| {
                    let angle = j as f32 / FACE_RINGS as f32 * std::f32::consts::FRAC_PI_2;
                    let scale = if j == FACE_RINGS { 0.0 } else { angle.cos() };
                    let shape_of = if toward > 0.0 {
                        form.spec.style.nose
                    } else {
                        form.spec.style.tail
                    };
                    ring.iter()
                        .map(|p| {
                            // How an end turns over depends on which edge of
                            // it this is. The bonnet (or the boot, or the
                            // roof) flows into it over a long radius; the
                            // corners turn as the design's style has them;
                            // the chin is a hard edge.
                            let (y, z) = (mid + (p.y - mid) * scale, p.z * scale);
                            // The bonnet has a crown. Measuring its upper radius
                            // from the shoulder flattened the top few cm into a
                            // vertical lip and folded the reflection back on itself.
                            let deck = form.top(x);
                            let v = ((y - floor) / (deck - floor)).clamp(0.0, 1.0);
                            let ease = |t: f32| {
                                let t = t.clamp(0.0, 1.0);
                                t * t * (3.0 - 2.0 * t)
                            };
                            let across = (z / half).abs().min(1.0);
                            let depth = if toward > 0.0 {
                                form.spec.face.0
                            } else {
                                form.spec.face.1
                            };
                            // An end is drawn as two profiles multiplied: one
                            // across the car (how it sweeps back and turns
                            // its corners in plan) and one up it (the chin
                            // tucked under, the bumper proud at about a third
                            // of its height, the panel above leaning away to
                            // the bonnet's edge, which it meets in a curve).
                            // A product of two fair curves has no line in it
                            // from a corner to the middle, as a face shrunk
                            // ring by ring toward a point has.
                            let turn =
                                |t: f32, n: f32| (1.0 - t.clamp(0.0, 1.0).powf(n)).powf(1.0 / n);
                            let front = toward > 0.0;
                            let plan =
                                turn(across, shape_of.square + if front { 0.9 } else { 1.8 })
                                    * (1.0 - shape_of.sweep * across.powi(2) * 0.23);
                            let bumper = 0.34;
                            let up = ((v - bumper) / (1.0 - bumper)).max(0.0);
                            let rise = if v >= bumper {
                                turn(up, shape_of.flow + if front { 0.8 } else { 2.1 })
                                    * (1.0 - shape_of.lean * ease(up) * 0.34)
                            } else {
                                turn((bumper - v) / bumper, 3.2)
                                    * (1.0 - shape_of.chin * ease((bumper - v) / bumper) * 0.5)
                            };
                            // Only at its very rim does the face answer to the
                            // rim itself, to leave the body's own section
                            // exactly as it finds it.
                            let rim = turn(scale, 6.0);
                            let reach = depth * (1.0 + shape_of.proud) * plan * rise * rim;
                            Vec3::new(
                                x + toward * reach,
                                y - fall * reach * v * v,
                                z * (1.0 - draw * reach * across / half.max(0.1)),
                            )
                        })
                        .collect()
                })
                .collect()
        };
        let mut out: Vec<Vec<Vec3>> = face(&self.rings[0], -1.0).into_iter().rev().collect();
        out.extend(self.rings.iter().cloned());
        out.extend(face(&self.rings[self.rings.len() - 1], 1.0));
        out
    }
}
