use crate::building::{
    self, offset, Brush, Column, HouseKind, Material, Plan, Settings, Spot, VillageStyle, FOLLOW,
    SUB,
};
use crate::world::{Command, Village, World, MAX_HEIGHT};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct House {
    pub id: u32,
    /// Grid vertex at the midpoint of the two door cells' outside edge.
    pub door: Spot,
    pub turn: i32,
    pub long: bool,
    pub slate: bool,
    #[serde(default)]
    pub style: VillageStyle,
    #[serde(default)]
    pub kind: HouseKind,
    pub floor: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub underneath: Vec<(Spot, Column)>,
}

impl House {
    fn door_offset(turn: i32) -> Spot {
        [(1, 6), (-5, 1), (0, -5), (6, 0)][turn.rem_euclid(4) as usize]
    }
    fn at(
        center: Spot,
        turn: i32,
        slate: bool,
        long: bool,
        style: VillageStyle,
    ) -> Self {
        Self::with_kind(
            center,
            turn,
            slate,
            if long {
                HouseKind::Longhouse
            } else {
                HouseKind::Cottage
            },
            style,
        )
    }
    fn with_kind(
        center: Spot,
        turn: i32,
        slate: bool,
        kind: HouseKind,
        style: VillageStyle,
    ) -> Self {
        let (x, y) = Self::door_offset(turn);
        Self {
            id: 0,
            door: (center.0 + x, center.1 + y),
            turn: turn.rem_euclid(4),
            slate,
            long: kind == HouseKind::Longhouse,
            style,
            kind,
            floor: 0,
            underneath: vec![],
        }
    }
    pub fn stamp_center(door: Spot, turn: i32) -> Spot {
        let (x, y) = Self::door_offset(turn);
        (door.0 - x, door.1 - y)
    }
    pub fn center(&self) -> Spot {
        Self::stamp_center(self.door, self.turn)
    }
    pub fn half_width(&self) -> i32 {
        if self.long {
            11
        } else {
            8
        }
    }
    pub fn cells(&self) -> impl Iterator<Item = Spot> {
        let p = self.center();
        let turn = self.turn;
        let end = self.half_width();
        (-6..=6).flat_map(move |y| (-end..=end).map(move |x| offset(p, x, y, turn)))
    }
    pub fn local(&self, p: Spot) -> Spot {
        let c = self.center();
        offset((0, 0), p.0 - c.0, p.1 - c.1, -self.turn)
    }
    pub fn contains(&self, p: Spot) -> bool {
        let (x, y) = self.local(p);
        x.abs() <= self.half_width() && y.abs() <= 6
    }
    pub fn live(&self, w: &World) -> bool {
        self.cells()
            .any(|p| w.build.get(0, p).is_some_and(|c| c.owner == self.id))
    }
    fn ground_floor(&self, w: &World) -> u16 {
        let end = self.half_width() - 1;
        [(-end, -5), (end, -5), (end, 5), (-end, 5), (0, 0)]
            .into_iter()
            .map(|(x, y)| {
                let (x, y) = building::center(offset(self.center(), x, y, self.turn));
                (w.surface(x, y).0 * 16.).round() as u16
            })
            .max()
            .unwrap()
    }
    fn background(&self, p: Spot) -> Option<Column> {
        self.underneath.iter().find(|e| e.0 == p).map(|e| e.1)
    }
    pub fn validate(&self, w: &World) -> bool {
        let (width, height) = (w.base.level.w as i32 * SUB, w.base.level.h as i32 * SUB);
        self.id != 0
            && (0..4).contains(&self.turn)
            && self.floor <= MAX_HEIGHT as u16 * 16
            && (0..width).contains(&self.door.0)
            && (0..height).contains(&self.door.1)
            && self
                .cells()
                .all(|p| (0..width).contains(&p.0) && (0..height).contains(&p.1))
            && self.underneath.len() <= 299
            && self.underneath.iter().all(|&(p, c)| {
                (0..width).contains(&p.0)
                    && (0..height).contains(&p.1)
                    && self.contains(p)
                    && c.valid()
                    && c.is_path()
            })
    }
}

pub fn layout(s: &Settings, p: Spot) -> Vec<House> {
    match s.brush {
        Brush::House => {
            let kind = if s.longhouse && s.house_kind == HouseKind::Cottage {
                HouseKind::Longhouse
            } else {
                s.house_kind
            };
            vec![House::with_kind(p, s.turn, s.slate, kind, s.style)]
        }
        Brush::Village => building::village_slots(s.village_size)
            .iter()
            .enumerate()
            .map(|(i, &(x, y, kind))| {
                House::with_kind(
                    offset(p, x, y, s.turn),
                    s.turn + if y > 0 { 2 } else { 0 },
                    s.slate ^ (i % 3 == 2),
                    kind,
                    s.style,
                )
            })
            .collect(),
        _ => vec![],
    }
}

impl World {
    pub fn uncovered(&self, p: Spot) -> Option<Column> {
        self.build
            .get(0, p)
            .and_then(|c| self.houses.get(&c.owner))
            .and_then(|h| h.background(p))
    }
    fn house_id(&self) -> u32 {
        self.houses
            .last_key_value()
            .and_then(|(id, _)| id.checked_add(1))
            .unwrap_or_else(|| (1..).find(|id| !self.houses.contains_key(id)).unwrap())
    }
    pub fn place_stamp(
        &mut self,
        s: &Settings,
        p: Spot,
        mut plan: Plan,
        marker: Option<Village>,
    ) -> Command {
        let mut houses = layout(s, p);
        if houses.is_empty() {
            return Command::Build(self.build.apply(plan), marker);
        }
        let roads = if s.brush == Brush::Village {
            building::village_roads_sized(p, s.turn, s.village_size)
        } else {
            Plan::new()
        };
        let resolved_style = s.style.resolve(self, p.0.div_euclid(SUB), p.1.div_euclid(SUB));
        for h in &mut houses {
            h.id = self.house_id();
            h.style = resolved_style;
            h.floor = h.ground_floor(self);
            for q in h.cells() {
                if let Some(Some(c)) = plan.get_mut(&q) {
                    c.owner = h.id;
                    if let Some(under) = roads
                        .get(&q)
                        .copied()
                        .flatten()
                        .or_else(|| self.build.get(0, q))
                    {
                        h.underneath.push((q, under));
                    }
                }
            }
            self.houses.insert(h.id, h.clone());
        }
        Command::Houses(self.build.apply(plan), vec![], houses, marker)
    }
    /// Build both halves of the move before writing any columns, including overlapping moves.
    pub fn house_plan(
        &self,
        id: u32,
        door: Spot,
        turn: i32,
        slate: bool,
    ) -> Result<(House, Plan), &'static str> {
        let old = self.houses.get(&id).ok_or("Välj ett hus.")?;
        let mut next = House {
            door,
            turn: turn.rem_euclid(4),
            slate,
            underneath: vec![],
            ..old.clone()
        };
        let moving = door != old.door || next.turn != old.turn;
        if moving && next.cells().any(|p| !building::dry(self, p)) {
            return Err("Hela huset behöver ligga på torr mark.");
        }
        if moving {
            next.floor = next.ground_floor(self);
        }
        let mut plan = Plan::new();
        let mut destination = Vec::new();
        for p in old.cells() {
            let Some(mut c) = self.build.get(0, p).filter(|c| c.owner == id) else {
                continue;
            };
            let (lx, ly) = old.local(p);
            let q = offset(next.center(), lx, ly, next.turn);
            let background = match self.build.get(0, q) {
                Some(other) if other.owner == id => old.background(q),
                Some(other) if other.is_path() => Some(other),
                Some(_) => return Err("Här står redan ett träd, en mur eller en byggnad."),
                None => None,
            };
            if let Some(b) = background {
                next.underneath.push((q, b));
            }
            if c.floor != FOLLOW {
                c.floor = (i32::from(c.floor) + i32::from(next.floor) - i32::from(old.floor))
                    .clamp(0, i32::from(MAX_HEIGHT) * 16) as u16;
            }
            if old.slate != slate
                && matches!(c.cap, Material::Tile | Material::Slate)
                && c.floor != FOLLOW
            {
                c.cap = if slate {
                    Material::Slate
                } else {
                    Material::Tile
                };
            }
            plan.insert(p, old.background(p));
            destination.push((q, Some(c)));
        }
        if destination.is_empty() {
            return Err("Huset har tagits bort.");
        }
        plan.extend(destination);
        Ok((next, plan))
    }
    pub fn edit_house(
        &mut self,
        id: u32,
        door: Spot,
        turn: i32,
        slate: bool,
    ) -> Result<Option<Command>, &'static str> {
        let old = self.houses.get(&id).ok_or("Välj ett hus.")?;
        if (old.door, old.turn, old.slate) == (door, turn.rem_euclid(4), slate) {
            return Ok(None);
        }
        let (next, plan) = self.house_plan(id, door, turn, slate)?;
        let before = self.houses.insert(id, next.clone()).unwrap();
        Ok(Some(Command::Houses(
            self.build.apply(plan),
            vec![before],
            vec![next],
            None,
        )))
    }
    pub fn restyle_house(
        &mut self,
        id: u32,
        style: VillageStyle,
    ) -> Result<Option<Command>, &'static str> {
        let old = self.houses.get(&id).ok_or("Välj ett hus.")?.clone();
        let style = style.resolve(
            self,
            old.center().0.div_euclid(SUB),
            old.center().1.div_euclid(SUB),
        );
        if old.style == style {
            return Ok(None);
        }
        let mut plan = Plan::new();
        building::house_with_kind(
            &mut plan,
            self,
            old.center(),
            old.turn,
            old.slate,
            old.kind,
            style,
        );
        for (q, col) in &mut plan {
            if let Some(c) = col {
                c.owner = id;
                if c.floor != FOLLOW {
                    c.floor = old.floor;
                }
            } else {
                *col = old.background(*q);
            }
        }
        let mut next = old.clone();
        next.style = style;
        self.houses.insert(id, next.clone());
        Ok(Some(Command::Houses(
            self.build.apply(plan),
            vec![old],
            vec![next],
            None,
        )))
    }

    /// Old projects have no object IDs. Match the door pair, roof and chimney against
    /// the original stamp and leave unrelated hand-built columns untouched.
    pub fn recognize_houses(&mut self) {
        let mut doors: Vec<_> = self
            .build
            .cells()
            .iter()
            .filter(|(_, c)| c.side == Material::Door && c.owner == 0 && c.floor != FOLLOW)
            .map(|(&p, _)| p)
            .collect();
        doors.sort_unstable();
        for p in doors {
            let Some(door) = self.build.get(0, p).filter(|c| c.owner == 0) else {
                continue;
            };
            'turns: for turn in 0..4 {
                let center = offset(p, 0, -5, turn);
                if !self
                    .build
                    .get(0, offset(p, 1, 0, turn))
                    .is_some_and(|c| c.side == Material::Door && c.floor == door.floor)
                {
                    continue;
                }
                // The longer template has the same interior as a cottage.
                for long in [true, false] {
                    let slate = door.cap == Material::Slate;
                    let mut h = House::at(center, turn, slate, long, VillageStyle::Medieval);
                    let mut stamp = Plan::new();
                    building::house(&mut stamp, self, center, turn, slate, long);
                    let matches: Vec<_> = stamp
                        .iter()
                        .filter_map(|(&q, s)| {
                            let c = self.build.get(0, q)?;
                            let expected = Column {
                                floor: door.floor,
                                ..(*s)?
                            };
                            (c == expected).then_some((q, c))
                        })
                        .collect();
                    if matches.len() * 100 < stamp.len() * 94
                        || !matches.iter().any(|(_, c)| c.cap == Material::Stone)
                    {
                        continue;
                    }
                    h.id = self.house_id();
                    h.floor = door.floor;
                    self.build.apply(
                        matches
                            .into_iter()
                            .map(|(q, c)| (q, Some(Column { owner: h.id, ..c })))
                            .collect(),
                    );
                    self.houses.insert(h.id, h);
                    break 'turns;
                }
            }
        }
    }
}
