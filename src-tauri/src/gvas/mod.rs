//! Unreal Engine 4 `SaveGame` files (GVAS), as Medieval Dynasty writes them (UE 4.27).
//!
//! The reader keeps everything needed to write the file back byte for byte. Anything it cannot
//! decode with certainty (unknown struct layouts, maps whose element types are ambiguous) is kept
//! as raw bytes, so an unedited file always rebuilds identical. `Gvas::write` recomputes sizes.

mod read;
mod write;

pub use read::parse;

/// An `FString`. `wide` strings are stored as UTF-16, others as Latin-1. `null` is the zero-length
/// form (no terminator), which differs on disk from an empty string with a terminator.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct FStr {
    pub s: String,
    pub wide: bool,
    pub null: bool,
}

impl FStr {
    pub fn new(s: impl Into<String>) -> FStr {
        let s = s.into();
        let wide = s.chars().any(|c| c as u32 >= 0x80);
        FStr { s, wide, null: false }
    }
    /// The same encoding choice as `self`, with new text.
    pub fn with(&self, s: impl Into<String>) -> FStr {
        let s = s.into();
        let wide = self.wide || s.chars().any(|c| c as u32 >= 0x80);
        FStr {
            null: self.null && s.is_empty(),
            s,
            wide,
        }
    }
}

/// `FText`. Only the two forms seen in saves are decoded; anything else stays raw.
#[derive(Clone, Debug, PartialEq)]
pub enum Text {
    /// History type -1: a culture-invariant string (player and NPC names).
    Invariant {
        flags: u32,
        value: Option<FStr>,
    },
    /// History type 0: a localised string with namespace and key.
    Base {
        flags: u32,
        namespace: FStr,
        key: FStr,
        source: FStr,
    },
    Raw(Vec<u8>),
}

impl Text {
    pub fn display(&self) -> Option<&str> {
        match self {
            Text::Invariant { value, .. } => Some(value.as_ref().map_or("", |v| v.s.as_str())),
            Text::Base { source, .. } => Some(&source.s),
            Text::Raw(_) => None,
        }
    }
    pub fn set(&mut self, s: &str) -> bool {
        match self {
            Text::Invariant { value, .. } => {
                *value = Some(value.as_ref().map_or_else(|| FStr::new(s), |v| v.with(s)));
                true
            }
            Text::Base { source, .. } => {
                *source = source.with(s);
                true
            }
            Text::Raw(_) => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// Fixed-size engine structs (Vector, Guid, DateTime …), stored as their bytes.
    Native(Vec<u8>),
    Props(Vec<Prop>),
}

/// Header that precedes struct elements inside an `ArrayProperty`.
#[derive(Clone, Debug, PartialEq)]
pub struct InnerStruct {
    pub name: String,
    pub struct_type: String,
    pub struct_guid: [u8; 16],
    pub guid: Option<[u8; 16]>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int8(i8),
    Int16(i16),
    Int(i32),
    Int64(i64),
    UInt16(u16),
    UInt32(u32),
    UInt64(u64),
    Float(f32),
    Double(f64),
    Byte(u8),
    /// An enum value written by name (`E_Sex::NewEnumerator1`).
    Enum(FStr),
    Str(FStr),
    Name(FStr),
    Object(FStr),
    SoftObject(FStr, FStr),
    Text(Text),
    Struct(Body),
    Array {
        inner: Option<InnerStruct>,
        items: Vec<Value>,
    },
    Map {
        entries: Vec<(Value, Value)>,
    },
    Set {
        items: Vec<Value>,
    },
    /// Undecoded bytes, written back unchanged.
    Raw(Vec<u8>),
}

/// The type-specific part of a property tag.
#[derive(Clone, Debug, PartialEq)]
pub enum Tag {
    Plain,
    Struct {
        struct_type: String,
        struct_guid: [u8; 16],
    },
    Array {
        inner: String,
    },
    Set {
        inner: String,
    },
    Map {
        key: String,
        value: String,
    },
    Enum {
        enum_name: String,
    },
    /// BoolProperty keeps its value in the tag.
    Bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub name: String,
    pub ty: String,
    pub array_index: i32,
    pub tag: Tag,
    pub guid: Option<[u8; 16]>,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gvas {
    /// Everything before the first property: magic, versions, custom versions, class name.
    pub header: Vec<u8>,
    pub class_name: String,
    pub props: Vec<Prop>,
    /// Bytes after the closing `None`.
    pub trailer: Vec<u8>,
}

impl Gvas {
    pub fn write(&self) -> Vec<u8> {
        write::write(self)
    }
}

/// Fixed sizes of engine structs stored natively.
pub fn native_size(struct_type: &str) -> Option<usize> {
    Some(match struct_type {
        "Vector" | "Rotator" | "IntVector" => 12,
        "Quat" | "Guid" | "LinearColor" | "Vector4" | "Plane" => 16,
        "DateTime" | "Timespan" | "Vector2D" | "IntPoint" => 8,
        "Color" => 4,
        "Box" => 25,
        "Box2D" => 17,
        _ => return None,
    })
}

/// Blueprint struct members are saved as `Name_12_0123…` (a 32-hex-digit GUID). This strips that tail.
pub fn short_name(name: &str) -> &str {
    let b = name.as_bytes();
    if b.len() > 35 && b[b.len() - 33] == b'_' && b[b.len() - 32..].iter().all(|c| c.is_ascii_hexdigit()) {
        let head = &name[..name.len() - 33];
        if let Some(i) = head.rfind('_')
            && i + 1 < head.len()
            && head[i + 1..].bytes().all(|c| c.is_ascii_digit())
        {
            return &head[..i];
        }
    }
    name
}

/// One step in a path through the tree.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Seg {
    /// Array element, set element or map entry.
    Idx(u32),
    /// Property name (full, with `[n]` appended when its array index isn't 0), or `@k` / `@v`
    /// for a map entry's key or value.
    Name(String),
}

pub type Path = Vec<Seg>;

pub fn seg_name(p: &Prop) -> String {
    if p.array_index == 0 {
        p.name.clone()
    } else {
        format!("{}[{}]", p.name, p.array_index)
    }
}

pub fn find<'a>(props: &'a [Prop], seg: &str) -> Option<&'a Prop> {
    props.iter().find(|p| seg_name(p) == seg)
}

pub fn find_mut<'a>(props: &'a mut [Prop], seg: &str) -> Option<&'a mut Prop> {
    props.iter_mut().find(|p| seg_name(p) == seg)
}

/// The first property whose short name matches.
pub fn find_short<'a>(props: &'a [Prop], short: &str) -> Option<&'a Prop> {
    props.iter().find(|p| short_name(&p.name) == short)
}

pub fn props_of(v: &Value) -> Option<&[Prop]> {
    match v {
        Value::Struct(Body::Props(p)) => Some(p),
        _ => None,
    }
}

impl Gvas {
    pub fn get(&self, path: &[Seg]) -> Option<&Value> {
        let (Seg::Name(first), rest) = path.split_first()? else {
            return None;
        };
        walk(&find(&self.props, first)?.value, rest)
    }

    pub fn get_mut(&mut self, path: &[Seg]) -> Option<&mut Value> {
        let (Seg::Name(first), rest) = path.split_first()? else {
            return None;
        };
        walk_mut(&mut find_mut(&mut self.props, first)?.value, rest)
    }

    /// The property a path ends in, if its last step is a property name.
    pub fn prop_at(&self, path: &[Seg]) -> Option<&Prop> {
        let (Seg::Name(last), parent) = path.split_last()? else {
            return None;
        };
        if parent.is_empty() {
            return find(&self.props, last);
        }
        find(props_of(self.get(parent)?)?, last)
    }
}

fn map_side<'a>(e: &'a (Value, Value), s: Option<&Seg>) -> Option<&'a Value> {
    match s? {
        Seg::Name(n) if n == "@k" => Some(&e.0),
        Seg::Name(n) if n == "@v" => Some(&e.1),
        _ => None,
    }
}

/// Map entries take two steps: `Idx(i)` then `@k` or `@v`.
fn walk<'a>(mut cur: &'a Value, path: &[Seg]) -> Option<&'a Value> {
    let mut i = 0;
    while i < path.len() {
        cur = match (cur, &path[i]) {
            (Value::Struct(Body::Props(p)), Seg::Name(n)) => &find(p, n)?.value,
            (Value::Array { items, .. } | Value::Set { items }, Seg::Idx(k)) => items.get(*k as usize)?,
            (Value::Map { entries }, Seg::Idx(k)) => {
                i += 1;
                map_side(entries.get(*k as usize)?, path.get(i))?
            }
            _ => return None,
        };
        i += 1;
    }
    Some(cur)
}

fn walk_mut<'a>(mut cur: &'a mut Value, path: &[Seg]) -> Option<&'a mut Value> {
    let mut i = 0;
    while i < path.len() {
        cur = match (cur, &path[i]) {
            (Value::Struct(Body::Props(p)), Seg::Name(n)) => &mut find_mut(p, n)?.value,
            (Value::Array { items, .. } | Value::Set { items }, Seg::Idx(k)) => items.get_mut(*k as usize)?,
            (Value::Map { entries }, Seg::Idx(k)) => {
                i += 1;
                let e = entries.get_mut(*k as usize)?;
                match path.get(i)? {
                    Seg::Name(n) if n == "@k" => &mut e.0,
                    Seg::Name(n) if n == "@v" => &mut e.1,
                    _ => return None,
                }
            }
            _ => return None,
        };
        i += 1;
    }
    Some(cur)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real saves for the round-trip test: `MD_SAVES=/dir/with/sav/files cargo test`.
    fn sample_saves() -> Vec<std::path::PathBuf> {
        let Some(dir) = std::env::var_os("MD_SAVES") else {
            return Vec::new();
        };
        std::fs::read_dir(dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().is_some_and(|x| x == "sav"))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn count_raw(props: &[Prop], out: &mut Vec<String>, at: &str) {
        for p in props {
            let here = format!("{at}/{}", short_name(&p.name));
            visit(&p.value, out, &here);
        }
    }
    fn visit(v: &Value, out: &mut Vec<String>, at: &str) {
        match v {
            Value::Raw(_) => out.push(at.to_string()),
            Value::Text(Text::Raw(_)) => out.push(format!("{at} (text)")),
            Value::Struct(Body::Props(p)) => count_raw(p, out, at),
            Value::Array { items, .. } | Value::Set { items } => {
                if let Some(first) = items.first() {
                    visit(first, out, &format!("{at}[0]"));
                }
            }
            Value::Map { entries } => {
                if let Some((k, v)) = entries.first() {
                    visit(k, out, &format!("{at}{{k}}"));
                    visit(v, out, &format!("{at}{{v}}"));
                }
            }
            _ => {}
        }
    }

    #[test]
    fn round_trips_real_saves() {
        for path in sample_saves() {
            let bytes = std::fs::read(&path).unwrap();
            let g = parse(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let out = g.write();
            assert!(out == bytes, "{} does not round-trip", path.display());
            let mut raw = Vec::new();
            count_raw(&g.props, &mut raw, "");
            raw.dedup();
            eprintln!("{}: {} props, raw: {:?}", path.display(), g.props.len(), raw);
        }
    }

    #[test]
    fn short_names() {
        assert_eq!(short_name("Health_5_87035C8C4554FD207A64F392A82F8C80"), "Health");
        assert_eq!(short_name("E_L_62_87035C8C4554FD207A64F392A82F8C80"), "E_L");
        assert_eq!(short_name("DynastyReputation"), "DynastyReputation");
    }

    #[test]
    fn strings_keep_encoding() {
        let mut o = Vec::new();
        write::fstr(&mut o, &FStr::new("Sopleb"));
        assert_eq!(o, b"\x07\0\0\0Sopleb\0");
        o.clear();
        write::fstr(&mut o, &FStr::new("Łukasz"));
        assert_eq!(&o[..4], &(-7i32).to_le_bytes());
    }
}
