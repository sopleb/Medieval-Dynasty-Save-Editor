use super::{Body, FStr, Gvas, Prop, Tag, Text, Value};

pub fn write(g: &Gvas) -> Vec<u8> {
    let mut o = Vec::with_capacity(g.header.len() + (4 << 20));
    o.extend_from_slice(&g.header);
    write_props(&mut o, &g.props);
    o.extend_from_slice(&g.trailer);
    o
}

fn i32(o: &mut Vec<u8>, v: i32) {
    o.extend_from_slice(&v.to_le_bytes());
}

fn patch_i32(o: &mut [u8], at: usize, v: usize) {
    let v = i32::try_from(v).expect("property larger than 2 GiB");
    o[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

pub fn fstr(o: &mut Vec<u8>, f: &FStr) {
    if f.null && f.s.is_empty() {
        i32(o, 0);
        return;
    }
    let latin1 = !f.wide && f.s.chars().all(|c| (c as u32) <= 0xFF);
    if latin1 {
        i32(o, f.s.chars().count() as i32 + 1);
        o.extend(f.s.chars().map(|c| c as u8));
        o.push(0);
    } else {
        let units: Vec<u16> = f.s.encode_utf16().collect();
        i32(o, -(units.len() as i32 + 1));
        for u in units {
            o.extend_from_slice(&u.to_le_bytes());
        }
        o.extend_from_slice(&[0, 0]);
    }
}

fn name(o: &mut Vec<u8>, s: &str) {
    fstr(
        o,
        &FStr {
            s: s.to_string(),
            wide: false,
            null: false,
        },
    );
}

fn opt_guid(o: &mut Vec<u8>, g: &Option<[u8; 16]>) {
    match g {
        None => o.push(0),
        Some(g) => {
            o.push(1);
            o.extend_from_slice(g);
        }
    }
}

pub fn write_props(o: &mut Vec<u8>, props: &[Prop]) {
    for p in props {
        write_prop(o, p);
    }
    name(o, "None");
}

fn write_prop(o: &mut Vec<u8>, p: &Prop) {
    name(o, &p.name);
    name(o, &p.ty);
    let size_at = o.len();
    i32(o, 0);
    i32(o, p.array_index);
    match &p.tag {
        Tag::Struct { struct_type, struct_guid } => {
            name(o, struct_type);
            o.extend_from_slice(struct_guid);
        }
        Tag::Array { inner } | Tag::Set { inner } => name(o, inner),
        Tag::Map { key, value } => {
            name(o, key);
            name(o, value);
        }
        Tag::Enum { enum_name } => name(o, enum_name),
        Tag::Bool => {
            o.push(matches!(p.value, Value::Bool(true)) as u8);
            opt_guid(o, &p.guid);
            return;
        }
        Tag::Plain => {}
    }
    opt_guid(o, &p.guid);
    let start = o.len();
    write_value(o, &p.value);
    let size = o.len() - start;
    patch_i32(o, size_at, size);
}

/// A property's body (what its size counts).
pub fn write_value(o: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Array { inner, items } => {
            i32(o, items.len() as i32);
            if let Some(h) = inner {
                name(o, &h.name);
                name(o, "StructProperty");
                let size_at = o.len();
                i32(o, 0);
                i32(o, 0);
                name(o, &h.struct_type);
                o.extend_from_slice(&h.struct_guid);
                opt_guid(o, &h.guid);
                let start = o.len();
                for it in items {
                    write_elem(o, it);
                }
                let size = o.len() - start;
                patch_i32(o, size_at, size);
            } else {
                for it in items {
                    write_elem(o, it);
                }
            }
        }
        Value::Map { entries } => {
            i32(o, 0);
            i32(o, entries.len() as i32);
            for (k, v) in entries {
                write_elem(o, k);
                write_elem(o, v);
            }
        }
        Value::Set { items } => {
            i32(o, 0);
            i32(o, items.len() as i32);
            for it in items {
                write_elem(o, it);
            }
        }
        _ => write_elem(o, v),
    }
}

/// A value as it appears inside a container (and, for scalars, as a property body).
pub fn write_elem(o: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Bool(b) => o.push(*b as u8),
        Value::Int8(x) => o.push(*x as u8),
        Value::Int16(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::Int(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::Int64(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::UInt16(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::UInt32(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::UInt64(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::Float(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::Double(x) => o.extend_from_slice(&x.to_le_bytes()),
        Value::Byte(b) => o.push(*b),
        Value::Enum(s) | Value::Str(s) | Value::Name(s) | Value::Object(s) => fstr(o, s),
        Value::SoftObject(a, b) => {
            fstr(o, a);
            fstr(o, b);
        }
        Value::Text(t) => text(o, t),
        Value::Struct(Body::Native(b)) | Value::Raw(b) => o.extend_from_slice(b),
        Value::Struct(Body::Props(p)) => write_props(o, p),
        Value::Array { .. } | Value::Map { .. } | Value::Set { .. } => write_value(o, v),
    }
}

fn text(o: &mut Vec<u8>, t: &Text) {
    match t {
        Text::Invariant { flags, value } => {
            o.extend_from_slice(&flags.to_le_bytes());
            o.push(0xFF);
            match value {
                None => i32(o, 0),
                Some(v) => {
                    i32(o, 1);
                    fstr(o, v);
                }
            }
        }
        Text::Base {
            flags,
            namespace,
            key,
            source,
        } => {
            o.extend_from_slice(&flags.to_le_bytes());
            o.push(0);
            fstr(o, namespace);
            fstr(o, key);
            fstr(o, source);
        }
        Text::Raw(b) => o.extend_from_slice(b),
    }
}
