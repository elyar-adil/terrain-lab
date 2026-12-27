//! Rasterise the same sheet layout used by the physical sign boxes. Keep the
//! headless build independent of system fonts by using the bundled ink atlas.
use city_scene::{BakedTexture, facades::cn_signs::*};
use image::GrayImage;
use std::{collections::HashMap, sync::OnceLock};

struct Font {
    atlas: GrayImage,
    index: HashMap<char, u32>,
}
impl Font {
    fn get() -> &'static Font {
        static FONT: OnceLock<Font> = OnceLock::new();
        FONT.get_or_init(|| Self {
            atlas: image::load_from_memory(include_bytes!("../../assets/type.png"))
                .unwrap()
                .into_luma8(),
            index: include_str!("../../assets/type.txt")
                .trim_end()
                .chars()
                .enumerate()
                .map(|(i, c)| (c, i as u32))
                .collect(),
        })
    }
    fn ink(&self, i: u32, u: f32, v: f32, serif: bool) -> f32 {
        let x = i % 32 * 48 + (u * 48.) as u32;
        let y = i / 32 * 48 + (v * 48.) as u32 + if serif { self.atlas.height() / 2 } else { 0 };
        self.atlas.get_pixel(x, y)[0] as f32 / 255.
    }
}
fn atlas(name: &str, width: usize, height: usize) -> BakedTexture {
    BakedTexture {
        name: name.into(),
        width,
        height,
        rgba: vec![0; 4 * width * height],
        tile_width_m: 1.,
        tile_height_m: 1.,
        has_normal_source: false,
    }
}
pub(super) fn letters() -> BakedTexture {
    let mask = image::load_from_memory(include_bytes!("../../assets/letters.png"))
        .unwrap()
        .into_luma8();
    let mut sheet = atlas(LETTERS, mask.width() as usize, mask.height() as usize);
    for (rgba, &a) in sheet.rgba.chunks_exact_mut(4).zip(mask.as_raw()) {
        rgba.copy_from_slice(&[255, 255, 255, a]);
    }
    sheet
}

fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

struct Layout<'a> {
    text: &'a str,
    sub: &'a str,
    colours: [u32; 3],
    style: u8,
    serif: bool,
}

fn label(sheet: &mut BakedTexture, rect: [usize; 4], design: Layout<'_>) {
    let [x, y, w, h] = rect;
    let vertical = sheet.name == VERT;
    let cutout = sheet.name == CROWN;
    let [bg, fg, accent] = design.colours.map(rgb);
    let (along, across) = if vertical { (h, w) } else { (w, h) };
    let font = Font::get();
    let sub = !design.sub.is_empty();
    for row in 0..h {
        for col in 0..w {
            let edge = col.min(w - 1 - col).min(row.min(h - 1 - row));
            let shade = 1. - 0.16 * row as f32 / h as f32;
            let fill = if edge < 2 {
                [53, 54, 51]
            } else if (design.style == 2 && row + 6 >= h) || (design.style == 6 && row < 7) {
                accent
            } else {
                bg
            };
            let i = ((row + y) * sheet.width + col + x) * 4;
            for (ch, byte) in fill.iter().enumerate() {
                sheet.rgba[i + ch] = (*byte as f32 * shade) as u8
            }
            if !cutout {
                sheet.rgba[i + 3] = 255
            }
        }
    }
    for (line, text) in [design.text, design.sub].into_iter().enumerate() {
        if text.is_empty() {
            continue;
        }
        let (baseline, height) = if line == 1 {
            (0.814, 0.205)
        } else if sub {
            (0.38, 0.60)
        } else {
            (0.5, 0.81)
        };
        let height = height * across as f32;
        let advance = |c: char| if c.is_ascii() { 0.62 } else { 1.11 };
        let units = text.chars().map(advance).sum::<f32>();
        let pitch =
            (0.93 * along as f32 / units).min(height * if design.style == 0 { 1.30 } else { 1.11 });
        let size = height.min(pitch * 1.30);
        let mut cursor = (along as f32 - units * pitch) * 0.5;
        for c in text.chars() {
            let step = pitch * advance(c);
            let mid = cursor + 0.5 * step;
            cursor += step;
            let Some(&glyph) = font.index.get(&c) else {
                continue;
            };
            let width = (step * 0.98).min(size);
            let (cx, cy, dx, dy) = if vertical {
                (baseline * across as f32, mid, size, width)
            } else {
                (mid, baseline * across as f32, width, size)
            };
            for row in (cy - dy * 0.5) as usize..((cy + dy * 0.5).ceil() as usize).min(h) {
                for col in (cx - dx * 0.5) as usize..((cx + dx * 0.5).ceil() as usize).min(w) {
                    let u = (col as f32 + 0.5 - cx) / dx + 0.5;
                    let v = (row as f32 + 0.5 - cy) / dy + 0.5;
                    if !(0.0..1.).contains(&u) || !(0.0..1.).contains(&v) {
                        continue;
                    }
                    let coverage = font.ink(glyph, u, v, design.serif && line == 0);
                    let pos = ((y + row) * sheet.width + x + col) * 4;
                    for (ch, byte) in fg.iter().enumerate() {
                        let dest = &mut sheet.rgba[pos + ch];
                        *dest = (*dest as f32 * (1. - coverage) + *byte as f32 * coverage) as u8;
                    }
                    if cutout {
                        sheet.rgba[pos + 3] = (255. * coverage) as u8
                    }
                }
            }
        }
    }
}
pub fn native_sign_textures() -> [BakedTexture; 3] {
    let catalog = catalogue();
    let (w, h) = BOARD_CELL;
    let mut boards = atlas(BOARD, w * BOARD_COLS, h * catalog.board_rows);
    for b in &catalog.boards {
        label(
            &mut boards,
            [
                b.cell % BOARD_COLS * w,
                b.cell / BOARD_COLS * h,
                w * b.bays as usize,
                h,
            ],
            Layout {
                text: &b.text,
                sub: &b.sub,
                colours: b.colours,
                style: b.style,
                serif: b.font == 2,
            },
        );
    }
    let (w, h) = VERT_CELL;
    let mut vertical = atlas(VERT, w * VERT_COLS, h * catalog.vert_rows);
    for b in &catalog.verts {
        label(
            &mut vertical,
            [b.cell % VERT_COLS * w, b.cell / VERT_COLS * h, w, h],
            Layout {
                text: &b.text,
                sub: "",
                colours: b.colours,
                style: b.style,
                serif: b.font == 2,
            },
        );
    }
    let (w, h) = CROWN_CELL;
    let mut crowns = atlas(CROWN, w, h * catalog.crowns.len());
    for b in &catalog.crowns {
        let width = b.used_px();
        label(
            &mut crowns,
            [(w - width) / 2, b.cell * h, width, h],
            Layout {
                text: &b.name,
                sub: "",
                colours: [0, b.colour, 0],
                style: b.style,
                serif: b.font == 2,
            },
        );
    }
    [boards, vertical, crowns]
}
use super::V;
fn glyph(c: char, x: f32, y: f32) -> f32 {
    if !(0.0..1.).contains(&x) || !(0.0..1.).contains(&y) {
        return 0.;
    }
    let f = Font::get();
    f.index.get(&c).map_or(0., |i| f.ink(*i, x, y, false))
}

// City prefix, issuer, and five serial digits. A small new-energy vehicle
// has one extra letter before the digits. I and O are excluded.
const PLATE_GLYPHS: &[char] = &[
    '京', '沪', '渝', '新', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'P',
    'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3', '4', '5', '6', '7', '8',
    '9',
];

pub(crate) fn registration(tint: V) -> [u8; 8] {
    let ev = tint.y > 0.5;
    let mut number = (tint.x * 999999.) as u32;
    let mut ids = [0; 8];
    if tint.z >= 1. {
        // A project can fix the actual issuing district. Encoded as
        // 1+province*24+letter to leave legacy city seeds in [0,1).
        let region = (tint.z - 1.).round() as u8;
        ids[0] = (region / 24) % 4;
        ids[1] = 4 + region % 24;
    } else {
        ids[0] = (tint.z * 4.) as u8 % 4;
        ids[1] = 4 + ((number / 100000 + (tint.z * 24.) as u32) % 24) as u8;
    }
    let start = if ev {
        ids[2] = if number % 10 < 7 { 7 } else { 9 }; // D or F
        3
    } else {
        2
    };
    for id in ids[start..start + 5].iter_mut().rev() {
        *id = 28 + (number % 10) as u8;
        number /= 10;
    }
    ids
}

fn plate_ink(id: u8, x: f32, y: f32, ev: bool) -> V {
    let (bg, fg) = if ev {
        (
            V::new(92., 196., 127.).lerp(V::new(220., 238., 221.), y),
            V::new(18., 29., 34.),
        )
    } else {
        (V::new(28., 74., 165.), V::new(225., 225., 215.))
    };
    let u = if id < 4 { x } else { x * 0.72 + 0.14 };
    bg.lerp(fg, glyph(PLATE_GLYPHS[id as usize], u, 1.14 - y * 1.28))
}

pub(super) fn plate(uv: V, tint: V) -> V {
    let ev = tint.y > 0.5;
    let x = (uv.x - 0.03) / 0.94 * if ev { 8. } else { 7. };
    let edge = uv.x.min(1. - uv.x).min(uv.y.min(1. - uv.y) * 0.3);
    if (0.006..0.014).contains(&edge) {
        return if ev {
            V::new(18., 29., 34.)
        } else {
            V::new(225., 225., 215.)
        };
    }
    let x = x.clamp(0., if ev { 7.99999 } else { 6.99999 });
    let id = registration(tint)[x as usize];
    plate_ink(id, x.fract(), uv.y, ev)
}

// The low three bits of each lane store left, through and right movements.
// Traffic on a shared lane sees a single stem with the permitted branches.
fn guide_arrow(mask: u32, u: f32, v: f32) -> bool {
    let x = u - 0.5;
    let straight = mask & 2 != 0;
    let branch = if x < 0. { mask & 1 != 0 } else { mask & 4 != 0 };
    let x = x.abs();
    let shaft = x < 0.043 && v > 0.14 && v < if straight { 0.74 } else { 0.54 };
    let head = straight && v > 0.63 && x < (0.87 - v) * 0.73;
    let turn = branch
        && ((x < 0.29 && (v - 0.5).abs() < 0.041)
            || (x > 0.20 && (v - 0.5).abs() < (0.405 - x) * 0.72));
    shaft || head || turn
}

pub(super) fn road(mat: &str, p: V, tint: V) -> V {
    let white = V::new(229., 232., 226.);
    let blue = V::new(20., 81., 161.);
    if (p.z - 0.03).abs() > 0.001 {
        return V::new(147., 154., 156.);
    }
    let x = p.x;
    let y = p.y;
    let ink = if mat == "furniture/sign.crossing" {
        let v = y - 1.9;
        if x.abs() + v * 0.65 < 0.36 && v > 0.055 {
            // A walking silhouette with bent limbs above the zebra stripes.
            use city_scene::math::{Vec2, point_segment_distance};
            let stroke = |a, b, r| point_segment_distance(Vec2::new(x, v), a, b) < r;
            let hip = Vec2::new(0.014, 0.234);
            let shoulder = Vec2::new(-0.018, 0.342);
            let knee = Vec2::new(-0.061, 0.204);
            let elbow = Vec2::new(0.055, 0.316);
            let leg = stroke(hip, knee, 0.017)
                || stroke(knee, Vec2::new(-0.104, 0.131), 0.016)
                || stroke(hip, Vec2::new(0.109, 0.132), 0.017);
            let body = stroke(hip, shoulder, 0.029);
            let arms = stroke(shoulder, elbow, 0.013)
                || stroke(elbow, Vec2::new(0.084, 0.258), 0.013)
                || stroke(shoulder, Vec2::new(-0.103, 0.276), 0.014);
            let head = (x + 0.039).hypot(v - 0.408) < 0.036;
            if leg
                || body
                || arms
                || head
                || ((0.075..0.114).contains(&v)
                    && ((x - 0.4 * (v - 0.09)) * 13.).rem_euclid(1.) < 0.45)
            {
                return V::new(38., 43., 45.);
            }
            true
        } else {
            false
        }
    } else {
        let (x, v) = if mat == "furniture/gantry.board" {
            ((x - 6.5) * 3.1 / 3.4, (y - 5.15) / 1.3)
        } else {
            (x, y - 2.40)
        };
        let edge = (1.55 - x.abs()).min(v.min(1. - v));
        let count = ((1. - tint.z) * 1024.).round().clamp(1., 6.);
        let lane = ((x + 1.5) / 3. * count).clamp(0., count - 0.00001);
        let pack = if lane < 3. { tint.x } else { tint.y };
        let bits = ((1. - pack) * 1024.).round() as u32;
        let mask = (bits >> (3 * (lane as u32 % 3))) & 7;
        let divider = (lane - lane.round()).abs() < 0.004 * count
            && lane > 0.5
            && lane < count - 0.5
            && (0.15..0.85).contains(&v);
        guide_arrow(mask, lane.fract(), v) || (0.035..0.065).contains(&edge) || divider
    };
    if ink { white } else { blue }
}

/// Blue and green plates each get five rows of glyphs. All sign texels
/// start at the lower left in OpenGL.
#[cfg(any(feature = "gui", test))]
pub(crate) fn traffic_textures() -> [BakedTexture; 3] {
    fn bake(name: &str, w: usize, h: usize, sample: impl Fn(f32, f32) -> V) -> BakedTexture {
        let mut sheet = atlas(name, w, h);
        for (index, pixel) in sheet.rgba.chunks_exact_mut(4).enumerate() {
            let u = ((index % w) as f32 + 0.5) / w as f32;
            let v = ((index / w) as f32 + 0.5) / h as f32;
            let c = sample(u, v);
            pixel.copy_from_slice(&[c.x.round() as u8, c.y.round() as u8, c.z.round() as u8, 255]);
        }
        sheet
    }
    let glyphs = bake("car/plate", 8 * 64, 10 * 64, |u, v| {
        let (x, y) = (u * 8., v * 10.);
        let id = ((y as usize % 5) * 8 + x as usize).min(PLATE_GLYPHS.len() - 1);
        plate_ink(id as u8, x.fract(), y.fract(), y >= 5.)
    });
    let guide = "furniture/sign.guide";
    let crossing = "furniture/sign.crossing";
    [
        glyphs,
        bake(guide, 1024, 512, |u, v| {
            let (x, y) = (u * 4., v * 2.);
            let mask = x.floor() + 4. * y.floor();
            if guide_arrow(mask as u32, x.fract(), y.fract()) {
                V::new(229., 232., 226.)
            } else {
                V::new(20., 81., 161.)
            }
        }),
        bake(crossing, 336, 240, |u, v| {
            road(
                crossing,
                V::new((u - 0.5) * 0.84, 1.9 + 0.6 * v, 0.03),
                V::default(),
            )
        }),
    ]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plate_letters_and_serials_are_printable() {
        for province in 0..4 {
            for ev in [false, true] {
                for seed in 0..200 {
                    let ids = registration(V::new(
                        seed as f32 / 200.,
                        u8::from(ev) as f32,
                        province as f32 / 4.,
                    ));
                    let chars = ids.map(|id| PLATE_GLYPHS[id as usize]);
                    assert_eq!(chars[0], PLATE_GLYPHS[province]);
                    assert!(chars[1].is_ascii_uppercase() && !matches!(chars[1], 'I' | 'O'));
                    if ev {
                        assert!(matches!(chars[2], 'D' | 'F'));
                    }
                    let first = if ev { 3 } else { 2 };
                    assert!(chars[first..first + 5].iter().all(char::is_ascii_digit));
                    assert!(chars.iter().all(|c| Font::get().index.contains_key(c)));
                }
            }
        }
    }

    #[test]
    fn every_arrow_cell_matches_the_cpu_lane_diagram() {
        let [_, signs, _] = traffic_textures();
        for mask in 0..8 {
            for (x, y) in [(51, 128), (128, 208), (204, 128)] {
                let i = (mask / 4 * 256 + y) * signs.width + mask % 4 * 256 + x;
                let tint = V::new(1. - mask as f32 / 1024., 1., 1. - 1. / 1024.);
                let u = (x as f32 + 0.5) / 256.;
                let v = (y as f32 + 0.5) / 256.;
                let c = road(&signs.name, V::new((u - 0.5) * 3., 2.4 + v, 0.03), tint);
                assert_eq!(signs.rgba[i * 4], c.x as u8);
            }
        }
    }

    #[test]
    fn shared_lane_arrow_heads_are_independent() {
        for mask in 1..8 {
            assert_eq!(guide_arrow(mask, 0.20, 0.5), mask & 1 != 0);
            assert_eq!(guide_arrow(mask, 0.50, 0.8), mask & 2 != 0);
            assert_eq!(guide_arrow(mask, 0.80, 0.5), mask & 4 != 0);
        }
    }
    #[test]
    fn populated_cells_match_sign_mesh_uv_layout() {
        let c = catalogue();
        for s in c
            .boards
            .iter()
            .flat_map(|b| [&b.text, &b.sub])
            .chain(c.verts.iter().map(|v| &v.text))
            .chain(c.crowns.iter().map(|v| &v.name))
        {
            assert!(
                s.chars().all(|ch| Font::get().index.contains_key(&ch)),
                "missing glyph in {s}"
            );
        }
        let [sheet, _, crown] = native_sign_textures();
        for board in &catalogue().boards {
            let (left, top, right, bottom) = board_uv(board);
            for (u, v) in [(left, top), (right, bottom)] {
                let i = (v * sheet.height as f32) as usize * sheet.width
                    + (u * sheet.width as f32) as usize;
                assert_eq!(sheet.rgba[i * 4 + 3], 255);
            }
        }
        assert!(crown.rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
        assert!(crown.rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 127));
    }
}
