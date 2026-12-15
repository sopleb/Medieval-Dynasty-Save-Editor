//! What the pages show, read from the property tree, and the paths edits write to.
//!
//! Field meanings come from `docs/FORMAT.md`. Values the editor doesn't model stay reachable
//! through the All values page.

use crate::gvas::{Body, Gvas, Prop, Seg, Text, Value, find_short, props_of, seg_name, short_name};
use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, String>;

pub const PLAYERS: &str = "Multi_PlayersData";
pub const RESOURCE_STORAGE: &str = "ResourceStorage_Data";
pub const FOOD_STORAGE: &str = "FoodStorage_Data";

/// Skill code in the save (`E_L`, `E_P`, `E_Pt`) and its in-game name.
pub const SKILLS: [(&str, &str); 6] = [
    ("E", "Extraction"),
    ("H", "Hunting"),
    ("F", "Farming"),
    ("D", "Diplomacy"),
    ("S", "Survival"),
    ("C", "Crafting"),
];
pub const SKILL_MAX_LEVEL: i32 = 10;

/// Stored units per item. Coins are kept in tenths: `Coin 6890` is 689.0 coins in game.
pub fn unit_of(id: &str) -> i64 {
    if id == "Coin" { 10 } else { 1 }
}

/// A stored count in the game's units: `6890` Coin → `689.0`, `12` Plank → `12`.
pub fn amount(id: &str, raw: i64) -> String {
    let u = unit_of(id);
    if u == 1 {
        raw.to_string()
    } else {
        format!("{:.1}", raw as f64 / u as f64)
    }
}

/// `Talents` arrays, in the same order as `SKILLS`.
pub const TALENT_TREES: [&str; 6] = [
    "ExtractionTalents",
    "HuntingTalents",
    "FarmingTalents",
    "DiplomacyTalents",
    "SurvivalTalents",
    "CraftingTalents",
];

/// `Technology.Points` holds four numbers; the game has these four technology types.
pub const TECH_TYPES: [&str; 4] = ["Building", "Production", "Farming", "Survival"];

/// Player needs stored as 0..1 fractions.
pub const STATS: [(&str, &str); 4] = [("Health", "Health"), ("Stamina", "Stamina"), ("Food", "Food"), ("Water", "Water")];

/// World settings shown on the Village page. Pairs with an `_OnSeasonChange` twin are written
/// together, so the value the game applies at the next season matches.
pub const SETTINGS: [(&str, &str, &str); 16] = [
    ("XPGainMultiplier", "XP gain", "x"),
    ("TechnologyGainMultiplier", "Technology gain", "x"),
    ("DynastyReputationGainMultiplier", "Reputation gain", "x"),
    ("DaysPerSeason", "Days per season", "days"),
    ("NPCNeeds_FoodMultiplier", "Villager food needs", "x"),
    ("NPCNeeds_WaterMultiplier", "Villager water needs", "x"),
    ("NPCNeeds_WoodMultiplier", "Villager wood needs", "x"),
    ("BanditsDamageMultiplier", "Bandit damage", "x"),
    ("AnimalsHPMultiplier", "Animal health", "x"),
    ("AnimalsDamageMultiplier", "Animal damage", "x"),
    ("WeaponDurabilityMultiplier", "Weapon wear", "x"),
    ("ArmorDurabilityMultiplier", "Armour wear", "x"),
    ("UnlimitedWeight", "Unlimited carry weight", ""),
    ("FastCrafting", "Fast crafting", ""),
    ("FastBuilding", "Fast building", ""),
    ("StopSpoilForDroppedItems", "Dropped items don't spoil", ""),
];

pub fn twin(setting: &str) -> String {
    format!("{setting}_OnSeasonChange")
}

// ---------- view types (src/lib/api/types.ts) ----------

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
    pub code: String,
    pub name: String,
    pub level: i32,
    pub xp: f32,
    pub points: i32,
    pub talents: Vec<i32>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    pub key: String,
    pub label: String,
    pub value: f32,
}

/// One line of an inventory string list: `<id> <count> <fields…>`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub index: usize,
    pub id: String,
    /// As stored; divide by `unit` for what the game shows.
    pub count: i64,
    /// Stored units per item (10 for coins, which are kept in tenths).
    pub unit: i64,
    /// 0–1000; for tools and clothes this is durability.
    pub condition: Option<i64>,
    pub equipped: bool,
    pub line: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub index: usize,
    pub name: String,
    pub id: String,
    pub sex: String,
    pub age: f32,
    /// In game units (689.0), not the stored tenths.
    pub coins: f64,
    pub stats: Vec<Stat>,
    pub skills: Vec<Skill>,
    pub inventory: Vec<Item>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    pub key: String,
    pub label: String,
    pub unit: String,
    /// "bool", "float" or "int".
    pub kind: String,
    pub value: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GameTime {
    pub year: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Village {
    pub reputation: Option<i32>,
    pub technology: Option<Vec<i64>>,
    pub time: Option<GameTime>,
    pub settings: Vec<Setting>,
    pub villagers: usize,
    pub buildings: usize,
    pub animals: usize,
    pub resource_storage: Option<Vec<Item>>,
    pub food_storage: Option<Vec<Item>>,
}

// ---------- reading ----------

fn get_short<'a>(props: &'a [Prop], short: &str) -> Option<&'a Value> {
    find_short(props, short).map(|p| &p.value)
}

fn as_f64(v: &Value) -> Option<f64> {
    Some(match v {
        Value::Int(x) => *x as f64,
        Value::Int64(x) => *x as f64,
        Value::UInt32(x) => *x as f64,
        Value::Float(x) => *x as f64,
        Value::Double(x) => *x,
        Value::Bool(b) => *b as u8 as f64,
        Value::Byte(b) => *b as f64,
        _ => return None,
    })
}

fn int(props: &[Prop], short: &str) -> Option<i32> {
    match get_short(props, short)? {
        Value::Int(x) => Some(*x),
        _ => None,
    }
}

fn float(props: &[Prop], short: &str) -> Option<f32> {
    match get_short(props, short)? {
        Value::Float(x) => Some(*x),
        _ => None,
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// `E_Sex::NewEnumerator1` → `NewEnumerator1`; the game names its enumerators this way.
fn enum_tail(s: &str) -> &str {
    s.rsplit("::").next().unwrap_or(s)
}

pub fn string_list(v: &Value) -> Option<Vec<&str>> {
    match v {
        Value::Array { inner: None, items } => items
            .iter()
            .map(|i| match i {
                Value::Str(s) => Some(s.s.as_str()),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

/// Player lines have 11 fields, storage lines 8 (no equip flag or quick slot).
pub fn parse_item(index: usize, line: &str, player: bool) -> Item {
    let t: Vec<&str> = line.split(' ').collect();
    let num = |i: usize| t.get(i).and_then(|x| x.parse::<i64>().ok());
    let (cond_at, equipped) = if player { (9, num(3) == Some(1)) } else { (6, false) };
    let id = t.first().copied().unwrap_or("").to_string();
    Item {
        index,
        unit: unit_of(&id),
        id,
        count: num(1).unwrap_or(0),
        condition: num(cond_at),
        equipped,
        line: line.to_string(),
    }
}

pub fn items_of(v: &Value, player: bool) -> Option<Vec<Item>> {
    Some(
        string_list(v)?
            .into_iter()
            .enumerate()
            .map(|(i, l)| parse_item(i, l, player))
            .collect(),
    )
}

pub fn player_list(g: &Gvas) -> Vec<&[Prop]> {
    match g.get(&[Seg::Name(PLAYERS.into())]) {
        Some(Value::Array { items, .. }) => items.iter().filter_map(props_of).collect(),
        _ => Vec::new(),
    }
}

fn text_of(v: Option<&Value>) -> String {
    match v {
        Some(Value::Text(t)) => t.display().unwrap_or("").to_string(),
        Some(Value::Str(s)) => s.s.clone(),
        _ => String::new(),
    }
}

fn player(index: usize, p: &[Prop]) -> Player {
    let stats_p = get_short(p, "Stats").and_then(props_of).unwrap_or(&[]);
    let skills_p = get_short(p, "Skills").and_then(props_of).unwrap_or(&[]);
    let talents_p = get_short(p, "Talents").and_then(props_of).unwrap_or(&[]);
    let inventory = get_short(p, "EQ_Data").and_then(|v| items_of(v, true)).unwrap_or_default();
    let coins = inventory.iter().filter(|i| i.id == "Coin").map(|i| i.count).sum::<i64>() as f64 / unit_of("Coin") as f64;
    let skills = SKILLS
        .iter()
        .zip(TALENT_TREES)
        .map(|((code, name), tree)| Skill {
            code: code.to_string(),
            name: name.to_string(),
            level: int(skills_p, &format!("{code}_L")).unwrap_or(0),
            xp: float(skills_p, &format!("{code}_P")).unwrap_or(0.0),
            points: int(skills_p, &format!("{code}_Pt")).unwrap_or(0),
            talents: match get_short(talents_p, tree) {
                Some(Value::Array { items, .. }) => items.iter().map(|v| as_f64(v).unwrap_or(0.0) as i32).collect(),
                _ => Vec::new(),
            },
        })
        .collect();
    Player {
        index,
        name: text_of(get_short(p, "Name")),
        id: match get_short(p, "PlayerID") {
            Some(Value::Struct(Body::Native(b))) => hex(b),
            _ => String::new(),
        },
        sex: match get_short(p, "Sex") {
            Some(Value::Enum(e)) => match enum_tail(&e.s) {
                "NewEnumerator0" => "Male".into(),
                "NewEnumerator1" => "Female".into(),
                other => other.into(),
            },
            _ => String::new(),
        },
        age: float(p, "Age").unwrap_or(0.0),
        coins,
        stats: STATS
            .iter()
            .filter_map(|(k, l)| {
                Some(Stat {
                    key: k.to_string(),
                    label: l.to_string(),
                    value: float(stats_p, k)?,
                })
            })
            .collect(),
        skills,
        inventory,
    }
}

pub fn players(g: &Gvas) -> Vec<Player> {
    player_list(g).into_iter().enumerate().map(|(i, p)| player(i, p)).collect()
}

fn count_of(g: &Gvas, key: &str) -> usize {
    match g.get(&[Seg::Name(key.into())]) {
        Some(Value::Array { items, .. }) => items.len(),
        _ => 0,
    }
}

pub fn village(g: &Gvas) -> Village {
    let top = &g.props;
    let technology = get_short(top, "Technology")
        .and_then(props_of)
        .and_then(|t| match get_short(t, "Points") {
            Some(Value::Str(s)) => s.s.split(' ').map(|x| x.parse::<i64>().ok()).collect::<Option<Vec<_>>>(),
            _ => None,
        });
    let time = get_short(top, "Time").and_then(props_of).and_then(|t| {
        Some(GameTime {
            year: int(t, "Year")?,
            day: int(t, "Day")?,
            hour: int(t, "Hour")?,
            minute: int(t, "Minute")?,
        })
    });
    let settings = SETTINGS
        .iter()
        .filter_map(|(k, label, unit)| {
            let v = &find_short(top, k)?.value;
            let kind = match v {
                Value::Bool(_) => "bool",
                Value::Float(_) => "float",
                Value::Int(_) => "int",
                _ => return None,
            };
            Some(Setting {
                key: k.to_string(),
                label: label.to_string(),
                unit: unit.to_string(),
                kind: kind.into(),
                value: as_f64(v)?,
            })
        })
        .collect();
    Village {
        reputation: int(top, "DynastyReputation"),
        technology,
        time,
        settings,
        villagers: count_of(g, "NPCs"),
        buildings: count_of(g, "Buildings"),
        animals: count_of(g, "Animals"),
        resource_storage: get_short(top, RESOURCE_STORAGE).and_then(|v| items_of(v, false)),
        food_storage: get_short(top, FOOD_STORAGE).and_then(|v| items_of(v, false)),
    }
}

/// Every item id that appears in an inventory or storage anywhere in the save, sorted.
pub fn known_item_ids(g: &Gvas) -> Vec<String> {
    let mut ids = std::collections::BTreeSet::new();
    fn walk(props: &[Prop], ids: &mut std::collections::BTreeSet<String>) {
        for p in props {
            let s = short_name(&p.name);
            let listy = s.ends_with("EQ_Data") || s.ends_with("Storage_Data") || s == "QuestInventory" || s.contains("Inventory");
            if listy && let Some(list) = string_list(&p.value) {
                for l in list {
                    if let Some(id) = l.split(' ').next()
                        && !id.is_empty()
                        && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    {
                        ids.insert(id.to_string());
                    }
                }
            }
            match &p.value {
                Value::Struct(Body::Props(c)) => walk(c, ids),
                Value::Array { items, .. } => {
                    for it in items {
                        if let Value::Struct(Body::Props(c)) = it {
                            walk(c, ids);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    walk(&g.props, &mut ids);
    ids.into_iter().collect()
}

// ---------- paths for edits ----------

/// Full name of the first property with this short name (blueprint members carry GUID tails).
fn seg_short(props: &[Prop], short: &str) -> Result<Seg> {
    find_short(props, short)
        .map(|p| Seg::Name(seg_name(p)))
        .ok_or_else(|| format!("This save has no {short} field."))
}

pub fn player_path(g: &Gvas, index: usize, parts: &[&str]) -> Result<Vec<Seg>> {
    let list = player_list(g);
    let mut props = *list.get(index).ok_or_else(|| format!("There is no player {}.", index + 1))?;
    let mut path = vec![Seg::Name(PLAYERS.into()), Seg::Idx(index as u32)];
    for (i, part) in parts.iter().enumerate() {
        let seg = seg_short(props, part)?;
        if i + 1 < parts.len() {
            let Seg::Name(n) = &seg else { unreachable!() };
            props = crate::gvas::find(props, n)
                .and_then(|p| props_of(&p.value))
                .ok_or_else(|| format!("{part} is not a group of fields."))?;
        }
        path.push(seg);
    }
    Ok(path)
}

pub fn top_path(g: &Gvas, parts: &[&str]) -> Result<Vec<Seg>> {
    let mut props: &[Prop] = &g.props;
    let mut path = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let seg = seg_short(props, part)?;
        if i + 1 < parts.len() {
            let Seg::Name(n) = &seg else { unreachable!() };
            props = crate::gvas::find(props, n)
                .and_then(|p| props_of(&p.value))
                .ok_or_else(|| format!("{part} is not a group of fields."))?;
        }
        path.push(seg);
    }
    Ok(path)
}

/// Which item list an inventory edit targets.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum ListKey {
    Player { index: usize },
    Resources,
    Food,
}

impl ListKey {
    pub fn is_player(self) -> bool {
        matches!(self, ListKey::Player { .. })
    }
    pub fn path(self, g: &Gvas) -> Result<Vec<Seg>> {
        match self {
            ListKey::Player { index } => player_path(g, index, &["EQ_Data"]),
            ListKey::Resources => top_path(g, &[RESOURCE_STORAGE]),
            ListKey::Food => top_path(g, &[FOOD_STORAGE]),
        }
    }
    pub fn describe(self, g: &Gvas) -> String {
        match self {
            ListKey::Player { index } => {
                let n = player_list(g).get(index).map(|p| text_of(get_short(p, "Name"))).unwrap_or_default();
                if n.is_empty() { format!("player {}", index + 1) } else { n }
            }
            ListKey::Resources => "resource storage".into(),
            ListKey::Food => "food storage".into(),
        }
    }
}

/// Rewrites one field of an item line, keeping every other token.
pub fn with_field(line: &str, at: usize, value: i64) -> String {
    let mut t: Vec<String> = line.split(' ').map(str::to_string).collect();
    if t.len() > at {
        t[at] = value.to_string();
    }
    t.join(" ")
}

pub fn condition_field(player: bool) -> usize {
    if player { 9 } else { 6 }
}

/// A new line for `id`: copies the fields of an existing line of the same kind with that id when
/// there is one (so tools keep their slot layout), otherwise the game's default for a fresh stack.
pub fn new_line(g: &Gvas, id: &str, count: i64, player: bool) -> String {
    let want = if player { 11 } else { 8 };
    let mut found: Option<String> = None;
    fn walk(props: &[Prop], id: &str, want: usize, found: &mut Option<String>) {
        for p in props {
            if found.is_some() {
                return;
            }
            if let Some(list) = string_list(&p.value) {
                for l in list {
                    let t: Vec<&str> = l.split(' ').collect();
                    if t.len() == want && t[0] == id {
                        *found = Some(l.to_string());
                        return;
                    }
                }
            }
            match &p.value {
                Value::Struct(Body::Props(c)) => walk(c, id, want, found),
                Value::Array { items, .. } => {
                    for it in items {
                        if let Value::Struct(Body::Props(c)) = it {
                            walk(c, id, want, found);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    walk(&g.props, id, want, &mut found);
    let base = match found {
        Some(l) => {
            let mut t: Vec<String> = l.split(' ').map(str::to_string).collect();
            if player {
                t[3] = "0".into(); // not equipped
                t[5] = "-1".into(); // no quick slot
            }
            t.join(" ")
        }
        None if player => format!("{id} 1 0 0 0 -1 1000 1000 0 1000 0"),
        None => format!("{id} 1 0 1000 1000 0 1000 0"),
    };
    with_field(&base, 1, count)
}

pub fn text_value(v: &Value) -> Option<&Text> {
    match v {
        Value::Text(t) => Some(t),
        _ => None,
    }
}
