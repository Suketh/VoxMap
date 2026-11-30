use crate::{
    building::noise,
    import::Terrain,
    world::{Edit, Stroke, World, MAX_HEIGHT},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Raise,
    Lower,
    Flatten,
    Smooth,
    Terrace,
}
impl Mode {
    pub const ALL: [Self; 5] = [
        Self::Raise,
        Self::Lower,
        Self::Flatten,
        Self::Smooth,
        Self::Terrace,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Raise => "Höj",
            Self::Lower => "Sänk",
            Self::Flatten => "Plana ut",
            Self::Smooth => "Jämna till",
            Self::Terrace => "Terrassera",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Operation {
    Shape(Mode),
    Lake,
    Biome(Option<Terrain>),
}

#[derive(Clone, Copy)]
pub struct Brush {
    pub radius: f32,
    pub strength: u8,
    pub target: u8,
    pub step: u8,
    pub hardness: f32,
    pub square: bool,
}
impl Default for Brush {
    fn default() -> Self {
        Self {
            radius: 14.,
            strength: 18,
            target: 12,
            step: 6,
            hardness: 0.,
            square: false,
        }
    }
}
impl Brush {
    fn weight(&self, dx: f32, dy: f32) -> Option<f32> {
        let d = if self.square {
            dx.abs().max(dy.abs())
        } else {
            dx.hypot(dy)
        } / self.radius;
        if d > 1. {
            return None;
        }
        let edge = ((d - self.hardness) / (1. - self.hardness).max(f32::EPSILON)).max(0.);
        Some(1. - edge * edge)
    }
}

impl World {
    // Neighbours touched earlier in the same stroke must contribute their original height.
    fn smooth_height(&self, stroke: &Stroke, x: i32, y: i32, height: u8) -> u8 {
        let level = &self.base.level;
        let mut sum = 0;
        let mut count = 0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (px, py) = (x + dx, y + dy);
                let base = level.get(px, py);
                if !base.land() {
                    continue;
                }
                let i = py as usize * level.w + px as usize;
                let cell = stroke.original.get(&i).map_or_else(
                    || Edit::from(self.cell(px, py)),
                    |e| e.unwrap_or_else(|| base.into()),
                );
                if !cell.lake {
                    let weight = (2 - dx.abs()) * (2 - dy.abs());
                    sum += weight * i32::from(cell.height);
                    count += weight;
                }
            }
        }
        if count == 0 {
            height
        } else {
            ((sum + count / 2) / count) as u8
        }
    }

    pub fn dab(&mut self, stroke: &mut Stroke, center: [f32; 2], brush: Brush, op: Operation) {
        let [cx, cy] = center;
        let (w, h) = (self.base.level.w, self.base.level.h);
        if matches!(op, Operation::Lake) && stroke.lake_level.is_none() {
            let c = self.cell(cx.floor() as i32, cy.floor() as i32);
            if c.land() {
                stroke.lake_level = Some(if c.lake {
                    c.height
                } else {
                    c.height.saturating_sub(2).max(1)
                });
            }
        }
        let radius = brush.radius;
        for y in
            ((cy - radius).floor() as i32).max(0)..=((cy + radius).floor() as i32).min(h as i32 - 1)
        {
            for x in ((cx - radius).floor() as i32).max(0)
                ..=((cx + radius).floor() as i32).min(w as i32 - 1)
            {
                let Some(weight) = brush.weight(x as f32 + 0.5 - cx, y as f32 + 0.5 - cy) else {
                    continue;
                };
                let i = y as usize * w + x as usize;
                let base = self.base.level.cells[i];
                if !base.land() {
                    continue;
                }
                let current = self.edits.get(&i).copied();
                let original = stroke
                    .original
                    .get(&i)
                    .copied()
                    .unwrap_or(current)
                    .unwrap_or_else(|| base.into());
                let live = current.unwrap_or_else(|| base.into());
                let mut edit = original;
                match op {
                    Operation::Lake => {
                        if self
                            .villages
                            .iter()
                            .any(|v| v.x == x as u32 && v.y == y as u32)
                        {
                            continue;
                        }
                        edit.height = *stroke
                            .lake_level
                            .get_or_insert(original.height.saturating_sub(2).max(1));
                        edit.lake = true;
                    }
                    Operation::Biome(kind) => {
                        if original.lake {
                            continue;
                        }
                        // A fixed threshold per terrain cell gives repeatable feathered edges.
                        let sample = (noise(x, y) >> 8) as f32 / 16_777_216.;
                        if sample >= weight {
                            continue;
                        }
                        edit.biome = kind;
                    }
                    Operation::Shape(mode) => {
                        if original.lake && mode != Mode::Raise {
                            continue;
                        }
                        let bottom = original.height;
                        let target: i16 = match mode {
                            Mode::Raise => i16::from(bottom) + i16::from(brush.strength),
                            Mode::Lower => i16::from(bottom) - i16::from(brush.strength),
                            Mode::Flatten => brush.target.into(),
                            Mode::Smooth => self.smooth_height(stroke, x, y, bottom).into(),
                            Mode::Terrace => {
                                let step = brush.step.max(1) as u16;
                                (((u16::from(bottom) + step / 2) / step * step)
                                    .min(u16::from(MAX_HEIGHT)))
                                    as i16
                            }
                        };
                        let delta = f32::from(target) - f32::from(bottom);
                        edit.height = (f32::from(bottom) + (delta * weight).round())
                            .clamp(0., f32::from(MAX_HEIGHT))
                            as u8;
                        if edit.height.abs_diff(bottom) <= live.height.abs_diff(bottom) {
                            continue;
                        }
                        edit.lake = false;
                    }
                }
                let after = (edit != Edit::from(base)).then_some(edit);
                if after != current {
                    stroke.original.entry(i).or_insert(current);
                    self.set(i, after);
                }
            }
        }
    }
}
