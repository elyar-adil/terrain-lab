//! Authored paving from the entrance to the street. Return its actual ground
//! rings so parcel greens and ordinary lot paint give way at the same level.
use super::{
    CityFrameInfo, MeshBuilder, ModernBuilding, Vec2, cut_away, level, on_a_street, parking,
    ring_of, signed_area,
};
use crate::audit::geom::bounds;
use std::collections::BTreeMap;

fn apron(ring: &[Vec2], edge: usize, depth: f32) -> Vec<Vec2> {
    let (mut a, mut b) = (ring[edge], ring[(edge + 1) % ring.len()]);
    if signed_area(ring) > 0. {
        std::mem::swap(&mut a, &mut b);
    }
    let offset = (b - a).normalize().left_normal() * depth;
    vec![a, b, b + offset, a + offset]
}

pub(super) fn build(
    buildings: &[ModernBuilding],
    frame: CityFrameInfo,
    streets: &[Vec<Vec2>],
    drives: &BTreeMap<u32, Vec<Vec<Vec2>>>,
    builder: &mut MeshBuilder,
) -> Vec<Vec<Vec2>> {
    let mut courts = Vec::new();
    for building in buildings {
        let Some(r) = building.recipe.as_ref().filter(|r| r.forecourt_metres > 0.) else {
            continue;
        };
        let ring = ring_of(&building.footprint, frame);
        let Some(edge) = r
            .entrance_edge
            .filter(|&i| ring.len() >= 3 && i < ring.len())
        else {
            continue;
        };
        if on_a_street(&ring, streets) {
            continue;
        }
        let plate = apron(&ring, edge, r.forecourt_metres);
        if signed_area(&plate) < 1. {
            continue;
        }
        // Only nearby buildings need the 2 m pedestrian clearance in parking::lay.
        let (lo, hi) = bounds(&plate);
        let walls: Vec<_> = buildings
            .iter()
            .map(|b| ring_of(&b.footprint, frame))
            .filter(|wall| {
                let (a, b) = bounds(wall);
                b.x >= lo.x - 3. && a.x <= hi.x + 3. && b.y >= lo.y - 3. && a.y <= hi.y + 3.
            })
            .collect();
        let cuts: Vec<_> = streets
            .iter()
            .chain(drives.values().flatten())
            .chain(&courts)
            .cloned()
            .collect();
        let pieces: Vec<_> = cut_away(plate, &cuts)
            .into_iter()
            .flat_map(|p| cut_away(p, &walls))
            .collect();
        for p in &pieces {
            builder.ground_uv("parcel.paving", p, level::PARCEL, None);
        }
        parking::lay(&pieces, &walls, building.id, builder);
        courts.extend(pieces);
    }
    courts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::geom::overlap_area;

    #[test]
    fn apron_faces_out_for_either_winding() {
        let mut ring = vec![
            Vec2::new(0., 0.),
            Vec2::new(40., 0.),
            Vec2::new(40., 10.),
            Vec2::new(0., 10.),
        ];
        let p = apron(&ring, 2, 20.);
        assert_eq!(signed_area(&p), 800.);
        assert_eq!(overlap_area(&p, &ring), 0.);
        ring.reverse();
        assert_eq!(apron(&ring, 0, 20.), p);
    }

    #[test]
    fn parking_stops_at_streets_and_neighbouring_walls() {
        let frame = CityFrameInfo {
            origin: urban::Point { x_km: 0., y_km: 0. },
            rotation_radians: 0.,
        };
        let mut mall: ModernBuilding = serde_json::from_value(serde_json::json!({
            "id":11,"parcelId":11,"footprint":[],"heightMetres":27.,"floors":5,
            "useType":"commercial","roof":"flat","facade":"stoneCivic","podiumHeightMetres":0.,
            "windowBays":12,"balconyBays":0,"entranceCount":1,
            "recipe":{"skin":"grid","storeyMetres":5.4,"bayMetres":7.8,
            "cladding":[0.8,0.8,0.8],"tint":[0.2,0.2,0.2],"weather":0.1,
            "forecourtMetres":31.,"entranceEdge":2}
        }))
        .unwrap();
        mall.footprint = vec![
            frame.to_world(0., -30.),
            frame.to_world(120., -30.),
            frame.to_world(120., 0.),
            frame.to_world(0., 0.),
        ];
        let mut other = mall.clone();
        other.recipe = None;
        other.id = 12;
        other.footprint = vec![
            frame.to_world(90., 0.),
            frame.to_world(130., 0.),
            frame.to_world(130., 24.),
            frame.to_world(90., 24.),
        ];
        let street = vec![
            Vec2::new(-10., 24.),
            Vec2::new(130., 24.),
            Vec2::new(130., 40.),
            Vec2::new(-10., 40.),
        ];
        let mut builder = MeshBuilder::new();
        let wall = ring_of(&other.footprint, frame);
        let pieces = build(
            &[mall, other],
            frame,
            std::slice::from_ref(&street),
            &BTreeMap::new(),
            &mut builder,
        );
        assert!((super::super::area_of(&pieces) - 90. * 24.).abs() < 0.1);
        for p in &pieces {
            assert!(overlap_area(p, &street) < 0.01 && overlap_area(p, &wall) < 0.01);
        }
        assert!(builder.index_count("marking.white") > 0);
        let scene = builder.build();
        let cars: Vec<_> = scene
            .instances
            .iter()
            .filter(|g| g.key.starts_with("car/body"))
            .flat_map(|g| &g.instances)
            .collect();
        assert!(!cars.is_empty());
        for car in cars {
            assert!(car.x > 0. && car.x < 88. && car.z > 2. && car.z < 24.);
        }
    }
}
