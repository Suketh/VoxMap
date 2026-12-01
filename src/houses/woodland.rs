use super::{preset_house, House};
use crate::{
    building::{self, offset, Plan, Spot, SUB},
    presets::Preset,
    terrain::{woodland_at, woodland_context},
    world::{Command, World},
};

/// Read-only until an edit is committed. A forest stroke stores no build columns.
#[derive(Clone)]
pub(crate) struct WoodlandSelection {
    pub house: House,
    source: Spot,
    columns: Plan,
}

pub(super) fn other_tree_at(w: &World, p: Spot, except: Option<Spot>) -> bool {
    if Some((p.0.div_euclid(SUB), p.1.div_euclid(SUB))) == except {
        return false;
    }
    let (x, y) = building::center(p);
    woodland_at(w, x, y, 1. / 16.).is_some()
}

impl WoodlandSelection {
    pub fn occupied(&self) -> impl Iterator<Item = Spot> + '_ {
        self.columns
            .keys()
            .map(|&(x, y)| offset(self.house.door, x, y, self.house.turn))
    }

    pub fn hit(w: &World, x: f32, y: f32, step: f32) -> Option<Self> {
        woodland_at(w, x, y, step)?;
        let (gx, gy) = (x.floor() as i32, y.floor() as i32);
        let (terrain, profile, shore) = woodland_context(w, gx, gy)?;
        let preset = Preset::WoodlandTree {
            source: [u16::try_from(gx).ok()?, u16::try_from(gy).ok()?],
            terrain,
            profile,
            shore: (shore.clamp(0., 1.) * 255.).round() as u8,
        };
        let mut house = preset_house(preset, (gx * SUB + 8, gy * SUB + 8), 0);
        house.floor = house.ground_floor(w);
        let mut columns = Plan::new();
        for dy in 0..SUB {
            for dx in 0..SUB {
                let (x, y) = building::center((gx * SUB + dx, gy * SUB + dy));
                if let Some(column) = woodland_at(w, x, y, 1. / 16.) {
                    columns.insert((dx - 8, dy - 8), Some(column));
                }
            }
        }
        (!columns.is_empty()).then_some(Self {
            house,
            source: (gx, gy),
            columns,
        })
    }

    pub fn copy_object(w: &World, h: &House) -> Option<Self> {
        if !matches!(h.preset, Some(Preset::WoodlandTree { .. })) {
            return None;
        }
        let columns = h
            .cells()
            .filter_map(|p| {
                let mut c = w.build.get(0, p).filter(|c| c.owner == h.id)?;
                c.owner = 0;
                Some((h.local(p), Some(c)))
            })
            .collect();
        Some(Self {
            house: h.clone(),
            source: (h.door.0.div_euclid(SUB), h.door.1.div_euclid(SUB)),
            columns,
        })
    }

    pub fn plan(
        &self,
        w: &World,
        door: Spot,
        turn: i32,
        moving: bool,
    ) -> Result<(House, Plan), &'static str> {
        let mut next = self.house.clone();
        next.door = door;
        next.turn = turn.rem_euclid(4);
        next.check_ground(w)?;
        let mut plan = Plan::new();
        for (&(dx, dy), &column) in &self.columns {
            let q = offset(door, dx, dy, next.turn);
            if w.build.get(0, q).is_some_and(|c| !c.is_path()) {
                return Err("Här står redan ett objekt.");
            }
            if other_tree_at(w, q, moving.then_some(self.source)) {
                return Err("Här växer redan ett träd.");
            }
            plan.insert(q, column);
        }
        Ok((next, plan))
    }

    pub fn move_to(
        &self,
        w: &mut World,
        door: Spot,
        turn: i32,
    ) -> Result<Option<(u32, Command)>, &'static str> {
        if door == self.house.door && turn.rem_euclid(4) == self.house.turn {
            return Ok(None);
        }
        let (mut object, mut plan) = self.plan(w, door, turn, true)?;
        let removed = self
            .remove(w)
            .ok_or("Trädet finns inte längre på platsen.")?;
        w.install_house(&mut object, &mut plan, &Plan::new());
        let id = object.id;
        let placed = Command::Houses(w.build.apply(plan), vec![], vec![object], None);
        Ok(Some((id, Command::Batch(vec![removed, placed]))))
    }

    pub fn remove(&self, w: &mut World) -> Option<Command> {
        w.suppress_woodland(self.source.0, self.source.1)
    }
}
