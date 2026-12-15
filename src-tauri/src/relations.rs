//! Villagers and other NPCs: who they are, their families, and how much each player is liked.
//!
//! Affection in a multiplayer save is kept per player in four parallel arrays on each NPC:
//! `CoopAffections[i]` belongs to `Dialogue.InteractedNetIDs[i]`, alongside
//! `Dialogue.CoopTalkChAffection[i]` and `Dialogue.CoopSmallTalks[i]`. Single player uses `Affection`.

use crate::gvas::{FStr, Gvas, Prop, Seg, Tag, Value, find_short, props_of, seg_name};
use crate::model::{float, get_short, int, text_of};
use serde::Serialize;
use std::collections::HashMap;

pub type Result<T> = std::result::Result<T, String>;

pub const NPCS: &str = "NPCs";
pub const AFFECTION_MAX: i32 = 100;
pub const MOOD_MAX: f32 = 100.0;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRef {
    /// `<steamid>_+_|<eos id>` as the save stores it.
    pub net_id: String,
    pub steam_id: String,
    /// Steam name when the account has logged in on this machine.
    pub label: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NpcRef {
    pub index: usize,
    pub name: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub npc: NpcRef,
    /// 0..1, as the game rates the match.
    pub match_score: f32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Npc {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub female: bool,
    pub age: f32,
    /// 0 your village, 1 no village, 3.. other villages (same numbers as item ownership).
    pub village: i32,
    pub mood: f32,
    /// Single-player affection.
    pub affection: i32,
    /// Multiplayer affection by player net id; players who never talked to this NPC are absent.
    pub coop: HashMap<String, i32>,
    pub partner: Option<NpcRef>,
    pub mother: Option<NpcRef>,
    pub father: Option<NpcRef>,
    pub siblings: Vec<NpcRef>,
    pub children: Vec<NpcRef>,
    pub candidates: Vec<Candidate>,
    pub pregnant: bool,
    pub story: bool,
    pub vendor: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Relations {
    pub multiplayer: bool,
    pub players: Vec<PlayerRef>,
    pub npcs: Vec<Npc>,
}

fn npc_list(g: &Gvas) -> Vec<&[Prop]> {
    match get_short(&g.props, NPCS) {
        Some(Value::Array { items, .. }) => items.iter().filter_map(props_of).collect(),
        _ => Vec::new(),
    }
}

fn str_of(props: &[Prop], short: &str) -> String {
    match get_short(props, short) {
        Some(Value::Str(s)) => s.s.clone(),
        _ => String::new(),
    }
}

fn strs_of(props: &[Prop], short: &str) -> Vec<String> {
    match get_short(props, short) {
        Some(Value::Array { items, .. }) => items
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn ints_of(props: &[Prop], short: &str) -> Vec<i32> {
    match get_short(props, short) {
        Some(Value::Array { items, .. }) => items
            .iter()
            .map(|v| match v {
                Value::Int(x) => *x,
                _ => 0,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn bool_of(props: &[Prop], short: &str) -> bool {
    matches!(get_short(props, short), Some(Value::Bool(true)))
}

fn byte_of(props: &[Prop], short: &str) -> i32 {
    match get_short(props, short) {
        Some(Value::Byte(b)) => *b as i32,
        Some(Value::Int(i)) => *i,
        _ => 0,
    }
}

fn dialogue(props: &[Prop]) -> &[Prop] {
    get_short(props, "Dialogue").and_then(props_of).unwrap_or(&[])
}

/// The last `n` characters (not bytes: the id comes from the save and may hold any text).
fn last_chars(s: &str, n: usize) -> String {
    let skip = s.chars().count().saturating_sub(n);
    s.chars().skip(skip).collect()
}

fn steam_part(net_id: &str) -> String {
    net_id.split("_+_").next().unwrap_or(net_id).to_string()
}

/// Every player net id in the save: the session list, then any that only appear on NPCs.
fn net_ids(g: &Gvas, npcs: &[&[Prop]]) -> Vec<String> {
    let mut out: Vec<String> = match get_short(&g.props, "PlayerUniqueNetIDs") {
        Some(Value::Set { items }) => items
            .iter()
            .filter_map(|v| match v {
                Value::Str(s) => Some(s.s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    for n in npcs {
        for id in strs_of(dialogue(n), "InteractedNetIDs") {
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

pub fn relations(g: &Gvas, accounts: &HashMap<String, String>) -> Relations {
    let list = npc_list(g);
    let by_id: HashMap<String, usize> = list.iter().enumerate().map(|(i, n)| (str_of(n, "NPC_ID"), i)).collect();
    let names: Vec<String> = list.iter().map(|n| text_of(get_short(n, "Name"))).collect();
    let refer = |id: &str| -> Option<NpcRef> {
        let &index = by_id.get(id)?;
        Some(NpcRef {
            index,
            name: names[index].clone(),
        })
    };
    let refs = |ids: Vec<String>| -> Vec<NpcRef> { ids.iter().filter_map(|id| refer(id)).collect() };
    let players = net_ids(g, &list)
        .into_iter()
        .map(|net_id| {
            let steam_id = steam_part(&net_id);
            let label = accounts
                .get(&steam_id)
                .cloned()
                .unwrap_or_else(|| format!("Player …{}", last_chars(&steam_id, 4)));
            PlayerRef { net_id, steam_id, label }
        })
        .collect();
    let npcs = list
        .iter()
        .enumerate()
        .map(|(index, n)| {
            let d = dialogue(n);
            let coop = strs_of(d, "InteractedNetIDs")
                .into_iter()
                .zip(ints_of(n, "CoopAffections"))
                .collect();
            let candidates = match get_short(n, "PossHusband") {
                Some(Value::Array { items, .. }) => items
                    .iter()
                    .filter_map(props_of)
                    .filter_map(|c| {
                        Some(Candidate {
                            npc: refer(&str_of(c, "NPC_ID"))?,
                            match_score: float(c, "Affection").unwrap_or(0.0),
                        })
                    })
                    .collect(),
                _ => Vec::new(),
            };
            Npc {
                index,
                id: str_of(n, "NPC_ID"),
                name: names[index].clone(),
                female: byte_of(n, "Sex") == 1,
                age: float(n, "Age").unwrap_or(0.0),
                village: byte_of(n, "Ownership"),
                mood: float(n, "Mood").unwrap_or(0.0),
                affection: int(n, "Affection").unwrap_or(0),
                coop,
                partner: refer(&str_of(n, "PartnerID")),
                mother: refer(&str_of(n, "MomID")),
                father: refer(&str_of(n, "DadID")),
                siblings: refs(strs_of(n, "SiblingsID")),
                children: refs(strs_of(n, "ChildrenID")),
                candidates,
                pregnant: bool_of(n, "IsPregnant"),
                story: bool_of(n, "IsStoryNPC"),
                vendor: bool_of(n, "Vendor"),
            }
        })
        .collect();
    Relations {
        multiplayer: matches!(find_short(&g.props, "IsMultiSave").map(|p| &p.value), Some(Value::Bool(true))),
        players,
        npcs,
    }
}

// ---------- paths and edits ----------

/// Path to a field of NPC `index`, following short names through nested structs.
pub fn npc_path(g: &Gvas, index: usize, parts: &[&str]) -> Result<Vec<Seg>> {
    let top = find_short(&g.props, NPCS).ok_or("This save has no NPCs.")?;
    let list = npc_list(g);
    let mut props = *list.get(index).ok_or("That NPC is no longer in the save.")?;
    let mut path = vec![Seg::Name(seg_name(top)), Seg::Idx(index as u32)];
    for (i, part) in parts.iter().enumerate() {
        let p = find_short(props, part).ok_or_else(|| format!("This NPC has no {part} field."))?;
        path.push(Seg::Name(seg_name(p)));
        if i + 1 < parts.len() {
            props = props_of(&p.value).ok_or_else(|| format!("{part} is not a group of fields."))?;
        }
    }
    Ok(path)
}

pub fn npc_name(g: &Gvas, index: usize) -> String {
    npc_list(g).get(index).map(|n| text_of(get_short(n, "Name"))).unwrap_or_default()
}

fn array_at<'a>(g: &'a Gvas, path: &[Seg]) -> Result<(&'a Vec<Value>, String)> {
    let inner = match &g.prop_at(path).ok_or("Missing affection list.")?.tag {
        Tag::Array { inner } => inner.clone(),
        _ => return Err("Affection list isn't an array.".into()),
    };
    match g.get(path) {
        Some(Value::Array { items, .. }) => Ok((items, inner)),
        _ => Err("Affection list isn't an array.".into()),
    }
}

fn zero_of(inner: &str) -> Result<Value> {
    Ok(match inner {
        "IntProperty" => Value::Int(0),
        "FloatProperty" => Value::Float(0.0),
        "BoolProperty" => Value::Bool(false),
        "ByteProperty" => Value::Byte(0),
        _ => return Err(format!("Unexpected {inner} in the affection lists.")),
    })
}

/// The value sets for one NPC's affection toward one player (`None`: single player's `Affection`).
pub fn affection_sets(g: &Gvas, index: usize, net_id: Option<&str>, value: i32) -> Result<Vec<(Vec<Seg>, Value)>> {
    let v = value.clamp(0, AFFECTION_MAX);
    let Some(net_id) = net_id else {
        return Ok(vec![(npc_path(g, index, &["Affection"])?, Value::Int(v))]);
    };
    let aff_p = npc_path(g, index, &["CoopAffections"])?;
    let ids_p = npc_path(g, index, &["Dialogue", "InteractedNetIDs"])?;
    let talk_p = npc_path(g, index, &["Dialogue", "CoopTalkChAffection"])?;
    let small_p = npc_path(g, index, &["Dialogue", "CoopSmallTalks"])?;
    let (aff, aff_t) = array_at(g, &aff_p)?;
    let (ids, _) = array_at(g, &ids_p)?;
    let (talk, talk_t) = array_at(g, &talk_p)?;
    let (small, small_t) = array_at(g, &small_p)?;
    if ![ids.len(), talk.len(), small.len()].iter().all(|&l| l == aff.len()) {
        return Err("This NPC's affection lists are out of step, so Reeve won't change them.".into());
    }
    let with = |items: &Vec<Value>, extra: Value| {
        let mut items = items.clone();
        items.push(extra);
        Value::Array { inner: None, items }
    };
    let pos = ids.iter().position(|x| matches!(x, Value::Str(s) if s.s == net_id));
    let mut aff = aff.clone();
    match pos {
        Some(i) => {
            aff[i] = match (&aff[i], aff_t.as_str()) {
                (Value::Int(_), _) => Value::Int(v),
                _ => return Err("Affection isn't stored as a whole number here.".into()),
            };
            Ok(vec![(aff_p, Value::Array { inner: None, items: aff })])
        }
        None => {
            if aff_t != "IntProperty" {
                return Err("Affection isn't stored as a whole number here.".into());
            }
            // This player has never talked to the NPC: add their entry to all four lists.
            aff.push(Value::Int(v));
            let talk_one = match zero_of(&talk_t)? {
                Value::Float(_) => Value::Float(1.0),
                z => z,
            };
            Ok(vec![
                (aff_p, Value::Array { inner: None, items: aff }),
                (ids_p, with(ids, Value::Str(FStr::new(net_id)))),
                (talk_p, with(talk, talk_one)),
                (small_p, with(small, zero_of(&small_t)?)),
            ])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Session;
    use std::path::PathBuf;

    fn sample() -> Option<Session> {
        let dir = std::env::var_os("MD_SAVES")?;
        let p = PathBuf::from(dir).join("Autosave1_Ox.sav");
        Session::from_bytes(&p, std::fs::read(&p).ok()?).ok()
    }

    #[test]
    fn last_chars_is_char_safe() {
        assert_eq!(last_chars("76561198193721350", 4), "1350");
        assert_eq!(last_chars("ab", 4), "ab");
        assert_eq!(last_chars("Łódź€€", 4), "dź€€");
    }

    #[test]
    fn reads_families_and_affection() {
        let Some(s) = sample() else { return };
        let r = relations(&s.gvas, &HashMap::new());
        assert!(r.multiplayer);
        assert!(r.npcs.len() > 100);
        assert!(r.players.len() >= 2, "{:?}", r.players);
        // Partners point at each other.
        for n in &r.npcs {
            if let Some(p) = &n.partner {
                assert_eq!(r.npcs[p.index].partner.as_ref().map(|x| x.index), Some(n.index), "{}", n.name);
            }
        }
        assert!(r.npcs.iter().any(|n| !n.coop.is_empty()));
        assert!(r.npcs.iter().any(|n| !n.children.is_empty()));
    }

    #[test]
    fn affection_edits_existing_and_new_players() {
        let Some(mut s) = sample() else { return };
        let r = relations(&s.gvas, &HashMap::new());
        let talked = r.npcs.iter().find(|n| !n.coop.is_empty()).unwrap();
        let (net, _) = talked.coop.iter().next().unwrap();
        s.set_affection(talked.index, Some(net), 80).unwrap();
        // A player who never talked to this NPC gets a fresh entry in all four lists.
        let other = r.players.iter().find(|p| !talked.coop.contains_key(&p.net_id)).unwrap();
        s.set_affection(talked.index, Some(&other.net_id), 150).unwrap();
        s.set_mood(talked.index, 42.0).unwrap();
        let out = s.build();
        let g = crate::session::load(&out).unwrap();
        let r2 = relations(&g, &HashMap::new());
        let n = &r2.npcs[talked.index];
        assert_eq!(n.coop.get(net), Some(&80));
        assert_eq!(n.coop.get(&other.net_id), Some(&AFFECTION_MAX));
        assert_eq!(n.mood, 42.0);
        let lens: Vec<usize> = ["CoopAffections"]
            .iter()
            .map(|_| n.coop.len())
            .chain([strs_of(dialogue(npc_list(&g)[talked.index]), "InteractedNetIDs").len()])
            .collect();
        assert_eq!(lens[0], lens[1]);
        // An NPC nobody talked to: the first edit creates all four entries.
        let fresh = r.npcs.iter().find(|n| n.coop.is_empty()).unwrap();
        s.set_affection(fresh.index, Some(&r.players[0].net_id), 55).unwrap();
        let g = crate::session::load(&s.build()).unwrap();
        assert_eq!(
            relations(&g, &HashMap::new()).npcs[fresh.index].coop.get(&r.players[0].net_id),
            Some(&55)
        );
    }
}
