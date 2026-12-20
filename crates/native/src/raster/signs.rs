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

pub(super) fn plate(uv: V, tint: V) -> V {
    let ev = tint.y > 0.5;
    let (bg, fg) = if ev {
        (V::new(110., 211., 146.), V::new(18., 29., 34.))
    } else {
        (V::new(28., 74., 165.), V::new(225., 225., 215.))
    };
    let x = (uv.x - 0.03) / 0.94 * if ev { 8. } else { 7. };
    let number = (tint.x * 999999.) as u32;
    let ch = match x as u32 {
        0 => ['京', '沪', '渝', '新'][(tint.z * 4.) as usize % 4],
        1 => (b'A' + (number % 24) as u8) as char,
        i => char::from_digit(number / 10u32.pow((i - 2).min(5)) % 10, 10).unwrap(),
    };
    let edge = uv.x.min(1. - uv.x).min(uv.y.min(1. - uv.y) * 0.3);
    bg.lerp(
        fg,
        if (0.006..0.014).contains(&edge) {
            1.
        } else {
            glyph(ch, x.fract() * 0.72 + 0.14, 1.14 - uv.y * 1.28)
        },
    )
}

pub(super) fn road(mat: &str, p: V) -> V {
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
            let leg = (x.abs() - (0.25 - v) * 0.59).abs() < 0.018 && v < 0.25;
            let body = (x - 0.09 * (v - 0.24)).abs() < 0.031 && (0.23..0.37).contains(&v);
            let head = x.hypot(v - 0.408) < 0.037;
            if leg || body || head || (v < 0.126 && (x * 13.).rem_euclid(1.) < 0.45) {
                return V::new(38., 43., 45.);
            }
            true
        } else {
            false
        }
    } else {
        let v = y - 2.40;
        let edge = (1.55 - x.abs()).min(v.min(1. - v));
        let lane = (x + 1.5).rem_euclid(1.) - 0.5;
        let arrow = (0.17..0.84).contains(&v)
            && (lane.abs() < 0.042 || (lane.abs() < (0.86 - v) * 0.78 && v > 0.61));
        arrow
            || (0.035..0.065).contains(&edge)
            || ((x.abs() - 0.5).abs() < 0.012 && (0.15..0.85).contains(&v))
    };
    if ink { white } else { blue }
}
#[cfg(test)]
mod tests {
    use super::*;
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
