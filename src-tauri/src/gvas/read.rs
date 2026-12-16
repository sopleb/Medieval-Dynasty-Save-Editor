use super::write::write_value;
use super::{Body, FStr, Gvas, InnerStruct, Prop, Tag, Text, Value, native_size};

pub type Result<T> = std::result::Result<T, String>;

/// Nesting limit, so a damaged file can't recurse without bound.
const MAX_DEPTH: usize = 64;

struct R<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> R<'a> {
    fn need(&self, n: usize) -> Result<()> {
        if self.b.len().saturating_sub(self.p) < n {
            Err(format!("unexpected end of data at byte {}", self.p))
        } else {
            Ok(())
        }
    }
    fn raw(&mut self, n: usize) -> Result<&'a [u8]> {
        self.need(n)?;
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn arr<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.raw(N)?.try_into().expect("length checked"))
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.raw(1)?[0])
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.arr()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.arr()?))
    }
    fn fstr(&mut self) -> Result<FStr> {
        let n = self.i32()?;
        if n == 0 {
            return Ok(FStr {
                s: String::new(),
                wide: false,
                null: true,
            });
        }
        if n > 0 {
            let n = n as usize;
            if n > 1 << 24 {
                return Err(format!("string length {n} is implausible at byte {}", self.p - 4));
            }
            let b = self.raw(n)?;
            if b[n - 1] != 0 {
                return Err(format!("string without terminator at byte {}", self.p - n));
            }
            Ok(FStr {
                s: b[..n - 1].iter().map(|&c| c as char).collect(),
                wide: false,
                null: false,
            })
        } else {
            let n = n.unsigned_abs() as usize;
            if n > 1 << 23 {
                return Err(format!("string length {n} is implausible at byte {}", self.p - 4));
            }
            let b = self.raw(n * 2)?;
            let units: Vec<u16> = b.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
            if units[n - 1] != 0 {
                return Err(format!("wide string without terminator at byte {}", self.p - n * 2));
            }
            let s = String::from_utf16(&units[..n - 1]).map_err(|_| "invalid UTF-16 string".to_string())?;
            Ok(FStr {
                s,
                wide: true,
                null: false,
            })
        }
    }
    fn name(&mut self) -> Result<String> {
        let f = self.fstr()?;
        if f.wide {
            return Err("wide property names are not supported".into());
        }
        Ok(f.s)
    }
    fn opt_guid(&mut self) -> Result<Option<[u8; 16]>> {
        match self.u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.arr()?)),
            f => Err(format!("bad property-guid flag {f} at byte {}", self.p - 1)),
        }
    }
}

/// Header layout (save game version 2 or 3): magic, versions, engine version, branch,
/// custom versions, class name. The bytes are kept verbatim.
fn header(r: &mut R) -> Result<String> {
    if r.raw(4)? != b"GVAS" {
        return Err("Not an Unreal Engine save file (no GVAS header).".into());
    }
    let save_version = r.i32()?;
    let _package = r.i32()?;
    if save_version >= 3 {
        let _ue5 = r.i32()?;
    }
    r.raw(2 + 2 + 2 + 4)?; // major, minor, patch, changelist
    r.fstr()?; // branch
    let _format = r.i32()?;
    let n = r.i32()?;
    if !(0..=4096).contains(&n) {
        return Err(format!("implausible custom version count {n}"));
    }
    r.raw(n as usize * 20)?;
    Ok(r.fstr()?.s)
}

pub fn parse(bytes: &[u8]) -> Result<Gvas> {
    let mut r = R { b: bytes, p: 0 };
    let class_name = header(&mut r)?;
    let header = bytes[..r.p].to_vec();
    let props = props(&mut r, 0)?;
    let trailer = bytes[r.p..].to_vec();
    Ok(Gvas {
        header,
        class_name,
        props,
        trailer,
    })
}

fn props(r: &mut R, depth: usize) -> Result<Vec<Prop>> {
    if depth > MAX_DEPTH {
        return Err("properties nest too deeply".into());
    }
    let mut out = Vec::new();
    loop {
        let name = r.name()?;
        if name == "None" {
            return Ok(out);
        }
        out.push(prop(r, name, depth)?);
    }
}

fn prop(r: &mut R, name: String, depth: usize) -> Result<Prop> {
    let ty = r.name()?;
    let size = r.i32()?;
    let array_index = r.i32()?;
    if size < 0 {
        return Err(format!("negative size for {name}"));
    }
    let size = size as usize;
    let tag = match ty.as_str() {
        "StructProperty" => Tag::Struct {
            struct_type: r.name()?,
            struct_guid: r.arr()?,
        },
        "ArrayProperty" => Tag::Array { inner: r.name()? },
        "SetProperty" => Tag::Set { inner: r.name()? },
        "MapProperty" => Tag::Map {
            key: r.name()?,
            value: r.name()?,
        },
        "ByteProperty" | "EnumProperty" => Tag::Enum { enum_name: r.name()? },
        "BoolProperty" => Tag::Bool,
        _ => Tag::Plain,
    };
    if tag == Tag::Bool {
        let v = r.u8()?;
        let guid = r.opt_guid()?;
        if size != 0 || v > 1 {
            return Err(format!("unexpected BoolProperty layout for {name}"));
        }
        return Ok(Prop {
            name,
            ty,
            array_index,
            tag,
            guid,
            value: Value::Bool(v == 1),
        });
    }
    let guid = r.opt_guid()?;
    let start = r.p;
    let body = r.raw(size)?;
    // Decode the body on its own; if that fails or leaves bytes over, keep it raw.
    let mut sub = R { b: body, p: 0 };
    let value = match value(&mut sub, &ty, &tag, size, depth) {
        Ok(v) if sub.p == size => v,
        _ => Value::Raw(body.to_vec()),
    };
    debug_assert_eq!(r.p, start + size);
    Ok(Prop {
        name,
        ty,
        array_index,
        tag,
        guid,
        value,
    })
}

fn value(r: &mut R, ty: &str, tag: &Tag, size: usize, depth: usize) -> Result<Value> {
    Ok(match (ty, tag) {
        ("StructProperty", Tag::Struct { struct_type, .. }) => Value::Struct(body(r, struct_type, Some(size), depth)?),
        ("ArrayProperty", Tag::Array { inner }) => array(r, inner, size, depth)?,
        ("SetProperty", Tag::Set { inner }) => checked(r, size, |r| set(r, inner, depth))?,
        ("MapProperty", Tag::Map { key, value }) => checked(r, size, |r| map(r, key, value, depth))?,
        ("ByteProperty", Tag::Enum { enum_name }) if enum_name == "None" && size == 1 => Value::Byte(r.u8()?),
        ("ByteProperty" | "EnumProperty", Tag::Enum { .. }) => Value::Enum(r.fstr()?),
        ("TextProperty", _) => Value::Text(text(r, Some(size))?),
        _ => scalar(r, ty)?,
    })
}

/// Runs a heuristic decoder over exactly `size` bytes and accepts the result only if it consumed
/// them all and encodes back to the same bytes.
fn checked(r: &mut R, size: usize, f: impl FnOnce(&mut R) -> Result<Value>) -> Result<Value> {
    let bytes = r.raw(size)?;
    let mut sub = R { b: bytes, p: 0 };
    if let Ok(v) = f(&mut sub)
        && sub.p == size
    {
        let mut out = Vec::with_capacity(size);
        write_value(&mut out, &v);
        if out == bytes {
            return Ok(v);
        }
    }
    Ok(Value::Raw(bytes.to_vec()))
}

fn scalar(r: &mut R, ty: &str) -> Result<Value> {
    Ok(match ty {
        "IntProperty" => Value::Int(r.i32()?),
        "Int8Property" => Value::Int8(r.u8()? as i8),
        "Int16Property" => Value::Int16(i16::from_le_bytes(r.arr()?)),
        "Int64Property" => Value::Int64(i64::from_le_bytes(r.arr()?)),
        "UInt16Property" => Value::UInt16(u16::from_le_bytes(r.arr()?)),
        "UInt32Property" => Value::UInt32(r.u32()?),
        "UInt64Property" => Value::UInt64(u64::from_le_bytes(r.arr()?)),
        "FloatProperty" => Value::Float(f32::from_le_bytes(r.arr()?)),
        "DoubleProperty" => Value::Double(f64::from_le_bytes(r.arr()?)),
        "StrProperty" => Value::Str(r.fstr()?),
        "NameProperty" => Value::Name(r.fstr()?),
        "ObjectProperty" => Value::Object(r.fstr()?),
        "SoftObjectProperty" => Value::SoftObject(r.fstr()?, r.fstr()?),
        "EnumProperty" => Value::Enum(r.fstr()?),
        "BoolProperty" => Value::Bool(match r.u8()? {
            0 => false,
            1 => true,
            b => return Err(format!("bad bool byte {b}")),
        }),
        _ => return Err(format!("unsupported property type {ty}")),
    })
}

fn body(r: &mut R, struct_type: &str, size: Option<usize>, depth: usize) -> Result<Body> {
    if let Some(n) = native_size(struct_type) {
        if size.is_some_and(|s| s != n) {
            return Err(format!("{struct_type} has size {size:?}, expected {n}"));
        }
        return Ok(Body::Native(r.raw(n)?.to_vec()));
    }
    Ok(Body::Props(props(r, depth + 1)?))
}

fn text(r: &mut R, size: Option<usize>) -> Result<Text> {
    let start = r.p;
    let flags = r.u32()?;
    let history = r.u8()? as i8;
    let t = match history {
        -1 => {
            let has = r.u32()?;
            match has {
                0 => Text::Invariant { flags, value: None },
                1 => Text::Invariant {
                    flags,
                    value: Some(r.fstr()?),
                },
                _ => return Err("bad FText invariant flag".into()),
            }
        }
        0 => Text::Base {
            flags,
            namespace: r.fstr()?,
            key: r.fstr()?,
            source: r.fstr()?,
        },
        _ => {
            // Other history types are only kept when the property size bounds them.
            let Some(size) = size else {
                return Err(format!("FText history {history} inside a container"));
            };
            r.p = start;
            return Ok(Text::Raw(r.raw(size)?.to_vec()));
        }
    };
    if let Some(size) = size
        && r.p - start != size
    {
        r.p = start;
        return Ok(Text::Raw(r.raw(size)?.to_vec()));
    }
    Ok(t)
}

fn array(r: &mut R, inner: &str, size: usize, depth: usize) -> Result<Value> {
    let n = r.i32()?;
    if n < 0 {
        return Err("negative array length".into());
    }
    let n = n as usize;
    if inner == "StructProperty" {
        let name = r.name()?;
        let ty = r.name()?;
        if ty != "StructProperty" {
            return Err(format!("array of structs has inner type {ty}"));
        }
        let inner_size = r.i32()?;
        let _index = r.i32()?;
        let struct_type = r.name()?;
        let struct_guid = r.arr()?;
        let guid = r.opt_guid()?;
        let start = r.p;
        let mut items = Vec::with_capacity(n.min(1 << 16));
        for _ in 0..n {
            items.push(Value::Struct(body(r, &struct_type, None, depth)?));
        }
        if r.p - start != inner_size as usize {
            return Err("array struct size mismatch".into());
        }
        return Ok(Value::Array {
            inner: Some(InnerStruct {
                name,
                struct_type,
                struct_guid,
                guid,
            }),
            items,
        });
    }
    if inner == "ByteProperty" && size == 4 + n {
        return Ok(Value::Array {
            inner: None,
            items: r.raw(n)?.iter().map(|&b| Value::Byte(b)).collect(),
        });
    }
    let mut items = Vec::with_capacity(n.min(1 << 16));
    for _ in 0..n {
        items.push(elem(r, inner, depth)?);
    }
    Ok(Value::Array { inner: None, items })
}

/// One element of a container. Struct elements of maps and sets carry no type name, so they
/// are read as a property list when one follows, otherwise as a 16-byte GUID.
fn elem(r: &mut R, ty: &str, depth: usize) -> Result<Value> {
    match ty {
        "StructProperty" => {
            let save = r.p;
            if let Ok(p) = props(r, depth + 1) {
                return Ok(Value::Struct(Body::Props(p)));
            }
            r.p = save;
            Ok(Value::Struct(Body::Native(r.raw(16)?.to_vec())))
        }
        "ByteProperty" => {
            // Either a raw byte or an enum written by name; names start with a sane length.
            let save = r.p;
            if let Ok(f) = r.fstr()
                && !f.wide
                && !f.s.is_empty()
                && f.s.bytes().all(|c| c.is_ascii_graphic())
            {
                return Ok(Value::Enum(f));
            }
            r.p = save;
            Ok(Value::Byte(r.u8()?))
        }
        "TextProperty" => Ok(Value::Text(text(r, None)?)),
        _ => scalar(r, ty),
    }
}

fn map(r: &mut R, key: &str, value: &str, depth: usize) -> Result<Value> {
    if r.i32()? != 0 {
        return Err("maps with removed keys are not decoded".into());
    }
    let n = r.i32()?;
    if n < 0 {
        return Err("negative map length".into());
    }
    let mut entries = Vec::new();
    for _ in 0..n {
        let k = elem(r, key, depth)?;
        let v = elem(r, value, depth)?;
        entries.push((k, v));
    }
    Ok(Value::Map { entries })
}

fn set(r: &mut R, inner: &str, depth: usize) -> Result<Value> {
    if r.i32()? != 0 {
        return Err("sets with removed keys are not decoded".into());
    }
    let n = r.i32()?;
    if n < 0 {
        return Err("negative set length".into());
    }
    let mut items = Vec::new();
    for _ in 0..n {
        items.push(elem(r, inner, depth)?);
    }
    Ok(Value::Set { items })
}
