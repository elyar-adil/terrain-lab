//! Opt-in measured-envelope vehicle research fixture; never selected by traffic.
//! Only catalogue dimensions are measured in metres. Other profile controls
//! are initial hypotheses from three visible photographs, not verified CAD.
use super::{
    build_design,
    form::{Face, Mirror, Spec, Style},
    lamps::{Extra, Grille, GrilleKind, HeadStyle, TailStyle, Wing},
    wheels::{Rim, RimStyle, Tread, Tyre},
};
use crate::mesh::MeshBuilder;

/// Independently measured body envelope; all dimensions in metres.
#[derive(Copy, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Envelope {
    pub length: f32,
    pub width: f32,
    pub height: f32,
    pub wheelbase: f32,
    pub front_track: f32,
    pub rear_track: f32,
    pub ground_clearance: f32,
}

/// Longitudinal stations in axle-centred metres; source-visible profile
/// hypothesis. Rear overhang is not independently measured in these views.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct VisibleProfile {
    pub front_overhang: f32,
    pub roof_breaks: [f32; 4],
    /// Rear deck, belt/cowl and bonnet edge heights.
    pub belt_heights: [f32; 5],
    pub tyre_width: f32,
    pub rim_radius: f32,
    pub wheel_radius: f32,
}
pub fn initial_visible_profile(e: Envelope) -> VisibleProfile {
    let half = e.wheelbase * 0.5;
    VisibleProfile {
        front_overhang: (e.length - e.wheelbase) * 0.48,
        // Four visible screen breakpoints, provisional relative to axle.
        roof_breaks: [-half - 0.10, -half + 0.57, half - 0.85, half - 0.27],
        belt_heights: [0.87, 0.96, 0.93, 0.87, 0.70],
        tyre_width: 0.205,
        rim_radius: 0.2032,
        wheel_radius: 0.316,
    }
}

fn spec(e: Envelope, p: &VisibleProfile) -> Spec {
    let front = Face {
        sweep: 0.19,
        chin: 0.09,
        lean: 0.06,
        proud: 0.05,
        square: 2.10,
        flow: 1.65,
    };
    let back = Face {
        sweep: 0.15,
        chin: 0.10,
        lean: 0.055,
        proud: 0.04,
        square: 2.65,
        flow: 1.95,
    };
    let face = (0.235, 0.195);
    let nose = e.wheelbase * 0.5 + p.front_overhang - face.0 * (1.0 + front.proud);
    let tail = nose + face.0 * (1.0 + front.proud) - e.length + face.1 * (1.0 + back.proud);
    let axle = e.wheelbase * 0.5;
    let [h0, h1, h2, h3, h4] = p.belt_heights;
    Spec {
        top: vec![
            (tail, h0),
            (-axle - 0.20, h1),
            (-axle + 0.12, h1),
            (-0.3, h2),
            (0.62, h2),
            (axle - 0.11, h3),
            (nose, h4),
        ],
        cabin: p.roof_breaks,
        // roof rail/centre skin lies above this parameter; check rendered bounds.
        roof: e.height - 0.026,
        width: e.width - 0.012,
        sill: e.ground_clearance,
        wheelbase: e.wheelbase,
        measured_tracks: Some([e.front_track, e.rear_track]),
        wheel_r: p.wheel_radius,
        rows: 2,
        roof_rails: false,
        boot: true,
        cladding: false,
        glass_roof: false,
        bright_trim: false,
        electric: false,
        exhausts: 2,
        // Narrow outer-swept headlight and broad tapering rear combination lamp.
        head: Wing {
            s: (0.45, 0.34),
            y: (-0.037, -0.015),
            h: (0.044, 0.115),
            r: 0.015,
        },
        head_style: HeadStyle::Projector,
        head_bar: None,
        head_extra: Extra::Fang(0.10, 0.024),
        tail_notch: false,
        tail: Wing {
            s: (0.49, 0.19),
            y: (-0.115, -0.08),
            h: (0.095, 0.145),
            r: 0.019,
        },
        tail_style: TailStyle::Cluster,
        tail_bar: None,
        // Separate narrow upper mouth and large lower trapezoidal grille.
        grille: Some(Grille {
            half: (0.57, 0.47),
            y: (-0.16, -0.075),
            r: 0.024,
            kind: GrilleKind::Mesh,
            bright: false,
            twin: false,
        }),
        intake: Grille {
            half: (0.69, 0.55),
            y: (0.035, 0.32),
            r: 0.047,
            kind: GrilleKind::Mesh,
            bright: false,
            twin: false,
        },
        tyre: Tyre {
            width: p.tyre_width,
            rim_r: p.rim_radius,
            tread: Tread::Touring,
        },
        rim: Rim {
            style: RimStyle::Split,
            spokes: 5,
            twist: 0.0,
            two_tone: false,
            tint: [0.72, 0.73, 0.75],
            sport_brakes: false,
        },
        mirror: Mirror {
            wide: 0.22,
            high: 0.105,
            on_sail: false,
            painted: true,
            repeater: false,
        },
        fog: false,
        face,
        four_doors: true,
        coach: false,
        sliding: false,
        pillarless: false,
        wrapped: false,
        black_roof: false,
        style: Style {
            tumble: 0.25,
            shoulder: 0.065,
            hip: 0.016,
            waist: 0.045,
            crown: 0.035,
            peak: 0.08,
            bow: 1.05,
            taper: (0.095, 0.085),
            crease_drop: 0.080,
            wedge: 0.04,
            crease: 0.020,
            hollow: 0.018,
            waist_rise: 0.04,
            skirt: 0.026,
            skirt_rise: 0.04,
            bonnet: 0.022,
            deck_crown: 0.032,
            barrel: 0.018,
            flare: 0.009,
            arch_square: 2.0,
            spoiler: 0.028,
            nose: front,
            tail: back,
        },
    }
}

/// Builds one measured-envelope vehicle into the same mesh/material contract
/// as city-scene. Explicit opt-in; no fleet selection, no copied logo or
/// photograph texture, no claim of exact likeness.
pub fn build_preview(builder: &mut MeshBuilder, e: Envelope, profile: &VisibleProfile) {
    assert!(e.length > e.wheelbase && e.wheelbase > 0.0 && e.width > 0.0 && e.height > 0.0);
    assert!(
        profile.front_overhang > 0.55 && e.length - e.wheelbase - profile.front_overhang > 0.55
    );
    assert!(profile.roof_breaks.windows(2).all(|w| w[0] < w[1]));
    assert!(
        profile.tyre_width > 0.0
            && profile.rim_radius > 0.0
            && profile.wheel_radius > profile.rim_radius
    );
    build_design(builder, &spec(e, profile), &|part| format!("car/{part}"));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_catalogue_axle_and_track_dimensions() {
        let e = Envelope {
            length: 4.4,
            width: 1.75,
            height: 1.42,
            wheelbase: 2.55,
            front_track: 1.48,
            rear_track: 1.50,
            ground_clearance: 0.14,
        };
        let p = initial_visible_profile(e);
        let s = spec(e, &p);
        assert_eq!(s.wheelbase, e.wheelbase);
        assert_eq!(s.measured_tracks, Some([e.front_track, e.rear_track]));
        assert_eq!(s.sill, e.ground_clearance);
        let length = s.top.last().unwrap().0 + s.face.0 * (1.0 + s.style.nose.proud)
            - s.top.first().unwrap().0
            + s.face.1 * (1.0 + s.style.tail.proud);
        assert!((length - e.length).abs() < 1e-5);
    }
}
