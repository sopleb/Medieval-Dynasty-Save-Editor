//! The All values page: any property in the save, listed, searched and edited by path.

use crate::gvas::{Body, FStr, Gvas, Prop, Seg, Tag, Value, seg_name, short_name};
use serde::Serialize;

pub type Result<T> = std::result::Result<T, String>;

const SEARCH_LIMIT: usize = 300;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub path: Vec<Seg>,
    /// Where an edit goes (a map entry edits its value); `None` when not editable here.
    pub edit_path: Option<Vec<Seg>>,
    pub label: String,
    pub full_name: String,
    pub kind: String,
    pub detail: String,
    pub value: Option<String>,
    pub children: Option<usize>,
}

fn kind_of(v: &Value) -> &'static str {
    match v {
        Value::Bool(_) => "Bool",
        Value::Int8(_) | Value::Int16(_) | Value::Int(_) | Value::Int64(_) => "Int",
        Value::UInt16(_) | Value::UInt32(_) | Value::UInt64(_) => "UInt",
        Value::Float(_) | Value::Double(_) => "Float",
        Value::Byte(_) => "Byte",
        Value::Enum(_) => "Enum",
        Value::Str(_) => "Str",
        Value::Name(_) => "Name",
        Value::Object(_) => "Object",
        Value::SoftObject(..) => "SoftObject",
        Value::Text(_) => "Text",
        Value::Struct(Body::Native(_)) => "Native",
        Value::Struct(Body::Props(_)) => "Struct",
        Value::Array { .. } => "Array",
        Value::Map { .. } => "Map",
        Value::Set { .. } => "Set",
        Value::Raw(_) => "Raw",
    }
}

fn floats(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

/// Native structs whose bytes are all f32 and can be edited as a comma list.
fn float_native(struct_type: &str) -> bool {
    matches!(struct_type, "Vector" | "Rotator" | "Vector2D" | "Quat" | "LinearColor" | "Vector4")
}

/// Text shown for a scalar; `None` for containers.
pub fn display(v: &Value) -> Option<String> {
    display_typed(v, None)
}

fn display_typed(v: &Value, struct_type: Option<&str>) -> Option<String> {
    Some(match v {
        Value::Bool(b) => b.to_string(),
        Value::Int8(x) => x.to_string(),
        Value::Int16(x) => x.to_string(),
        Value::Int(x) => x.to_string(),
        Value::Int64(x) => x.to_string(),
        Value::UInt16(x) => x.to_string(),
        Value::UInt32(x) => x.to_string(),
        Value::UInt64(x) => x.to_string(),
        Value::Float(x) => x.to_string(),
        Value::Double(x) => x.to_string(),
        Value::Byte(x) => x.to_string(),
        Value::Enum(s) | Value::Str(s) | Value::Name(s) | Value::Object(s) => s.s.clone(),
        Value::SoftObject(a, b) => {
            if b.s.is_empty() {
                a.s.clone()
            } else {
                format!("{} | {}", a.s, b.s)
            }
        }
        Value::Text(t) => t.display().map(str::to_string).unwrap_or_else(|| "(localised text)".into()),
        Value::Struct(Body::Native(b)) => {
            if struct_type.is_some_and(float_native) {
                floats(b).iter().map(|f| f.to_string()).collect::<Vec<_>>().join(", ")
            } else {
                b.iter().map(|x| format!("{x:02x}")).collect()
            }
        }
        Value::Raw(b) => format!("{} bytes, not decoded", b.len()),
        _ => return None,
    })
}

fn editable(v: &Value, struct_type: Option<&str>) -> bool {
    match v {
        Value::Struct(Body::Native(_)) => struct_type.is_some_and(|t| float_native(t) || t == "Guid"),
        Value::Text(t) => t.display().is_some(),
        Value::SoftObject(..) | Value::Raw(_) | Value::Struct(_) | Value::Array { .. } | Value::Map { .. } | Value::Set { .. } => false,
        _ => true,
    }
}

fn children_count(v: &Value) -> Option<usize> {
    match v {
        Value::Struct(Body::Props(p)) => Some(p.len()),
        Value::Array { items, .. } | Value::Set { items } => Some(items.len()),
        Value::Map { entries } => Some(entries.len()),
        _ => None,
    }
}

fn prop_node(base: &[Seg], p: &Prop) -> Node {
    let mut path = base.to_vec();
    path.push(Seg::Name(seg_name(p)));
    let (detail, st) = match &p.tag {
        Tag::Struct { struct_type, .. } => (struct_type.clone(), Some(struct_type.as_str())),
        Tag::Array { inner } | Tag::Set { inner } => (inner.trim_end_matches("Property").to_string(), None),
        Tag::Map { key, value } => (
            format!("{} → {}", key.trim_end_matches("Property"), value.trim_end_matches("Property")),
            None,
        ),
        Tag::Enum { enum_name } if enum_name != "None" => (enum_name.clone(), None),
        _ => (String::new(), None),
    };
    let label = if p.array_index == 0 {
        short_name(&p.name).to_string()
    } else {
        format!("{}[{}]", short_name(&p.name), p.array_index)
    };
    Node {
        edit_path: editable(&p.value, st).then(|| path.clone()),
        path,
        label,
        full_name: p.name.clone(),
        kind: kind_of(&p.value).into(),
        detail,
        value: display_typed(&p.value, st),
        children: children_count(&p.value),
    }
}

fn elem_node(base: &[Seg], i: usize, v: &Value, struct_type: Option<&str>) -> Node {
    let mut path = base.to_vec();
    path.push(Seg::Idx(i as u32));
    Node {
        edit_path: editable(v, struct_type).then(|| path.clone()),
        path,
        label: format!("[{i}]"),
        full_name: String::new(),
        kind: kind_of(v).into(),
        detail: struct_type.unwrap_or("").to_string(),
        value: display_typed(v, struct_type),
        children: children_count(v),
    }
}

fn struct_type_at(g: &Gvas, path: &[Seg]) -> Option<String> {
    if let Some((Seg::Idx(_), parent)) = path.split_last() {
        return match g.get(parent)? {
            Value::Array { inner: Some(h), .. } => Some(h.struct_type.clone()),
            _ => None,
        };
    }
    match &g.prop_at(path)?.tag {
        Tag::Struct { struct_type, .. } => Some(struct_type.clone()),
        _ => None,
    }
}

/// Children of the node at `path` (the top-level properties when `path` is empty).
pub fn children(g: &Gvas, path: &[Seg]) -> Result<Vec<Node>> {
    if path.is_empty() {
        return Ok(g.props.iter().map(|p| prop_node(&[], p)).collect());
    }
    let v = g.get(path).ok_or("That value no longer exists. Reload the list.")?;
    Ok(match v {
        Value::Struct(Body::Props(p)) => p.iter().map(|x| prop_node(path, x)).collect(),
        Value::Array { inner, items } => {
            let st = inner.as_ref().map(|h| h.struct_type.as_str());
            items.iter().enumerate().map(|(i, it)| elem_node(path, i, it, st)).collect()
        }
        Value::Set { items } => items.iter().enumerate().map(|(i, it)| elem_node(path, i, it, None)).collect(),
        Value::Map { entries } => entries
            .iter()
            .enumerate()
            .map(|(i, (k, val))| {
                let mut vp = path.to_vec();
                vp.push(Seg::Idx(i as u32));
                vp.push(Seg::Name("@v".into()));
                let label = display(k).unwrap_or_else(|| format!("[{i}]"));
                let scalar = children_count(val).is_none();
                Node {
                    edit_path: (scalar && editable(val, None)).then_some(vp.clone()),
                    path: vp,
                    label,
                    full_name: String::new(),
                    kind: kind_of(val).into(),
                    detail: String::new(),
                    value: display(val),
                    children: children_count(val),
                }
            })
            .collect(),
        _ => Vec::new(),
    })
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    /// Readable trail: `Multi_PlayersData › [0] › Skills`.
    pub trail: String,
    pub node: Node,
}

/// Properties whose name or value contains `query` (case-insensitive).
pub fn search(g: &Gvas, query: &str) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    if q.is_empty() {
        return out;
    }
    let mut path = Vec::new();
    let mut trail = Vec::new();
    walk_props(&g.props, &q, &mut path, &mut trail, &mut out);
    out
}

fn walk_props(props: &[Prop], q: &str, path: &mut Vec<Seg>, trail: &mut Vec<String>, out: &mut Vec<Hit>) {
    for p in props {
        if out.len() >= SEARCH_LIMIT {
            return;
        }
        let node = prop_node(path, p);
        let hit = node.label.to_lowercase().contains(q) || node.value.as_ref().is_some_and(|v| v.to_lowercase().contains(q));
        if hit {
            out.push(Hit {
                trail: trail.join(" › "),
                node: node.clone(),
            });
        }
        path.push(Seg::Name(seg_name(p)));
        trail.push(node.label);
        walk_value(&p.value, q, path, trail, out);
        trail.pop();
        path.pop();
    }
}

fn walk_value(v: &Value, q: &str, path: &mut Vec<Seg>, trail: &mut Vec<String>, out: &mut Vec<Hit>) {
    match v {
        Value::Struct(Body::Props(p)) => walk_props(p, q, path, trail, out),
        Value::Array { items, inner } => {
            let st = inner.as_ref().map(|h| h.struct_type.as_str());
            for (i, it) in items.iter().enumerate() {
                if out.len() >= SEARCH_LIMIT {
                    return;
                }
                if children_count(it).is_none() {
                    if display(it).is_some_and(|d| d.to_lowercase().contains(q)) {
                        out.push(Hit {
                            trail: trail.join(" › "),
                            node: elem_node(path, i, it, st),
                        });
                    }
                    continue;
                }
                path.push(Seg::Idx(i as u32));
                trail.push(format!("[{i}]"));
                walk_value(it, q, path, trail, out);
                trail.pop();
                path.pop();
            }
        }
        Value::Map { entries } => {
            for (i, (k, val)) in entries.iter().enumerate() {
                if children_count(val).is_some() {
                    path.push(Seg::Idx(i as u32));
                    path.push(Seg::Name("@v".into()));
                    trail.push(display(k).unwrap_or_else(|| format!("[{i}]")));
                    walk_value(val, q, path, trail, out);
                    trail.pop();
                    path.pop();
                    path.pop();
                }
            }
        }
        _ => {}
    }
}

fn int<T: TryFrom<i128>>(s: &str) -> Result<T> {
    let n: i128 = s.trim().parse().map_err(|_| format!("“{s}” is not a whole number."))?;
    T::try_from(n).map_err(|_| format!("{n} is out of range for this field."))
}

fn float(s: &str) -> Result<f64> {
    let f: f64 = s.trim().parse().map_err(|_| format!("“{s}” is not a number."))?;
    if !f.is_finite() {
        return Err("The value must be a finite number.".into());
    }
    Ok(f)
}

/// The new value for the node at `path`, parsed from what was typed, in the node's own type.
pub fn parse_edit(g: &Gvas, path: &[Seg], text: &str) -> Result<Value> {
    let cur = g.get(path).ok_or("That value no longer exists. Reload the list.")?;
    let keep = |f: &FStr| Value::Str(f.with(text));
    Ok(match cur {
        Value::Bool(_) => match text.trim().to_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Value::Bool(true),
            "false" | "0" | "no" | "off" => Value::Bool(false),
            _ => return Err("Use true or false.".into()),
        },
        Value::Int8(_) => Value::Int8(int(text)?),
        Value::Int16(_) => Value::Int16(int(text)?),
        Value::Int(_) => Value::Int(int(text)?),
        Value::Int64(_) => Value::Int64(int(text)?),
        Value::UInt16(_) => Value::UInt16(int(text)?),
        Value::UInt32(_) => Value::UInt32(int(text)?),
        Value::UInt64(_) => Value::UInt64(int(text)?),
        Value::Byte(_) => Value::Byte(int(text)?),
        Value::Float(_) => Value::Float(float(text)? as f32),
        Value::Double(_) => Value::Double(float(text)?),
        Value::Str(f) => keep(f),
        Value::Enum(f) => Value::Enum(f.with(text)),
        Value::Name(f) => Value::Name(f.with(text)),
        Value::Object(f) => Value::Object(f.with(text)),
        Value::Text(t) => {
            let mut t = t.clone();
            if !t.set(text) {
                return Err("This text is localised by the game and can't be edited here.".into());
            }
            Value::Text(t)
        }
        Value::Struct(Body::Native(b)) => {
            let st = struct_type_at(g, path).unwrap_or_default();
            if st == "Guid" {
                let h = text.trim().replace('-', "");
                if h.len() != 32 || !h.bytes().all(|c| c.is_ascii_hexdigit()) {
                    return Err("A GUID is 32 hex digits.".into());
                }
                Value::Struct(Body::Native(
                    (0..16)
                        .map(|i| u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).expect("checked hex"))
                        .collect(),
                ))
            } else if float_native(&st) {
                let parts: Vec<f32> = text.split(',').map(|x| float(x).map(|f| f as f32)).collect::<Result<_>>()?;
                if parts.len() * 4 != b.len() {
                    return Err(format!("Enter {} numbers separated by commas.", b.len() / 4));
                }
                Value::Struct(Body::Native(parts.iter().flat_map(|f| f.to_le_bytes()).collect()))
            } else {
                return Err("This value can't be edited here.".into());
            }
        }
        _ => return Err("This value can't be edited here.".into()),
    })
}
