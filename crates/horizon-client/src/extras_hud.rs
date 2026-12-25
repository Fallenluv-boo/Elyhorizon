//! HUD boxes in the corners: the minimap's place and mods' panels, small
//! boxes in GUI pixels stacked per corner (`docs/extras.md`).
use crate::{extras::Corner, hud::{HudAtlas, HudBatch, Rect, rgba}};
/// The gap between an overlay and the screen edge or the next overlay.
const MARGIN: f32 = 2.0;
const BACKGROUND: u32 = 0x7800_0000;
/// Where the next overlay goes in each corner.
pub struct Corners {
    width: f32,
    height: f32,
    /// Distance from the corner's top or bottom edge, per `Corner::ALL`.
    used: [f32; 4],
}
impl Corners {
    /// `top_right` reserves the status effect icons' rows.
    pub fn new(width: f32, height: f32, top_right: f32) -> Self {
        Self {
            width,
            height,
            used: [0.0, top_right, 0.0, 0.0],
        }
    }
    /// The top-left position of a `w` x `h` box in `corner`, below (or
    /// above) what the corner already holds.
    pub fn place(&mut self, corner: Corner, w: f32, h: f32) -> (f32, f32) {
        let i = Corner::ALL.iter().position(|c| *c == corner).unwrap_or(0);
        let edge = self.used[i] + MARGIN;
        self.used[i] = edge + h;
        let x = if corner.left() { MARGIN } else { self.width - MARGIN - w };
        let y = if corner.top() { edge } else { self.height - edge - h };
        (x, y)
    }
}
/// How the minimap shows: its corner and side in GUI pixels, its image (an
/// atlas rect), the player arrow (the map item's decoration sprite) turned
/// `arrow` degrees clockwise from up, and the rim's N toward `north` when the
/// map turns.
pub struct MinimapLook {
    pub corner: Corner,
    pub size: f32,
    pub image: Rect,
    pub arrow: f32,
    pub north: Option<(f32, f32)>,
}
pub fn draw_minimap(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    corners: &mut Corners,
    look: &MinimapLook,
) {
    {
        fn coordinates_before(corners: &mut Corners, look: &MinimapLook) {
            if !look.corner.top()
                && minimap_coordinates::COORDINATES.with(|c| c.borrow().is_some())
            {
                corners.place(look.corner, look.size, 7.0);
            }
        }
        coordinates_before(&mut *corners, look)
    };
    let MinimapLook { corner, size, image, arrow, north } = *look;
    let (x, y) = corners.place(corner, size, size);
    batch.rect_uv(x, y, size, size, image, u32::MAX);
    let (cx, cy) = (x + size / 2.0, y + size / 2.0);
    if let Some(r) = atlas.sprites.get("map/decorations/player").copied() {
        let (s, c) = (arrow + 180.0).to_radians().sin_cos();
        let p = |dx: f32, dy: f32| [cx + dx * c - dy * s, cy + dx * s + dy * c];
        let h = 4.0;
        batch
            .quad(
                [p(-h, h), p(h, h), p(h, -h), p(-h, -h)],
                [[r.u0, r.v0], [r.u1, r.v0], [r.u1, r.v1], [r.u0, r.v1]],
                u32::MAX,
            );
    }
    ({
        fn coordinates_after(
            _result: (),
            corners: &mut Corners,
            look: &MinimapLook,
            batch: &mut HudBatch,
            atlas: &HudAtlas,
        ) {
            minimap_coordinates::OUTLINE
                .with(|style| {
                    let (style, round) = style.get();
                    if style == 0 {
                        return;
                    }
                    let i = Corner::ALL
                        .iter()
                        .position(|c| *c == look.corner)
                        .unwrap_or(0);
                    let x = if look.corner.left() {
                        2.0
                    } else {
                        corners.width - 2.0 - look.size
                    };
                    let y = if look.corner.top() {
                        corners.used[i] - look.size
                    } else {
                        corners.height - corners.used[i]
                    };
                    const PIXEL: f32 = 0.5;
                    let side = (look.size / PIXEL).round() as i32;
                    let radius = side as f32 / 2.0;
                    for py in 0..side {
                        for px in 0..side {
                            let dx = px as f32 + 0.5 - radius;
                            let dy = py as f32 + 0.5 - radius;
                            let edge = if round {
                                radius - dx.hypot(dy)
                            } else {
                                (px.min(py).min(side - 1 - px).min(side - 1 - py)) as f32
                            };
                            if !(0.0..4.0).contains(&edge) {
                                continue;
                            }
                            let color = if style == 1 {
                                if edge < 1.0 {
                                    rgba(0, 0, 0, 255)
                                } else if edge >= 3.0 {
                                    rgba(72, 72, 72, 255)
                                } else {
                                    let hash = |x: i32, y: i32| {
                                        let n = (x as u32)
                                            .wrapping_mul(374761393)
                                            .wrapping_add((y as u32).wrapping_mul(668265263));
                                        let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
                                        n ^ (n >> 16)
                                    };
                                    let fine = hash(px, py);
                                    let grain = (fine % 9) as i32 - 4
                                        + (hash(px / 3, py / 2) % 13) as i32 - 6;
                                    let fleck = match fine & 31 {
                                        0 => -9,
                                        1 => 7,
                                        _ => 0,
                                    };
                                    let corner_distance = if round {
                                        (dx.abs() - dy.abs()).abs()
                                    } else {
                                        (px.min(side - 1 - px) as f32)
                                            .hypot(py.min(side - 1 - py) as f32)
                                    };
                                    let highlight = (1.0 - corner_distance / 16.0)
                                        .clamp(0.0, 1.0) * 12.0;
                                    let bevel = if dx + dy < 0.0 { 3 } else { -3 };
                                    let base = if edge < 2.0 { 186 } else { 134 };
                                    let grey = (base + grain + fleck + bevel
                                        + highlight.round() as i32)
                                        .clamp(0, 255) as u8;
                                    rgba(grey, grey, grey, 255)
                                }
                            } else if edge < 1.0 || edge >= 3.0 {
                                rgba(8, 8, 8, 255)
                            } else {
                                let grain = ((px * 17 + py * 31 + (px / 3) * (py / 3) * 7)
                                    & 15) as i32 - 8;
                                let light = if dx + dy < 0.0 { 24 } else { -20 };
                                let c = [192, 171, 119]
                                    .map(|v| (v + grain + light).clamp(0, 255) as u8);
                                rgba(c[0], c[1], c[2], 255)
                            };
                            batch
                                .fill(
                                    atlas,
                                    x + px as f32 * PIXEL,
                                    y + py as f32 * PIXEL,
                                    PIXEL,
                                    PIXEL,
                                    color,
                                );
                        }
                    }
                });
            minimap_coordinates::COORDINATES
                .with(|c| {
                    let text = c.borrow();
                    let Some(text) = text.as_deref() else {
                        return;
                    };
                    let width = HudBatch::text_width(atlas, text) * 0.5;
                    let (x, y) = if look.corner.top() {
                        corners.place(look.corner, look.size, 7.0)
                    } else {
                        let i = Corner::ALL
                            .iter()
                            .position(|c| *c == look.corner)
                            .unwrap_or(0);
                        let y = corners.height - corners.used[i] + look.size + 2.0;
                        let x = if look.corner.left() {
                            2.0
                        } else {
                            corners.width - 2.0 - look.size
                        };
                        (x, y)
                    };
                    let tx = (x + (look.size - width) / 2.0).round();
                    let ty = y + 2.0;
                    let start = batch.vertices.len();
                    batch.text(atlas, text, tx, ty, rgba(255, 255, 255, 255), true);
                    batch.scale_since(start, tx, ty, 0.5, 0.5);
                });
        }
        coordinates_after
    })(
        if let Some((nx, ny)) = north {
            let reach = size / 2.0 - 6.0;
            let tw = HudBatch::text_width(atlas, "N");
            let (tx, ty) = (cx + nx * reach - tw / 2.0, cy + ny * reach - 4.0);
            batch
                .text(
                    atlas,
                    "N",
                    tx.round(),
                    ty.round(),
                    rgba(255, 255, 255, 255),
                    true,
                );
        },
        &mut *corners,
        look,
        &mut *batch,
        atlas,
    )
}
/// A box of text lines (a mod's HUD panel): `(text, 0xRRGGBB)` each.
pub fn draw_lines(
    batch: &mut HudBatch,
    atlas: &HudAtlas,
    corners: &mut Corners,
    corner: Corner,
    lines: &[(&str, u32)],
) {
    if lines.is_empty() {
        return;
    }
    let w = lines
        .iter()
        .map(|(text, _)| HudBatch::text_width(atlas, text))
        .fold(0.0, f32::max) + 4.0;
    let h = 10.0 * lines.len() as f32 + 2.0;
    let (x, y) = corners.place(corner, w, h);
    batch.fill(atlas, x, y, w, h, BACKGROUND);
    for (i, (text, color)) in lines.iter().enumerate() {
        let [_, r, g, b] = color.to_be_bytes();
        let y = y + 2.0 + 10.0 * i as f32;
        batch.text(atlas, text, x + 2.0, y, rgba(r, g, b, 255), true);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corners_stack_away_from_their_edge() {
        let mut c = Corners::new(400.0, 300.0, 26.0);
        assert_eq!(c.place(Corner::TopLeft, 50.0, 12.0), (2.0, 2.0));
        assert_eq!(c.place(Corner::TopLeft, 70.0, 20.0), (2.0, 16.0));
        assert_eq!(c.place(Corner::TopRight, 50.0, 12.0), (348.0, 28.0));
        assert_eq!(c.place(Corner::BottomRight, 50.0, 12.0), (348.0, 286.0));
        assert_eq!(c.place(Corner::BottomRight, 50.0, 10.0), (348.0, 274.0));
        assert_eq!(c.place(Corner::BottomLeft, 10.0, 10.0), (2.0, 288.0));
    }
}
pub mod minimap_coordinates {
    thread_local! {
        pub static COORDINATES : std::cell::RefCell < Option < String >> = const {
        std::cell::RefCell::new(None) };
    }
    thread_local! {
        pub static OUTLINE : std::cell::Cell < (usize, bool) > = const {
        std::cell::Cell::new((0, false)) };
    }
}
