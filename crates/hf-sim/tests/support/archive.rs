//! Compare the on-disk vocabulary before decoding it through today's Snapshot.
//! Deserializing both inputs as Snapshot could silently discard the same old key.
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use std::{collections::BTreeMap, fmt};

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Field {
    Null,
    Flag(bool),
    Integer(i128),
    Float(u64),
    Text(String),
    Binary(Vec<u8>),
    Sequence(Vec<Field>),
    Map(BTreeMap<Field, Field>),
}

struct Reader;
impl<'de> Deserialize<'de> for Field {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        input.deserialize_any(Reader)
    }
}

impl<'de> Visitor<'de> for Reader {
    type Value = Field;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a named snapshot value")
    }
    fn visit_unit<E>(self) -> Result<Field, E> {
        Ok(Field::Null)
    }
    fn visit_bool<E>(self, value: bool) -> Result<Field, E> {
        Ok(Field::Flag(value))
    }
    fn visit_i64<E>(self, value: i64) -> Result<Field, E> {
        Ok(Field::Integer(value.into()))
    }
    fn visit_u64<E>(self, value: u64) -> Result<Field, E> {
        Ok(Field::Integer(value.into()))
    }
    fn visit_f64<E>(self, value: f64) -> Result<Field, E> {
        Ok(Field::Float(value.to_bits()))
    }
    fn visit_str<E>(self, value: &str) -> Result<Field, E> {
        Ok(Field::Text(value.into()))
    }
    fn visit_bytes<E>(self, value: &[u8]) -> Result<Field, E> {
        Ok(Field::Binary(value.into()))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut input: A) -> Result<Field, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = input.next_element()? {
            values.push(value);
        }
        Ok(Field::Sequence(values))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut input: A) -> Result<Field, A::Error> {
        let mut fields = BTreeMap::new();
        while let Some((key, value)) = input.next_entry()? {
            if fields.insert(key, value).is_some() {
                return Err(de::Error::custom("duplicate snapshot key"));
            }
        }
        Ok(Field::Map(fields))
    }
}

fn compare(old: &Field, current: &Field) -> Result<(), String> {
    match (old, current) {
        (Field::Map(saved), Field::Map(loaded)) => {
            for (key, value) in saved {
                let result = loaded
                    .get(key)
                    .ok_or_else(|| " missing".to_owned())
                    .and_then(|after| compare(value, after));
                result.map_err(|reason| match key {
                    Field::Text(name) => format!("/{name}{reason}"),
                    other => format!("/{other:?}{reason}"),
                })?;
            }
            Ok(())
        }
        (Field::Sequence(saved), Field::Sequence(loaded)) => {
            if saved.len() != loaded.len() {
                return Err(format!(" length {} became {}", saved.len(), loaded.len()));
            }
            for (index, (before, after)) in saved.iter().zip(loaded).enumerate() {
                compare(before, after).map_err(|reason| format!("[{index}]{reason}"))?;
            }
            Ok(())
        }
        _ if old == current => Ok(()),
        _ => Err(" changed".into()),
    }
}

pub fn preserved(original: &[u8], loaded: &[u8]) -> Result<(), String> {
    let before = rmp_serde::from_slice(original).unwrap();
    let after = rmp_serde::from_slice(loaded).unwrap();
    compare(&before, &after)
}

#[test]
fn added_fields_are_safe_but_renames_and_lost_memory_are_detected() {
    let encode = |value: serde_json::Value| rmp_serde::to_vec_named(&value).unwrap();
    let original = encode(serde_json::json!({"history":{"years":150},"people":[{"memory":[1]}]}));
    let check = |v| preserved(&original, &encode(v));
    check(serde_json::json!({"history":{"years":150,"new":true},"people":[{"memory":[1]}]}))
        .unwrap();
    assert_eq!(
        check(serde_json::json!({"deep_history":{"years":150},"people":[{"memory":[1]}]}))
            .unwrap_err(),
        "/history missing"
    );
    assert_eq!(
        check(serde_json::json!({"history":{"years":150},"people":[{"memory":[2]}]})).unwrap_err(),
        "/people[0]/memory[0] changed"
    );
}
