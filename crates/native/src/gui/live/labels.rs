//! Plate glyphs and two road-sign faces occupy the last three entries in
//! the renderer's map table. No texture upload or font work during motion.
use super::Texture;
use crate::raster::{signs, vec};
use city_scene::BakedTexture;
use std::sync::OnceLock;

pub(super) fn textures() -> &'static [BakedTexture] {
    static SHEETS: OnceLock<[BakedTexture; 3]> = OnceLock::new();
    SHEETS.get_or_init(signs::traffic_textures)
}

const PLATE: i32 = 31;
type Binding = (i32, Option<(Texture, f32, f32)>);

pub(super) fn bind(mat: &str, maps: &[Texture]) -> Option<Binding> {
    if mat == "furniture/gantry.board" {
        return Some((34, Some((maps[maps.len() - 2], 0., 0.))));
    }
    let key = mat.split_once('~').map_or(mat, |(base, _)| base);
    let sheets = textures();
    let index = sheets.iter().position(|sheet| sheet.name == key)?;
    let texture = maps[maps.len() - sheets.len() + index];
    Some((PLATE + index as i32, Some((texture, 0., 0.))))
}

pub(super) fn tint(kind: i32, tint: [f32; 3]) -> [f32; 3] {
    if kind != PLATE {
        return tint;
    }
    // Pack three six-bit glyphs per float, keeping room for interpolation
    // error. The last slot carries the new-energy plate flag.
    let ids = signs::registration(vec(tint));
    let pack = |a: u8, b: u8, c: u8| a as f32 + 64. * b as f32 + 4096. * c as f32;
    [
        pack(ids[0], ids[1], ids[2]),
        pack(ids[3], ids[4], ids[5]),
        pack(ids[6], ids[7], u8::from(tint[1] > 0.5)),
    ]
}

#[test]
fn packed_plate_slots_decode_to_the_cpu_registration() {
    for electric in [0., 1.] {
        for n in 0..64 {
            let raw = [n as f32 / 64., electric, 0.641];
            let packed = tint(PLATE, raw);
            let ids = signs::registration(vec(raw));
            for (i, id) in ids.iter().enumerate() {
                let bits = packed[i / 3].round() as u32;
                assert_eq!((bits >> (6 * (i % 3))) & 63, *id as u32);
            }
            assert_eq!(packed[2] >= 4096., electric > 0.5);
        }
    }
}
