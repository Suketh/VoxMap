use super::{ACCENT, GOLD, MUTED, PANEL};
use crate::{
    atlas::{Point, RegionKind},
    building, cartography,
    shore::{Proposal, ShoreArea},
    world::{Area, Base, World},
};
use eframe::egui::{
    pos2, vec2, Align2, Color32, ColorImage, CursorIcon, FontId, Pos2, Rect, Sense, Shape, Stroke,
    TextureHandle, TextureOptions, Ui, WidgetInfo, WidgetType,
};
use std::sync::{Arc, Weak};

#[derive(Default)]
pub(super) struct FieldMap {
    raster: Option<Raster>,
}

struct Raster {
    base: Weak<Base>,
    revision: u64,
    border: Vec<Point>,
    bounds: Area,
    texture: TextureHandle,
    has_reserve: bool,
}

fn bounds(area: &ShoreArea) -> Area {
    let x = area.region.border.iter().map(|p| p[0]).min().unwrap_or(0);
    let y = area.region.border.iter().map(|p| p[1]).min().unwrap_or(0);
    let [width, height] = area.size();
    Area {
        x0: x as usize,
        y0: y as usize,
        x1: (x + width) as usize,
        y1: (y + height) as usize,
    }
}

// Use the same half-open scanline crossings and cell centres as Region::contains.
// Clip each reserve to the map first, then fill spans without testing every cell
// against every atlas polygon. Overlapping reserves share a single mask.
fn reserve_mask(world: &World, bounds: Area) -> Vec<bool> {
    let width = bounds.x1 - bounds.x0;
    let mut mask = vec![false; width * (bounds.y1 - bounds.y0)];
    let mut crossings = Vec::new();
    for region in world
        .regions
        .iter()
        .filter(|r| r.kind == RegionKind::Reserve)
    {
        let mut min = [usize::MAX; 2];
        let mut max = [0; 2];
        for &[x, y] in &region.border {
            min[0] = min[0].min(x as usize);
            min[1] = min[1].min(y as usize);
            max[0] = max[0].max(x as usize);
            max[1] = max[1].max(y as usize);
        }
        let x0 = bounds.x0.max(min[0]);
        let x1 = bounds.x1.min(max[0]);
        if x1 <= x0 {
            continue;
        }
        for y in bounds.y0.max(min[1])..bounds.y1.min(max[1]) {
            let cy = y as f32 + 0.5;
            crossings.clear();
            for (&a, &b) in region
                .border
                .iter()
                .zip(region.border.iter().cycle().skip(1))
            {
                let [ax, ay] = a.map(|n| n as f32);
                let [bx, by] = b.map(|n| n as f32);
                if (ay > cy) != (by > cy) {
                    crossings.push(ax + (cy - ay) * (bx - ax) / (by - ay));
                }
            }
            crossings.sort_unstable_by(f32::total_cmp);
            let col = |x: f32| ((x - 0.5).ceil() as usize).clamp(x0, x1) - bounds.x0;
            let row = (y - bounds.y0) * width;
            for &[left, right] in crossings.as_chunks::<2>().0 {
                mask[row + col(left)..row + col(right)].fill(true);
            }
        }
    }
    mask
}

const RESERVE: Color32 = Color32::from_rgb(242, 165, 122);

fn field_image(world: &World, area: &ShoreArea, bounds: Area) -> (ColorImage, bool) {
    let mut image = cartography::relief(&world.levels[0], bounds);
    let width = image.size[0];
    let mask = reserve_mask(world, bounds);
    let mut has_reserve = false;
    for (i, pixel) in image.pixels.iter_mut().enumerate() {
        let x = bounds.x0 + i % width;
        let y = bounds.y0 + i / width;
        let cell = world.cell(x as i32, y as i32);
        let color = if cell.lake {
            Color32::from_rgb(73, 135, 148)
        } else if !cell.land() {
            Color32::from_rgb(44, 91, 112)
        } else {
            cartography::map_texel(world, cell, x, y).blend(*pixel)
        };
        *pixel = if !area.region.contains(x as f32 + 0.5, y as f32 + 0.5) {
            color.blend(Color32::from_rgba_unmultiplied(25, 34, 39, 177))
        } else if mask[i] {
            has_reserve = true;
            let tint = if (x + y).is_multiple_of(3) {
                0.76
            } else {
                0.34
            };
            color.blend(RESERVE.gamma_multiply(tint))
        } else {
            color
        };
    }
    (image, has_reserve)
}

const RADIUS: f32 = 8.;

struct Pin {
    anchor: Pos2,
    label: Pos2,
}

// Nearby proposals often occupy different build cells within a single terrain tile.
// Give the numbers individual hit targets, retaining the actual anchor as a leader dot.
fn pins(anchors: impl Iterator<Item = Pos2>, board: Rect) -> Vec<Pin> {
    let inside = board.shrink(RADIUS + 2.);
    let mut pins: Vec<Pin> = Vec::new();
    for anchor in anchors {
        let here = inside.clamp(anchor);
        let clear = |p: Pos2| {
            pins.iter().all(|other| {
                let separation = (other.label - p).abs();
                separation.x.max(separation.y) >= 19.
            })
        };
        let label = if clear(here) {
            here
        } else {
            let nx = (inside.width() / 20.).floor() as usize;
            let ny = (inside.height() / 20.).floor() as usize;
            (0..=ny)
                .flat_map(|y| (0..=nx).map(move |x| inside.min + vec2(x as f32, y as f32) * 20.))
                .filter(|&p| clear(p))
                .min_by(|a, b| a.distance_sq(anchor).total_cmp(&b.distance_sq(anchor)))
                .unwrap_or(here)
        };
        pins.push(Pin { anchor, label });
    }
    pins
}

fn pin_rect(pos: Pos2) -> Rect {
    Rect::from_center_size(pos, vec2(19., 19.))
}

impl FieldMap {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        world: &World,
        area: &ShoreArea,
        revision: u64,
        parts: &[(&Proposal, bool)],
        focus: Option<usize>,
    ) -> Option<usize> {
        let (board, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 104.), Sense::hover());
        if !ui.is_rect_visible(board) || board.width() < 64. {
            return None;
        }
        let base = Arc::downgrade(&world.base);
        let raster = match &mut self.raster {
            Some(r)
                if r.base.ptr_eq(&base)
                    && r.revision == revision
                    && r.border == area.region.border =>
            {
                r
            }
            slot => {
                let bounds = bounds(area);
                let (image, has_reserve) = field_image(world, area, bounds);
                slot.insert(Raster {
                    base,
                    revision,
                    border: area.region.border.clone(),
                    has_reserve,
                    bounds,
                    texture: ui.ctx().load_texture(
                        "Kartografens fältkarta",
                        image,
                        TextureOptions::NEAREST,
                    ),
                })
            }
        };
        let painter = ui.painter_at(board);
        painter.rect_filled(board, 4., Color32::from_rgb(31, 44, 49));
        let mut map_board = board;
        if raster.has_reserve {
            map_board.max.y -= 16.;
            let swatch = board.left_bottom() + vec2(10., -9.);
            painter.rect_filled(Rect::from_center_size(swatch, vec2(8., 8.)), 1., RESERVE);
            painter.text(
                swatch + vec2(8., 0.),
                Align2::LEFT_CENTER,
                "Skyddsområde",
                FontId::proportional(11.),
                MUTED,
            );
        }
        // Reserve a small gutter for north; map axes keep the actual aspect ratio.
        let space = Rect::from_min_max(map_board.min + vec2(20., 6.), map_board.max - vec2(6., 6.));
        let [w, h] = area.size().map(|n| n as f32);
        let scale = (space.width() / w).min(space.height() / h);
        let map = Rect::from_center_size(space.center(), vec2(w, h) * scale);
        let project = |x: f32, y: f32| {
            map.min + vec2(x - raster.bounds.x0 as f32, y - raster.bounds.y0 as f32) * scale
        };
        painter.image(
            raster.texture.id(),
            map,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
        let border: Vec<_> = raster
            .border
            .iter()
            .map(|&[x, y]| project(x as f32, y as f32))
            .collect();
        painter.add(Shape::closed_line(
            border,
            Stroke::new(1.25_f32, Color32::from_rgb(232, 223, 174)),
        ));
        painter.text(
            board.left_top() + vec2(9., 7.),
            Align2::CENTER_TOP,
            "N",
            FontId::proportional(10.),
            MUTED,
        );
        painter.arrow(
            board.left_top() + vec2(9., 29.),
            vec2(0., -9.),
            Stroke::new(1.0_f32, MUTED),
        );

        let pins = pins(
            parts.iter().map(|(p, _)| {
                let (x, y) = building::center(p.anchor);
                project(x, y)
            }),
            Rect::from_min_max(map_board.min + vec2(15., 0.), map_board.max),
        );
        let targets: Vec<_> = pins
            .iter()
            .enumerate()
            .map(|(i, pin)| {
                ui.interact(
                    pin_rect(pin.label),
                    response.id.with((i, parts[i].0.anchor)),
                    Sense::click(),
                )
            })
            .collect();
        let active = targets
            .iter()
            .position(|target| target.hovered())
            .or_else(|| targets.iter().position(|target| target.has_focus()))
            .or(focus);
        for (i, pin) in pins.iter().enumerate() {
            if pin.anchor.distance(pin.label) > RADIUS {
                let line = [pin.anchor, pin.label];
                painter.line_segment(line, Stroke::new(3.0_f32, PANEL));
                painter.line_segment(
                    line,
                    Stroke::new(
                        1.0_f32,
                        if active == Some(i) {
                            GOLD
                        } else {
                            Color32::WHITE
                        },
                    ),
                );
                painter.circle_filled(pin.anchor, 2., Color32::WHITE);
            }
        }
        let mut clicked = None;
        for (i, (pin, target)) in pins.iter().zip(targets).enumerate() {
            let (proposal, selected) = parts[i];
            let (fill, ink) = if selected {
                (ACCENT, PANEL)
            } else {
                (PANEL, MUTED)
            };
            painter.circle_filled(pin.label, RADIUS, fill);
            painter.circle_stroke(
                pin.label,
                RADIUS,
                Stroke::new(1.25_f32, if selected { PANEL } else { MUTED }),
            );
            if active == Some(i) {
                painter.circle_stroke(pin.label, RADIUS + 1.5, Stroke::new(2.0_f32, GOLD));
            }
            painter.text(
                pin.label,
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                FontId::monospace(11.),
                ink,
            );
            target.widget_info(|| {
                WidgetInfo::labeled(
                    WidgetType::Button,
                    ui.is_enabled(),
                    format!("Visa plats {} · {}", i + 1, proposal.preset.label()),
                )
            });
            if target.clicked() {
                target.request_focus();
                clicked = Some(i);
            }
            if target.hovered() {
                let (x, y) = building::center(proposal.anchor);
                let state = if selected { "vald" } else { "avmarkerad" };
                target
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text_at_pointer(format!(
                        "{}. {} · {}\nTerrängruta {}, {} · Visa platsen",
                        i + 1,
                        proposal.preset.label(),
                        state,
                        x.floor() as i32,
                        y.floor() as i32
                    ));
            }
        }
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        atlas::{Region, RegionKind},
        world::{Cell, Level},
    };

    fn inlet() -> (World, ShoreArea) {
        let field = Cell {
            rgb: [132, 145, 94],
            height: 6,
            coverage: 255,
            ..Cell::default()
        };
        let mut cells = vec![field; 100];
        cells[12] = Cell::default();
        cells[13].lake = true;
        cells[64].height = 30;
        let world = World::new(Arc::new(Base {
            seed: None,
            polar: false,
            fork_coast: false,
            imported: None,
            level: Level {
                w: 10,
                h: 10,
                cells,
            },
            bounds: Area {
                x0: 0,
                y0: 0,
                x1: 10,
                y1: 10,
            },
        }));
        let area = ShoreArea::new(
            Region {
                name: "Udden".into(),
                kind: RegionKind::District,
                border: vec![[2, 1], [8, 1], [8, 4], [6, 4], [6, 8], [2, 8]],
            },
            &world,
        )
        .unwrap();
        (world, area)
    }

    #[test]
    fn raster_uses_north_up_world_coordinates_water_relief_and_concave_border() {
        let (world, area) = inlet();
        let (image, has_reserve) = field_image(&world, &area, bounds(&area));
        assert!(!has_reserve);
        assert_eq!(image.size, [6, 7]);
        let at = |x: usize, y: usize| image.pixels[(y - 1) * 6 + x - 2];
        assert_eq!(at(2, 1), Color32::from_rgb(44, 91, 112));
        assert_eq!(at(3, 1), Color32::from_rgb(73, 135, 148));
        assert_ne!(at(3, 6), at(5, 6));
        assert!(at(7, 7).g() < at(2, 7).g());
    }

    #[test]
    fn protection_is_shown_only_for_sampled_cells_inside_both_polygons() {
        let (mut world, area) = inlet();
        let bounds = bounds(&area);
        let (base, _) = field_image(&world, &area, bounds);
        let mut reserve = Region {
            name: "Strandängen".into(),
            kind: RegionKind::Reserve,
            // This lies in the cut-out of the L-shaped selection and touches its edge.
            border: vec![[6, 4], [8, 4], [8, 8], [6, 8]],
        };
        world.regions.push(reserve.clone());
        assert_eq!(field_image(&world, &area, bounds), (base.clone(), false));

        // A sloping edge passes through cell centres. The survey's exact inclusion
        // rule decides both sides; a protected cell outside the selection stays dim.
        reserve.border = vec![[3, 2], [8, 2], [8, 7], [7, 7], [7, 5], [6, 5]];
        world.regions[0] = reserve.clone();
        let (marked, has_reserve) = field_image(&world, &area, bounds);
        assert!(has_reserve);
        let mut changed = 0;
        for (i, pixel) in marked.pixels.iter().enumerate() {
            let x = (bounds.x0 + i % base.size[0]) as f32 + 0.5;
            let y = (bounds.y0 + i / base.size[0]) as f32 + 0.5;
            let inside = area.region.contains(x, y) && reserve.contains(x, y);
            assert_eq!(*pixel != base.pixels[i], inside, "cell centre ({x},{y})");
            changed += usize::from(inside);
        }
        assert!(changed > 0 && changed < area.survey.land);
        world.regions[0].kind = RegionKind::Landscape;
        assert_eq!(field_image(&world, &area, bounds), (base, false));
    }

    #[test]
    fn a_real_proposal_can_be_focused_with_the_mouse_and_keyboard_without_rebuilding_terrain() {
        use eframe::egui::{self, Event, Key, Modifiers, PointerButton};
        let (world, area) = inlet();
        let mut search = crate::shore::Intent::ReedBed.search(&area).unwrap();
        let proposals = loop {
            if let Some(parts) = search.step(&world, &area).unwrap() {
                break parts;
            }
        };
        let mut map = FieldMap::default();
        let ctx = egui::Context::default();
        let mut time = 0.;
        let mut frame = |events, revision, selected| {
            time += 0.1;
            let mut action = None;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(210., 136.))),
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        action = map.show(
                            ui,
                            &world,
                            &area,
                            revision,
                            &[(&proposals[0], selected)],
                            None,
                        );
                    });
                },
            );
            let marker = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.job.text == "1" => {
                        Some(Rect::from_min_size(t.pos, t.galley.size()).center())
                    }
                    _ => None,
                })
                .unwrap();
            (action, marker, map.raster.as_ref().unwrap().texture.id())
        };
        let (_, pos, id) = frame(vec![], 0, true);
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(pos), button(true)], 0, false);
        assert_eq!(frame(vec![button(false)], 0, false), (Some(0), pos, id));
        let enter = Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(frame(vec![enter], 0, true), (Some(0), pos, id));
        assert_ne!(frame(vec![], 1, true).2, id);
    }

    #[test]
    fn neighboring_build_cells_get_separate_numbered_targets_inside_the_board() {
        let board = Rect::from_min_size(Pos2::ZERO, vec2(150., 104.));
        for anchor in [board.center(), pos2(1., 1.), board.right_bottom()] {
            let pins = pins((0..7).map(|i| anchor + vec2(i as f32 * 0.1, 0.)), board);
            for (i, pin) in pins.iter().enumerate() {
                assert!(board.shrink(RADIUS).contains(pin.label));
                assert!(pin_rect(pin.label).contains(pin.label));
                assert!(pins[..i].iter().all(|prev| !pin_rect(prev.label)
                    .intersect(pin_rect(pin.label))
                    .is_positive()));
            }
        }
    }
}
