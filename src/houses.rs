use crate::building::{
    self, offset, Brush, Column, Dye, HouseKind, Material, Plan, Settings, Spot, VillageStyle,
    FOLLOW, SUB,
};
use crate::world::{Command, Village, World, MAX_HEIGHT};
use serde::{Deserialize, Serialize};

mod woodland;
pub(crate) use woodland::WoodlandSelection;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct House {
    pub id: u32,
    /// Rotation and placement anchor. Houses use the threshold, library objects the stamp origin.
    pub door: Spot,
    pub turn: i32,
    pub long: bool,
    pub slate: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canopy: Option<Dye>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<crate::presets::Preset>,
    #[serde(default, skip_serializing_if = "classic")]
    pub style: VillageStyle,
    #[serde(default)]
    pub kind: HouseKind,
    pub floor: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub underneath: Vec<(Spot, Column)>,
}

fn classic(style: &VillageStyle) -> bool {
    *style == VillageStyle::Classic
}

impl House {
    fn door_offset(turn: i32) -> Spot {
        [(1, 6), (-5, 1), (0, -5), (6, 0)][turn.rem_euclid(4) as usize]
    }
    pub(crate) fn at(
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
    pub(crate) fn with_kind(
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
            canopy: None,
            preset: None,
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
        if self.preset.is_some() {
            self.door
        } else {
            Self::stamp_center(self.door, self.turn)
        }
    }
    pub fn half_width(&self) -> i32 {
        if let Some(preset) = self.preset {
            return preset.extent().0;
        }
        if self.canopy.is_some() {
            7
        } else if self.long {
            11
        } else {
            8
        }
    }
    pub fn half_depth(&self) -> i32 {
        if let Some(preset) = self.preset {
            return preset.extent().1;
        }
        if self.canopy.is_some() {
            5
        } else {
            6
        }
    }
    pub fn cells(&self) -> impl Iterator<Item = Spot> {
        let p = self.center();
        let turn = self.turn;
        let end = self.half_width();
        self.depth_range()
            .flat_map(move |y| (-end..=end).map(move |x| offset(p, x, y, turn)))
    }
    fn depth_range(&self) -> std::ops::RangeInclusive<i32> {
        self.preset.map_or_else(
            || -self.half_depth()..=self.half_depth(),
            |preset| preset.depth_range(),
        )
    }
    pub fn local(&self, p: Spot) -> Spot {
        let c = self.center();
        offset((0, 0), p.0 - c.0, p.1 - c.1, -self.turn)
    }
    pub fn contains(&self, p: Spot) -> bool {
        let (x, y) = self.local(p);
        x.abs() <= self.half_width() && self.depth_range().contains(&y)
    }
    pub fn live(&self, w: &World) -> bool {
        self.cells()
            .any(|p| w.build.get(0, p).is_some_and(|c| c.owner == self.id))
    }
    pub(crate) fn ground_floor(&self, w: &World) -> u16 {
        if self.preset.is_some_and(|p| p.spans_water()) {
            let (x, y) = building::center(self.center());
            let mut floor = w.surface(x, y).0;
            if self.preset == Some(crate::presets::Preset::ArchBridge) {
                let (x, y) =
                    building::center(offset(self.center(), 0, self.half_depth(), self.turn));
                floor = floor.max(w.surface(x, y).0);
            }
            return (floor * 16.).round() as u16;
        }
        let end = self.half_width() - 1;
        let depth = self.preset.map_or(5, |p| p.extent().1 - 1);
        [
            (-end, -depth),
            (end, -depth),
            (end, depth),
            (-end, depth),
            (0, 0),
        ]
        .into_iter()
        .map(|(x, y)| {
            let (x, y) = building::center(offset(self.center(), x, y, self.turn));
            (w.surface(x, y).0 * 16.).round() as u16
        })
        .max()
        .unwrap()
    }
    pub(crate) fn check_ground(&self, w: &World) -> Result<(), &'static str> {
        if matches!(
            self.preset,
            Some(crate::presets::Preset::WoodlandTree { .. })
        ) {
            let (width, height) = (w.base.level.w as i32 * SUB, w.base.level.h as i32 * SUB);
            if self
                .cells()
                .any(|(x, y)| !(0..width).contains(&x) || !(0..height).contains(&y))
            {
                return Err("Trädet måste rymmas på kartan.");
            }
            return building::dry(w, self.door)
                .then_some(())
                .ok_or("Trädets stam behöver stå på torr mark.");
        }
        if self.preset.is_some_and(|p| p.spans_water()) {
            let (width, height) = (w.base.level.w as i32 * SUB, w.base.level.h as i32 * SUB);
            if matches!(
                self.preset,
                Some(crate::presets::Preset::Pier | crate::presets::Preset::ArchBridge)
            ) && !building::dry(w, self.center())
            {
                return Err("Fäst objektet på stranden och rikta det ut över vattnet.");
            }
            if self.preset == Some(crate::presets::Preset::ArchBridge)
                && !building::dry(w, offset(self.center(), 0, self.half_depth(), self.turn))
            {
                return Err("Brons andra landfäste behöver nå torr mark.");
            }
            if self
                .cells()
                .any(|(x, y)| x < 0 || y < 0 || x >= width || y >= height)
            {
                return Err("Hela objektet måste rymmas på kartan.");
            }
        } else if self.cells().any(|p| !building::dry(w, p)) {
            return Err("Hela objektet behöver ligga på torr mark.");
        }
        Ok(())
    }
    fn background(&self, p: Spot) -> Option<Column> {
        self.underneath.iter().find(|e| e.0 == p).map(|e| e.1)
    }
    pub fn validate(&self, w: &World) -> bool {
        let (width, height) = (w.base.level.w as i32 * SUB, w.base.level.h as i32 * SUB);
        if let Some(crate::presets::Preset::WoodlandTree {
            source,
            terrain,
            profile,
            ..
        }) = self.preset
        {
            if source
                .into_iter()
                .any(|v| u32::from(v) >= crate::import::MAX_SIDE)
                || !(1..=100).contains(&profile.density)
                || !matches!(
                    terrain,
                    crate::import::Terrain::Forest
                        | crate::import::Terrain::Taiga
                        | crate::import::Terrain::Tree
                )
            {
                return false;
            }
        }
        self.id != 0
            && (self.canopy.is_none() || (!self.long && !self.slate))
            && (self.preset.is_none() || (!self.long && !self.slate && self.canopy.is_none()))
            && (0..4).contains(&self.turn)
            && self.floor <= MAX_HEIGHT as u16 * 16
            && (0..=width).contains(&self.door.0)
            && (0..=height).contains(&self.door.1)
            && self
                .cells()
                .all(|p| (0..width).contains(&p.0) && (0..height).contains(&p.1))
            && self.underneath.len() <= self.cells().count()
            && self.underneath.iter().all(|&(p, c)| {
                (0..width).contains(&p.0)
                    && (0..height).contains(&p.1)
                    && self.contains(p)
                    && c.valid()
                    && c.is_path()
            })
    }
}

pub fn layout(s: &Settings, p: Spot, w: &World) -> Vec<House> {
    if crate::village::applies(s) {
        return crate::village::plan(w, s, p).houses;
    }
    match s.brush {
        Brush::Library => vec![preset_house(s.preset, p, s.turn)],
        Brush::MarketStall => vec![House {
            canopy: Some(s.dye),
            ..House::at(p, s.turn, false, false, VillageStyle::Classic)
        }],
        Brush::House => {
            let kind = if s.longhouse && s.house_kind == HouseKind::Cottage {
                HouseKind::Longhouse
            } else {
                s.house_kind
            };
            vec![House::with_kind(p, s.turn, s.slate, kind, s.style)]
        }
        Brush::Village if s.classic_village() => building::VILLAGE_HOUSES
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                House::at(
                    offset(p, x, y, s.turn),
                    s.turn + if y > 0 { 2 } else { 0 },
                    s.slate ^ (i == 2),
                    i == 3,
                    VillageStyle::Classic,
                )
            })
            .collect(),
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

fn preset_house(preset: crate::presets::Preset, at: Spot, turn: i32) -> House {
    House {
        door: at,
        preset: Some(preset),
        ..House::at(at, turn, false, false, VillageStyle::Classic)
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
        let mut recipe = crate::village::applies(s).then(|| crate::village::plan(self, s, p));
        let mut houses = match &mut recipe {
            Some(village) => std::mem::take(&mut village.houses),
            None => layout(s, p, self),
        };
        if houses.is_empty() {
            return Command::Build(self.build.apply(plan), marker);
        }
        let roads = if let Some(v) = &mut recipe {
            std::mem::take(&mut v.street_cells)
        } else if s.brush == Brush::Village {
            building::stamp_roads(s, p)
        } else {
            Plan::new()
        };
        let resolved_style = s
            .style
            .resolve(self, p.0.div_euclid(SUB), p.1.div_euclid(SUB));
        for h in &mut houses {
            if h.preset.is_none() && h.canopy.is_none() {
                h.style = resolved_style;
            }
            if s.brush == Brush::Village
                && !matches!(h.kind, HouseKind::Cottage | HouseKind::Longhouse)
            {
                let mut stamp = Plan::new();
                building::house_with_kind(
                    &mut stamp,
                    self,
                    h.center(),
                    h.turn,
                    h.slate,
                    h.kind,
                    h.style,
                );
                self.install_house(h, &mut stamp, &roads);
                plan.append(&mut stamp);
            } else {
                self.install_house(h, &mut plan, &roads);
            }
        }
        let placed = Command::Houses(self.build.apply(plan), vec![], houses, marker);
        if s.brush != Brush::Village {
            return placed;
        }
        // The street plan also becomes road lines, so the map draws the
        // village's streets as clean bands like the roads between villages.
        let start = self.roads.len();
        let lines: Vec<crate::roads::Road> = match recipe {
            Some(v) => v.streets,
            None => building::stamp_streets(s, p)
                .into_iter()
                .map(|(a, b, width)| crate::roads::Road {
                    class: crate::roads::RoadClass::for_width(width),
                    width: width as f32,
                    points: vec![[a.0 as f32, a.1 as f32], [b.0 as f32, b.1 as f32]],
                    smooth: false,
                })
                .collect(),
        };
        let edits: Vec<crate::world::RoadEdit> = lines
            .into_iter()
            .enumerate()
            .map(|(k, road)| (start + k, None, Some(road)))
            .collect();
        self.roads.extend(edits.iter().filter_map(|e| e.2.clone()));
        Command::Batch(vec![placed, Command::Roads(Vec::new(), edits)])
    }
    fn install_house(&mut self, h: &mut House, plan: &mut Plan, roads: &Plan) {
        h.id = self.house_id();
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
    /// Commit the validated presets and their shared, unowned paths as one edit.
    pub(crate) fn place_preset_group(
        &mut self,
        parts: impl IntoIterator<Item = (crate::presets::Preset, Spot, i32, Plan)>,
        mut combined: Plan,
    ) -> Command {
        let mut houses = Vec::new();
        let roads = Plan::new();
        for (preset, anchor, turn, mut plan) in parts {
            let mut house = preset_house(preset, anchor, turn);
            self.install_house(&mut house, &mut plan, &roads);
            combined.append(&mut plan);
            houses.push(house);
        }
        Command::Houses(self.build.apply(combined), vec![], houses, None)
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
        if moving {
            next.check_ground(self)?;
            next.floor = next.ground_floor(self);
        }
        let mut plan = Plan::new();
        let mut destination = Vec::new();
        let roof_templates = (old.slate != slate).then(|| {
            [old.slate, slate].map(|variant| {
                let mut stamp = Plan::new();
                building::house_with_kind(
                    &mut stamp,
                    self,
                    old.center(),
                    old.turn,
                    variant,
                    old.kind,
                    old.style,
                );
                stamp
            })
        });
        for p in old.cells() {
            let Some(mut c) = self.build.get(0, p).filter(|c| c.owner == id) else {
                continue;
            };
            let (lx, ly) = old.local(p);
            let q = offset(next.center(), lx, ly, next.turn);
            if moving
                && matches!(
                    next.preset,
                    Some(crate::presets::Preset::WoodlandTree { .. })
                )
                && woodland::other_tree_at(self, q, None)
            {
                return Err("Här växer redan ett träd.");
            }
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
            if let Some([before, after]) = &roof_templates {
                if let (Some(Some(from)), Some(Some(to))) = (before.get(&p), after.get(&p)) {
                    if c.floor != FOLLOW && c.cap == from.cap {
                        c.cap = to.cap;
                    }
                }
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
    pub fn delete_house(&mut self, id: u32) -> Result<Command, &'static str> {
        let old = self.houses.remove(&id).ok_or("Välj ett hus.")?;
        let mut plan = Plan::new();
        for q in old.cells() {
            if self.build.get(0, q).is_some_and(|c| c.owner == id) {
                plan.insert(q, old.background(q));
            }
        }
        Ok(Command::Houses(
            self.build.apply(plan),
            vec![old],
            Vec::new(),
            None,
        ))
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
        if old.preset.is_some() || old.canopy.is_some() {
            return Err("Byggnadsstilen gäller vanliga hus.");
        }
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
        plan.retain(|&q, col| {
            let Some(existing) = self
                .build
                .get(0, q)
                .filter(|c| c.owner == id && c.floor != FOLLOW)
            else {
                return false;
            };
            if let Some(c) = col {
                c.owner = id;
                c.floor = existing.floor;
            }
            true
        });
        if !old.live(self) {
            return Err("Huset har tagits bort.");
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

    pub fn dye_canopy(&mut self, id: u32, dye: Dye) -> Option<Command> {
        let stall = self.houses.get_mut(&id)?;
        let old_dye = stall.canopy?;
        if old_dye == dye {
            return None;
        }
        let plan = stall
            .cells()
            .filter_map(|p| {
                let c = self.build.get(0, p)?;
                (c.owner == id && c.cap == old_dye.material()).then_some((
                    p,
                    Some(Column {
                        cap: dye.material(),
                        ..c
                    }),
                ))
            })
            .collect();
        let before = stall.clone();
        stall.canopy = Some(dye);
        Some(Command::Houses(
            self.build.apply(plan),
            vec![before],
            vec![stall.clone()],
            None,
        ))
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
                    let mut h = House::at(center, turn, slate, long, VillageStyle::Classic);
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
