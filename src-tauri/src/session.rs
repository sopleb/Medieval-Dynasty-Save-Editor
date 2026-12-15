//! The open save: its property tree, undo/redo as recorded value swaps, and the view.

use crate::discovery::mtime_ms;
use crate::gvas::{self, Body, Gvas, Seg, Value};
use crate::model::{self, ListKey, Player, Village};
use crate::tree;
use serde::Serialize;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, String>;

const UNDO_CAP: usize = 500;
const NAME_MAX_CHARS: usize = 40;

#[derive(Clone, Debug)]
struct Change {
    path: Vec<Seg>,
    before: Value,
    after: Value,
}

#[derive(Clone, Debug)]
struct Edit {
    label: String,
    /// Consecutive edits with the same key (dragging a slider, typing) collapse into one.
    key: Option<String>,
    changes: Vec<Change>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SaveView {
    pub path: String,
    pub file: String,
    pub save_name: String,
    pub game_version: String,
    pub multiplayer: bool,
    pub saved_at: u64,
    pub revision: u32,
    pub players: Vec<Player>,
    pub village: Village,
    pub known_items: Vec<String>,
    pub changes: Vec<String>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub disk_changed: bool,
}

pub struct Session {
    pub path: PathBuf,
    pub file: String,
    /// The file as last read from or written to disk.
    pub disk_bytes: Vec<u8>,
    pub gvas: Gvas,
    undo: Vec<Edit>,
    redo: Vec<Edit>,
    pub revision: u32,
    /// Set by the file watcher when the file on disk no longer matches `disk_bytes`.
    pub disk_changed: bool,
}

/// Parses a save and proves it rebuilds byte for byte before anything may edit it.
pub fn load(bytes: &[u8]) -> Result<Gvas> {
    let g = gvas::parse(bytes).map_err(|e| format!("This file couldn't be read as an Unreal save: {e}."))?;
    if !g.class_name.contains("SAVE_Game") {
        return Err(format!(
            "This isn't a Medieval Dynasty world save (it is a {}). Open a Save…/Autosave… file, not a _Label or settings file.",
            g.class_name.rsplit('.').next().unwrap_or(&g.class_name)
        ));
    }
    if g.write() != bytes {
        return Err("Reeve can read this save but can't rebuild it exactly, so it won't edit it. Nothing was changed.".into());
    }
    Ok(g)
}

fn str_top(g: &Gvas, key: &str) -> String {
    match gvas::find_short(&g.props, key).map(|p| &p.value) {
        Some(Value::Str(s)) => s.s.clone(),
        _ => String::new(),
    }
}

fn set_at(g: &mut Gvas, path: &[Seg], v: Value) -> Result<Value> {
    if path.is_empty() {
        let Value::Struct(Body::Props(p)) = v else {
            return Err("Internal error: the root must be a property list.".into());
        };
        return Ok(Value::Struct(Body::Props(std::mem::replace(&mut g.props, p))));
    }
    let slot = g.get_mut(path).ok_or("That value no longer exists in the save.")?;
    if std::mem::discriminant(slot) != std::mem::discriminant(&v) {
        return Err("Internal error: an edit tried to change a value's type.".into());
    }
    Ok(std::mem::replace(slot, v))
}

impl Session {
    pub fn open(path: &Path) -> Result<Session> {
        let bytes = std::fs::read(path).map_err(|e| format!("Couldn't read {}: {e}.", path.display()))?;
        Session::from_bytes(path, bytes)
    }

    pub fn from_bytes(path: &Path, bytes: Vec<u8>) -> Result<Session> {
        let gvas = load(&bytes)?;
        Ok(Session {
            path: path.to_path_buf(),
            file: path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default(),
            disk_bytes: bytes,
            gvas,
            undo: Vec::new(),
            redo: Vec::new(),
            revision: 0,
            disk_changed: false,
        })
    }

    pub fn is_dirty(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Applies `sets` as one undoable edit. On any failure nothing changes.
    pub fn apply(&mut self, label: impl Into<String>, key: Option<String>, sets: Vec<(Vec<Seg>, Value)>) -> Result<()> {
        let mut done: Vec<Change> = Vec::new();
        for (path, after) in sets {
            match set_at(&mut self.gvas, &path, after.clone()) {
                Ok(before) => done.push(Change { path, before, after }),
                Err(e) => {
                    for c in done.into_iter().rev() {
                        let _ = set_at(&mut self.gvas, &c.path, c.before);
                    }
                    return Err(e);
                }
            }
        }
        done.retain(|c| c.before != c.after);
        if done.is_empty() {
            return Ok(());
        }
        let label = label.into();
        if let (Some(k), Some(last)) = (&key, self.undo.last_mut())
            && self.redo.is_empty()
            && last.key.as_ref() == Some(k)
            && last.changes.len() == done.len()
            && last.changes.iter().zip(&done).all(|(a, b)| a.path == b.path)
        {
            for (a, b) in last.changes.iter_mut().zip(done) {
                a.after = b.after;
            }
            last.label = label;
            if last.changes.iter().all(|c| c.before == c.after) {
                self.undo.pop();
            }
            return Ok(());
        }
        self.undo.push(Edit { label, key, changes: done });
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
        Ok(())
    }

    pub fn undo(&mut self) -> Result<()> {
        let e = self.undo.pop().ok_or("Nothing to undo.")?;
        for c in e.changes.iter().rev() {
            set_at(&mut self.gvas, &c.path, c.before.clone())?;
        }
        self.redo.push(e);
        Ok(())
    }

    pub fn redo(&mut self) -> Result<()> {
        let e = self.redo.pop().ok_or("Nothing to redo.")?;
        for c in &e.changes {
            set_at(&mut self.gvas, &c.path, c.after.clone())?;
        }
        self.undo.push(e);
        Ok(())
    }

    pub fn discard(&mut self) -> Result<()> {
        self.gvas = load(&self.disk_bytes)?;
        self.undo.clear();
        self.redo.clear();
        Ok(())
    }

    pub fn build(&self) -> Vec<u8> {
        self.gvas.write()
    }

    /// After a successful write: the written bytes become the baseline.
    pub fn rebase(&mut self, bytes: Vec<u8>) {
        self.disk_bytes = bytes;
        self.undo.clear();
        self.redo.clear();
        self.disk_changed = false;
        self.revision += 1;
    }

    pub fn view(&self) -> SaveView {
        let g = &self.gvas;
        let fulls = model::fulls(g);
        SaveView {
            path: self.path.to_string_lossy().into_owned(),
            file: self.file.clone(),
            save_name: str_top(g, "UserSaveName").or_if_empty(self.file.trim_end_matches(".sav")),
            game_version: str_top(g, "Version"),
            multiplayer: matches!(gvas::find_short(&g.props, "IsMultiSave").map(|p| &p.value), Some(Value::Bool(true))),
            saved_at: mtime_ms(&self.path),
            revision: self.revision,
            players: model::players_with(g, &fulls),
            village: model::village_with(g, &fulls),
            known_items: model::known_item_ids(g),
            changes: self.undo.iter().map(|e| e.label.clone()).collect(),
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            disk_changed: self.disk_changed,
        }
    }

    // ---------- edits used by the pages ----------

    fn player_name(&self, index: usize) -> String {
        ListKey::Player { index }.describe(&self.gvas)
    }

    pub fn set_player_name(&mut self, index: usize, name: &str) -> Result<()> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > NAME_MAX_CHARS {
            return Err(format!("A name needs 1 to {NAME_MAX_CHARS} characters."));
        }
        let path = model::player_path(&self.gvas, index, &["Name"])?;
        let Some(Value::Text(t)) = self.gvas.get(&path) else {
            return Err("This player's name isn't stored as text.".into());
        };
        let mut t = t.clone();
        if !t.set(name) {
            return Err("This player's name can't be edited.".into());
        }
        let old = self.player_name(index);
        self.apply(
            format!("{old}: renamed to {name}"),
            Some(format!("p{index}.name")),
            vec![(path, Value::Text(t))],
        )
    }

    pub fn set_stat(&mut self, index: usize, key: &str, value: f64) -> Result<()> {
        let (_, label) = model::STATS
            .iter()
            .find(|(k, _)| *k == key)
            .ok_or_else(|| format!("Unknown stat {key}."))?;
        let v = value.clamp(0.0, 1.0) as f32;
        let path = model::player_path(&self.gvas, index, &["Stats", key])?;
        let who = self.player_name(index);
        self.apply(
            format!("{who}: {label} {}%", (v * 100.0).round()),
            Some(format!("p{index}.stat.{key}")),
            vec![(path, Value::Float(v))],
        )
    }

    /// `field` is `level`, `xp` or `points`.
    pub fn set_skill(&mut self, index: usize, code: &str, field: &str, value: f64) -> Result<()> {
        let (_, name) = model::SKILLS
            .iter()
            .find(|(c, _)| *c == code)
            .ok_or_else(|| format!("Unknown skill {code}."))?;
        let who = self.player_name(index);
        let (suffix, v, label) = match field {
            "level" => {
                let l = (value.round() as i32).clamp(1, model::SKILL_MAX_LEVEL);
                ("L", Value::Int(l), format!("{who}: {name} level {l}"))
            }
            "xp" => {
                let x = value.max(0.0) as f32;
                ("P", Value::Float(x), format!("{who}: {name} XP {}", x.round()))
            }
            "points" => {
                let p = (value.round() as i32).clamp(0, 999);
                ("Pt", Value::Int(p), format!("{who}: {name} skill points {p}"))
            }
            _ => return Err(format!("Unknown skill field {field}.")),
        };
        let path = model::player_path(&self.gvas, index, &["Skills", &format!("{code}_{suffix}")])?;
        self.apply(label, Some(format!("p{index}.skill.{code}.{field}")), vec![(path, v)])
    }

    pub fn set_talent(&mut self, index: usize, code: &str, slot: usize, value: i32) -> Result<()> {
        let at = model::SKILLS
            .iter()
            .position(|(c, _)| *c == code)
            .ok_or_else(|| format!("Unknown skill {code}."))?;
        let tree = model::TALENT_TREES[at];
        let mut path = model::player_path(&self.gvas, index, &["Talents", tree])?;
        let Some(Value::Array { items, .. }) = self.gvas.get(&path) else {
            return Err("Talents aren't stored as a list here.".into());
        };
        if slot >= items.len() {
            return Err(format!("{} has {} talents.", model::SKILLS[at].1, items.len()));
        }
        path.push(Seg::Idx(slot as u32));
        let who = self.player_name(index);
        let v = value.clamp(0, 10);
        self.apply(
            format!("{who}: {} talent {} at rank {v}", model::SKILLS[at].1, slot + 1),
            Some(format!("p{index}.talent.{code}.{slot}")),
            vec![(path, Value::Int(v))],
        )
    }

    fn list(&self, key: ListKey) -> Result<(Vec<Seg>, Vec<String>)> {
        let path = key.path(&self.gvas)?;
        let v = self.gvas.get(&path).ok_or("This item list is missing from the save.")?;
        let list = model::string_list(v).ok_or("This item list isn't in the expected format.")?;
        Ok((path, list.into_iter().map(str::to_string).collect()))
    }

    fn write_list(&mut self, path: Vec<Seg>, lines: Vec<String>, label: String, merge: Option<String>) -> Result<()> {
        let Some(Value::Array { inner, items }) = self.gvas.get(&path) else {
            return Err("This item list is missing from the save.".into());
        };
        // Keep each existing FString's encoding; new lines get a fresh one.
        let template = items.first().cloned();
        let new_items = lines
            .into_iter()
            .enumerate()
            .map(|(i, l)| match items.get(i).or(template.as_ref()) {
                Some(Value::Str(f)) => Value::Str(f.with(l)),
                _ => Value::Str(gvas::FStr::new(l)),
            })
            .collect();
        let v = Value::Array {
            inner: inner.clone(),
            items: new_items,
        };
        self.apply(label, merge, vec![(path, v)])
    }

    fn check_line(line: &str, player: bool) -> Result<()> {
        let t: Vec<&str> = line.split(' ').collect();
        let want = if player { 11 } else { 8 };
        if t.len() != want {
            return Err(format!(
                "An item line here has {want} space-separated fields (id, count, then {} numbers).",
                want - 2
            ));
        }
        if t[0].is_empty() || !t[0].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err("The item id may only contain letters, digits and _.".into());
        }
        if t[1..].iter().any(|x| x.parse::<i64>().is_err()) {
            return Err("Every field after the item id must be a whole number.".into());
        }
        Ok(())
    }

    /// Changes one stack. `count` 0 removes it.
    pub fn edit_item(
        &mut self,
        key: ListKey,
        index: usize,
        count: Option<i64>,
        condition: Option<i64>,
        line: Option<String>,
    ) -> Result<()> {
        let player = key.is_player();
        let (path, mut lines) = self.list(key)?;
        let cur = lines.get(index).ok_or("That item is no longer in the list.")?.clone();
        let id = cur.split(' ').next().unwrap_or("").to_string();
        let whose = key.describe(&self.gvas);
        let mut next = cur.clone();
        let mut what = Vec::new();
        if let Some(l) = line {
            let l = l.split_whitespace().collect::<Vec<_>>().join(" ");
            Self::check_line(&l, player)?;
            next = l;
            what.push("edited".to_string());
        }
        if let Some(c) = count {
            if c <= 0 {
                lines.remove(index);
                return self.write_list(path, lines, format!("{whose}: removed {}", crate::data::display_name(&id)), None);
            }
            let c = c.min(1_000_000_000);
            next = model::with_field(&next, 1, c);
            what.push(format!("×{}", model::amount(&id, c)));
        }
        if let Some(q) = condition {
            let q = q.clamp(0, 1_000_000);
            next = model::with_field(&next, model::condition_field(player), q);
            what.push(format!("condition {q}"));
        }
        lines[index] = next;
        self.write_list(
            path,
            lines,
            format!("{whose}: {} {}", crate::data::display_name(&id), what.join(", ")),
            Some(format!("item.{key:?}.{index}")),
        )
    }

    pub fn remove_item(&mut self, key: ListKey, index: usize) -> Result<()> {
        self.edit_item(key, index, Some(0), None, None)
    }

    /// Adds `count` of `id`, stacking onto an existing unequipped stack of the same id.
    pub fn add_item(&mut self, key: ListKey, id: &str, count: i64) -> Result<()> {
        let id = id.trim();
        if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
            return Err("Item ids contain only letters, digits and _ (for example Coin or IronAxe).".into());
        }
        if count <= 0 {
            return Err("Add at least one.".into());
        }
        let player = key.is_player();
        let (path, mut lines) = self.list(key)?;
        let whose = key.describe(&self.gvas);
        // Only stack onto a stack that is already yours, or the new items would count as stolen.
        let existing = lines.iter().position(|l| {
            let it = model::parse_item(0, l, player);
            it.id == id && !it.equipped && it.owner == 0
        });
        match existing {
            Some(i) => {
                let it = model::parse_item(i, &lines[i], player);
                lines[i] = model::with_field(&lines[i], 1, (it.count + count).min(1_000_000_000));
            }
            None => lines.push(model::new_line(&self.gvas, id, count, player)),
        }
        self.write_list(
            path,
            lines,
            format!("{whose}: added {} {}", model::amount(id, count), crate::data::display_name(id)),
            None,
        )
    }

    /// Sets every stack whose new condition is known (from other villages' stock) to exactly that.
    /// Returns how many stacks changed.
    pub fn repair_all(&mut self, key: ListKey) -> Result<usize> {
        let player = key.is_player();
        let (path, mut lines) = self.list(key)?;
        let fulls = model::fulls(&self.gvas);
        let at = model::condition_field(player);
        let mut n = 0;
        for l in lines.iter_mut() {
            let it = model::parse_item(0, l, player);
            if let (Some(c), Some(full)) = (it.condition, fulls.get(&it.id))
                && c != *full
            {
                *l = model::with_field(l, at, *full);
                n += 1;
            }
        }
        if n == 0 {
            return Ok(0);
        }
        let whose = key.describe(&self.gvas);
        self.write_list(
            path,
            lines,
            format!("{whose}: repaired {n} item{}", if n == 1 { "" } else { "s" }),
            None,
        )?;
        Ok(n)
    }

    /// Makes every stack yours (owner 0), so none shows as stolen. Returns how many changed.
    pub fn clear_stolen(&mut self, key: ListKey) -> Result<usize> {
        let player = key.is_player();
        let (path, mut lines) = self.list(key)?;
        let at = model::owner_field(player);
        let mut n = 0;
        for l in lines.iter_mut() {
            if model::parse_item(0, l, player).owner != 0 {
                *l = model::with_field(l, at, 0);
                n += 1;
            }
        }
        if n == 0 {
            return Ok(0);
        }
        let whose = key.describe(&self.gvas);
        self.write_list(
            path,
            lines,
            format!("{whose}: {n} stolen item{} made yours", if n == 1 { "" } else { "s" }),
            None,
        )?;
        Ok(n)
    }

    /// Sets the total in game coins (689.0), on the first Coin stack (adding one if needed).
    /// The save keeps coins in tenths.
    pub fn set_coins(&mut self, index: usize, coins: f64) -> Result<()> {
        let key = ListKey::Player { index };
        let (path, mut lines) = self.list(key)?;
        if !coins.is_finite() {
            return Err("Coins must be a number.".into());
        }
        let coins = ((coins * model::unit_of("Coin") as f64).round() as i64).clamp(0, 1_000_000_000);
        let mut first = None;
        let mut i = 0;
        while i < lines.len() {
            if model::parse_item(i, &lines[i], true).id == "Coin" {
                if first.is_none() {
                    first = Some(i);
                    i += 1;
                } else {
                    lines.remove(i);
                }
            } else {
                i += 1;
            }
        }
        match first {
            Some(f) if coins == 0 => {
                lines.remove(f);
            }
            Some(f) => lines[f] = model::with_field(&lines[f], 1, coins),
            None if coins > 0 => lines.push(model::new_line(&self.gvas, "Coin", coins, true)),
            None => {}
        }
        let who = self.player_name(index);
        self.write_list(
            path,
            lines,
            format!("{who}: coins {}", model::amount("Coin", coins)),
            Some(format!("p{index}.coins")),
        )
    }

    /// Affection of NPC `npc` toward a player (`net_id`), or the single-player value when `None`.
    pub fn set_affection(&mut self, npc: usize, net_id: Option<&str>, value: i32) -> Result<()> {
        let sets = crate::relations::affection_sets(&self.gvas, npc, net_id, value)?;
        let name = crate::relations::npc_name(&self.gvas, npc);
        let v = value.clamp(0, crate::relations::AFFECTION_MAX);
        let key = format!("aff.{npc}.{}", net_id.unwrap_or("sp"));
        self.apply(format!("{name}: affection {v}"), Some(key), sets)
    }

    pub fn set_mood(&mut self, npc: usize, value: f32) -> Result<()> {
        if !value.is_finite() {
            return Err("Mood must be a number.".into());
        }
        let v = value.clamp(0.0, crate::relations::MOOD_MAX);
        let path = crate::relations::npc_path(&self.gvas, npc, &["Mood"])?;
        let name = crate::relations::npc_name(&self.gvas, npc);
        self.apply(
            format!("{name}: mood {v}"),
            Some(format!("mood.{npc}")),
            vec![(path, Value::Float(v))],
        )
    }

    pub fn set_reputation(&mut self, value: i64) -> Result<()> {
        let v = value.clamp(0, i32::MAX as i64) as i32;
        let path = model::top_path(&self.gvas, &["DynastyReputation"])?;
        self.apply(
            format!("Dynasty reputation {v}"),
            Some("reputation".into()),
            vec![(path, Value::Int(v))],
        )
    }

    pub fn set_technology(&mut self, slot: usize, value: i64) -> Result<()> {
        let path = model::top_path(&self.gvas, &["Technology", "Points"])?;
        let Some(Value::Str(f)) = self.gvas.get(&path) else {
            return Err("Technology points aren't in the expected format.".into());
        };
        let mut parts: Vec<String> = f.s.split(' ').map(str::to_string).collect();
        if slot >= parts.len() || parts.iter().any(|p| p.parse::<i64>().is_err()) {
            return Err("Technology points aren't in the expected format.".into());
        }
        let v = value.clamp(0, 1_000_000_000);
        parts[slot] = v.to_string();
        let f = f.with(parts.join(" "));
        let name = model::TECH_TYPES.get(slot).copied().unwrap_or("Technology");
        self.apply(
            format!("{name} technology points {v}"),
            Some(format!("tech.{slot}")),
            vec![(path, Value::Str(f))],
        )
    }

    pub fn set_time(&mut self, field: &str, value: i64) -> Result<()> {
        let (key, lo, hi, label) = match field {
            "year" => ("Year", 1, 999, "Year"),
            "day" => ("Day", 1, 999, "Day"),
            "hour" => ("Hour", 0, 23, "Hour"),
            "minute" => ("Minute", 0, 59, "Minute"),
            _ => return Err(format!("Unknown time field {field}.")),
        };
        let v = value.clamp(lo, hi) as i32;
        let path = model::top_path(&self.gvas, &["Time", key])?;
        self.apply(format!("{label} {v}"), Some(format!("time.{field}")), vec![(path, Value::Int(v))])
    }

    pub fn set_setting(&mut self, key: &str, value: f64) -> Result<()> {
        let (_, label, _) = model::SETTINGS
            .iter()
            .find(|(k, _, _)| *k == key)
            .ok_or_else(|| format!("Unknown setting {key}."))?;
        let mut sets = Vec::new();
        let mut shown = String::new();
        for name in [key.to_string(), model::twin(key)] {
            let Ok(path) = model::top_path(&self.gvas, &[&name]) else {
                continue;
            };
            let v = match self.gvas.get(&path) {
                Some(Value::Bool(_)) => {
                    shown = if value != 0.0 { "on".into() } else { "off".into() };
                    Value::Bool(value != 0.0)
                }
                Some(Value::Float(_)) => {
                    let f = value.clamp(0.0, 1000.0) as f32;
                    shown = format!("{f}");
                    Value::Float(f)
                }
                Some(Value::Int(_)) => {
                    let i = value.round().clamp(1.0, 1000.0) as i32;
                    shown = i.to_string();
                    Value::Int(i)
                }
                _ => continue,
            };
            sets.push((path, v));
        }
        if sets.is_empty() {
            return Err(format!("This save has no {label} setting."));
        }
        self.apply(format!("{label}: {shown}"), Some(format!("setting.{key}")), sets)
    }

    /// Any value, by path, from the All values page.
    pub fn set_value(&mut self, path: Vec<Seg>, text: &str) -> Result<()> {
        let v = tree::parse_edit(&self.gvas, &path, text)?;
        let label = format!("{} = {}", trail(&path), tree::display(&v).unwrap_or_default());
        let key = format!("value.{path:?}");
        self.apply(label, Some(key), vec![(path, v)])
    }

    /// Loads a backup's content as one pending edit.
    pub fn restore(&mut self, bytes: &[u8], label: &str) -> Result<()> {
        let g = load(bytes)?;
        self.apply(
            format!("Restored backup {label}"),
            None,
            vec![(Vec::new(), Value::Struct(Body::Props(g.props)))],
        )
    }
}

/// `IronAxe` → `Iron axe`, `Potion_Heal1` → `Potion heal 1`.
pub fn pretty(id: &str) -> String {
    let mut out = String::new();
    let mut prev: Option<char> = None;
    for c in id.chars() {
        if c == '_' {
            out.push(' ');
            prev = Some(' ');
            continue;
        }
        if let Some(p) = prev
            && p != ' '
            && ((c.is_uppercase() && p.is_lowercase()) || (c.is_ascii_digit() && !p.is_ascii_digit()))
        {
            out.push(' ');
        }
        out.push(if out.is_empty() { c } else { c.to_ascii_lowercase() });
        prev = Some(c);
    }
    out
}

fn trail(path: &[Seg]) -> String {
    path.iter()
        .filter_map(|s| match s {
            Seg::Name(n) if n == "@v" || n == "@k" => None,
            Seg::Name(n) => Some(gvas::short_name(n).to_string()),
            Seg::Idx(i) => Some(format!("[{i}]")),
        })
        .collect::<Vec<_>>()
        .join(" › ")
}

trait OrIfEmpty {
    fn or_if_empty(self, d: &str) -> String;
}
impl OrIfEmpty for String {
    fn or_if_empty(self, d: &str) -> String {
        if self.is_empty() { d.to_string() } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Option<(PathBuf, Vec<u8>)> {
        let dir = std::env::var_os("MD_SAVES")?;
        let p = PathBuf::from(dir).join("Autosave1_Ox.sav");
        let b = std::fs::read(&p).ok()?;
        Some((p, b))
    }

    #[test]
    fn pretty_ids() {
        assert_eq!(pretty("IronAxe"), "Iron axe");
        assert_eq!(pretty("Potion_Heal1"), "Potion heal 1");
        assert_eq!(pretty("Coin"), "Coin");
    }

    #[test]
    fn edits_round_trip_and_undo() {
        let Some((p, bytes)) = sample() else { return };
        let mut s = Session::from_bytes(&p, bytes.clone()).unwrap();
        let v = s.view();
        assert!(v.multiplayer);
        assert_eq!(v.players.len(), 2);
        let before_coins = v.players[0].coins;

        s.set_coins(0, 1234.5).unwrap();
        // Two steps that merge into one edit, ending on a level the save doesn't already have.
        let lv = if v.players[0].skills[0].level >= 5 { 2 } else { 7 };
        s.set_skill(0, "E", "level", (lv + 1) as f64).unwrap();
        s.set_skill(0, "E", "level", lv as f64).unwrap();
        s.set_stat(1, "Health", 1.0).unwrap();
        s.set_reputation(99999).unwrap();
        s.set_technology(0, 500000).unwrap();
        s.set_setting("DaysPerSeason", 12.0).unwrap();
        s.add_item(ListKey::Resources, "Plank", 50).unwrap();
        let v = s.view();
        assert_eq!(v.changes.len(), 7, "{:?}", v.changes);
        assert!(v.changes[0].ends_with("coins 1234.5"), "{}", v.changes[0]);
        assert_eq!(v.players[0].coins, 1234.5);
        assert!(
            v.players[0].inventory.iter().any(|i| i.line.starts_with("Coin 12345 ")),
            "stored in tenths"
        );
        assert_eq!(v.players[0].skills[0].level, lv);
        assert_eq!(v.village.reputation, Some(99999));
        assert!(v.village.villagers < 50, "only your own villagers: {}", v.village.villagers);

        // The edited tree writes, reparses and keeps the edits; everything else is untouched.
        let out = s.build();
        let g2 = load(&out).unwrap();
        assert_eq!(model::players(&g2)[0].coins, 1234.5);
        assert_eq!(model::players(&g2)[1].stats[0].value, 1.0);
        let st = model::village(&g2);
        assert_eq!(st.technology.unwrap()[0], 500000);
        assert!(st.settings.iter().any(|x| x.key == "DaysPerSeason" && x.value == 12.0));
        assert!(st.resource_storage.unwrap().iter().any(|i| i.id == "Plank" && i.count >= 50));

        while s.view().can_undo {
            s.undo().unwrap();
        }
        assert_eq!(s.build(), bytes, "undoing everything restores the original bytes");
        assert_eq!(s.view().players[0].coins, before_coins);
        s.redo().unwrap();
        assert_eq!(s.view().players[0].coins, 1234.5);
    }

    #[test]
    fn tree_edit_and_search() {
        let Some((p, bytes)) = sample() else { return };
        let mut s = Session::from_bytes(&p, bytes).unwrap();
        let hits = tree::search(&s.gvas, "DynastyReputation");
        let h = hits
            .iter()
            .find(|h| h.node.label == "DynastyReputation" && h.trail.is_empty())
            .unwrap();
        s.set_value(h.node.edit_path.clone().unwrap(), "4242").unwrap();
        assert_eq!(s.view().village.reputation, Some(4242));
        let top = tree::children(&s.gvas, &[]).unwrap();
        let players = top.iter().find(|n| n.label == PLAYERS_LABEL).unwrap();
        let kids = tree::children(&s.gvas, &players.path).unwrap();
        assert_eq!(kids.len(), 2);
        let fields = tree::children(&s.gvas, &kids[0].path).unwrap();
        let pos = fields.iter().find(|n| n.label == "Pos").unwrap();
        s.set_value(pos.edit_path.clone().unwrap(), "1, 2, 3").unwrap();
        assert!(tree::parse_edit(&s.gvas, &pos.path, "1, 2").is_err());
        assert!(s.set_value(h.node.path.clone(), "nope").is_err());
        let out = s.build();
        assert!(load(&out).is_ok());
    }

    const PLAYERS_LABEL: &str = model::PLAYERS;

    #[test]
    fn added_items_are_yours_and_new() {
        let Some((p, bytes)) = sample() else { return };
        let mut s = Session::from_bytes(&p, bytes).unwrap();
        let fulls = model::fulls(&s.gvas);
        // Something only other villages hold, so the template comes from a foreign line.
        let foreign = fulls
            .keys()
            .find(|id| !s.view().players[0].inventory.iter().any(|i| &i.id == *id))
            .unwrap()
            .clone();
        s.add_item(ListKey::Player { index: 0 }, &foreign, 3).unwrap();
        let v = s.view();
        let it = v.players[0].inventory.iter().find(|i| i.id == foreign).unwrap();
        assert_eq!(it.owner, 0, "{}", it.line);
        assert_eq!(it.condition, fulls.get(&foreign).copied());
        assert!(!it.equipped);
        s.add_item(ListKey::Resources, &foreign, 2).unwrap();
        let st = s.view().village.resource_storage.unwrap();
        assert_eq!(st.iter().find(|i| i.id == foreign).unwrap().owner, 0);
    }

    #[test]
    fn clear_stolen_makes_items_yours() {
        let Some((p, bytes)) = sample() else { return };
        let mut s = Session::from_bytes(&p, bytes).unwrap();
        let key = ListKey::Player { index: 0 };
        let path = key.path(&s.gvas).unwrap();
        // Mark one stack as another village's, then clear it.
        let Some(Value::Array { items, .. }) = s.gvas.get(&path) else {
            panic!()
        };
        let Value::Str(f) = &items[0] else { panic!() };
        let stolen = model::with_field(&f.s, 10, 3);
        s.edit_item(key, 0, None, None, Some(stolen)).unwrap();
        assert_eq!(s.view().players[0].inventory[0].owner, 3);
        assert!(s.clear_stolen(key).unwrap() >= 1);
        assert!(s.view().players[0].inventory.iter().all(|i| i.owner == 0));
    }

    #[test]
    fn repair_all_sets_full_condition() {
        let Some((p, bytes)) = sample() else { return };
        let mut s = Session::from_bytes(&p, bytes).unwrap();
        let key = ListKey::Player { index: 0 };
        s.repair_all(key).unwrap();
        let v = s.view();
        let inv = &v.players[0].inventory;
        assert!(
            inv.iter().all(|i| i.full.is_none() || i.condition == i.full),
            "every known item is at its new value"
        );
        assert_eq!(s.repair_all(key).unwrap(), 0, "nothing left to repair");
    }

    #[test]
    fn tree_walks_maps_and_nested_arrays() {
        let Some((p, bytes)) = sample() else { return };
        let s = Session::from_bytes(&p, bytes).unwrap();
        let top = tree::children(&s.gvas, &[]).unwrap();
        let mut visited = 0;
        // Walk three levels down every container at the top, so every path the UI can produce resolves.
        fn walk(g: &crate::gvas::Gvas, path: &[Seg], depth: usize, visited: &mut usize) {
            let kids = tree::children(g, path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            for k in kids.iter().take(3) {
                *visited += 1;
                if let Some(ep) = &k.edit_path {
                    assert!(g.get(ep).is_some(), "edit path {ep:?} resolves");
                }
                if k.children.is_some() && depth < 3 {
                    walk(g, &k.path, depth + 1, visited);
                }
            }
        }
        for n in top.iter().filter(|n| n.children.is_some()) {
            walk(&s.gvas, &n.path, 0, &mut visited);
        }
        assert!(visited > 100);
        let hits = tree::search(&s.gvas, "IronAxe");
        assert!(!hits.is_empty());
    }

    #[test]
    fn restore_is_undoable() {
        let Some((p, bytes)) = sample() else { return };
        let mut s = Session::from_bytes(&p, bytes.clone()).unwrap();
        s.set_reputation(1).unwrap();
        s.restore(&bytes, "test").unwrap();
        assert_eq!(s.build(), bytes);
        s.undo().unwrap();
        assert_eq!(s.view().village.reputation, Some(1));
    }
}
