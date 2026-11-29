use super::{RBiome, RealmMap, RealmParams};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

// Experimental canonical byte schema. V1 denotes this schema, not a frozen generator.
#[allow(
    dead_code,
    reason = "retained for the unintegrated realm-receipt experiment"
)]
#[derive(Debug, Serialize, Deserialize)]
enum RealmReceipt {
    V1 { sha256: [u8; 32] },
}
fn biometag(b: RBiome) -> u8 {
    match b {
        RBiome::Ocean => 0,
        RBiome::Lake => 1,
        RBiome::Ice => 2,
        RBiome::Tundra => 3,
        RBiome::Taiga => 4,
        RBiome::TemperateForest => 5,
        RBiome::Grassland => 6,
        RBiome::Steppe => 7,
        RBiome::Desert => 8,
        RBiome::Savanna => 9,
        RBiome::Rainforest => 10,
        RBiome::Swamp => 11,
        RBiome::Mountain => 12,
    }
}
fn fingerprint(seed: u64, p: &RealmParams, m: &RealmMap) -> Result<[u8; 32], &'static str> {
    let n = m.size.checked_mul(m.size).ok_or("size overflow")?;
    if !(2..=512).contains(&m.size)
        || p.size != m.size
        || p.ranges > 32
        || !p.sea_fraction.is_finite()
        || !(0.0..1.0).contains(&p.sea_fraction)
        || !p.north_temp.is_finite()
        || !p.south_temp.is_finite()
    {
        return Err("invalid params");
    }
    if [
        m.elevation.len(),
        m.filled.len(),
        m.down.len(),
        m.flow.len(),
        m.river.len(),
        m.lake.len(),
        m.temperature.len(),
        m.rain.len(),
        m.biome.len(),
    ]
    .iter()
    .any(|&v| v != n)
    {
        return Err("invalid shape");
    }
    if !m.sea_level.is_finite()
        || m.elevation
            .iter()
            .chain(&m.filled)
            .chain(&m.flow)
            .chain(&m.temperature)
            .chain(&m.rain)
            .any(|v| !v.is_finite())
    {
        return Err("nonfinite map");
    }
    if m.filled
        .iter()
        .zip(&m.elevation)
        .any(|(filled, ground)| filled < ground)
        || m.flow.iter().any(|flow| *flow < 0.0)
    {
        return Err("invalid hydrology");
    }
    if m.down.iter().any(|&v| v != usize::MAX && v >= n) {
        return Err("invalid downstream");
    }
    let mut h = Sha256::new();
    h.update(b"ostrog:realm-provenance:sha256:canonical-v1\0");
    h.update(seed.to_le_bytes());
    h.update((p.size as u64).to_le_bytes());
    h.update(p.sea_fraction.to_bits().to_le_bytes());
    h.update(p.ranges.to_le_bytes());
    h.update(p.north_temp.to_bits().to_le_bytes());
    h.update(p.south_temp.to_bits().to_le_bytes());
    h.update((m.size as u64).to_le_bytes());
    h.update(m.sea_level.to_bits().to_le_bytes());
    for i in 0..n {
        h.update(m.elevation[i].to_bits().to_le_bytes());
        h.update(m.filled[i].to_bits().to_le_bytes());
        let down = if m.down[i] == usize::MAX {
            u64::MAX
        } else {
            m.down[i] as u64
        };
        h.update(down.to_le_bytes());
        h.update(m.flow[i].to_bits().to_le_bytes());
        h.update([m.river[i] as u8, m.lake[i] as u8]);
        h.update(m.temperature[i].to_bits().to_le_bytes());
        h.update(m.rain[i].to_bits().to_le_bytes());
        h.update([biometag(m.biome[i])]);
    }
    Ok(h.finalize().into())
}
#[allow(
    dead_code,
    reason = "retained for the unintegrated realm-receipt experiment"
)]
fn verify(
    receipt: &RealmReceipt,
    seed: u64,
    p: &RealmParams,
    m: &RealmMap,
) -> Result<(), &'static str> {
    let RealmReceipt::V1 { sha256 } = receipt;
    if fingerprint(seed, p, m)? != *sha256 {
        return Err("realm mismatch");
    }
    Ok(())
}
// Regeneration checks compatibility with the currently installed generator. This detects
// drift but does not freeze the generator or authenticate against malicious alteration.
#[allow(
    dead_code,
    reason = "retained for the unintegrated realm-receipt experiment"
)]
fn verify_regenerated(
    receipt: &RealmReceipt,
    seed: u64,
    p: &RealmParams,
) -> Result<(), &'static str> {
    if !(2..=512).contains(&p.size)
        || p.ranges > 32
        || !p.sea_fraction.is_finite()
        || !(0.0..1.0).contains(&p.sea_fraction)
        || !p.north_temp.is_finite()
        || !p.south_temp.is_finite()
    {
        return Err("invalid params");
    }
    let generated = super::generate(seed, p);
    verify(receipt, seed, p, &generated)
}

// Standalone research: this wire representation is not connected to game saves.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct ParamsWire {
    size: u64,
    sea_fraction: f32,
    ranges: u32,
    north_temp: f32,
    south_temp: f32,
}
const MAX_REGIONS: usize = 512 * 512;
const MAX_WIRE_BYTES: usize = 32 * 1024 * 1024;
fn bounded_vec<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    use serde::de::{Error, SeqAccess, Visitor};
    struct Bounded<T>(std::marker::PhantomData<T>);
    impl<'de, T: serde::Deserialize<'de>> Visitor<'de> for Bounded<T> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("bounded realm vector")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            if seq.size_hint().is_some_and(|n| n > MAX_REGIONS) {
                return Err(A::Error::custom("realm vector too large"));
            }
            let mut out = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(MAX_REGIONS));
            while let Some(item) = seq.next_element()? {
                if out.len() == MAX_REGIONS {
                    return Err(A::Error::custom("realm vector too large"));
                }
                out.push(item);
            }
            Ok(out)
        }
    }
    d.deserialize_seq(Bounded(std::marker::PhantomData))
}

/// Every link must terminate at an explicit sentinel; a terminal is not assumed to be ocean.
fn validate_drainage(down: &[usize], size: usize) -> Result<(), &'static str> {
    let n = down.len();
    let mut state = vec![0u8; n];
    for start in 0..n {
        let mut cur = start;
        while cur != usize::MAX && state[cur] == 0 {
            state[cur] = 1;
            let next = down[cur];
            if next != usize::MAX && next >= n {
                return Err("invalid downstream");
            }
            if next != usize::MAX
                && ((cur % size).abs_diff(next % size) > 1
                    || (cur / size).abs_diff(next / size) > 1)
            {
                return Err("nonadjacent downstream");
            }
            cur = next;
        }
        if cur != usize::MAX && state[cur] == 1 {
            return Err("drainage cycle");
        }
        cur = start;
        while cur != usize::MAX && state[cur] == 1 {
            state[cur] = 2;
            cur = down[cur];
        }
    }
    Ok(())
}
fn decode_stored(bytes: &[u8]) -> Result<StoredRealm, String> {
    if bytes.len() > MAX_WIRE_BYTES {
        return Err("realm payload too large".into());
    }
    rmp_serde::from_slice(bytes).map_err(|e| e.to_string())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MapWire {
    size: u64,
    sea_level: f32,
    #[serde(deserialize_with = "bounded_vec")]
    elevation: Vec<f32>,
    #[serde(deserialize_with = "bounded_vec")]
    filled: Vec<f32>,
    #[serde(deserialize_with = "bounded_vec")]
    down: Vec<u64>,
    #[serde(deserialize_with = "bounded_vec")]
    flow: Vec<f32>,
    #[serde(deserialize_with = "bounded_vec")]
    river: Vec<bool>,
    #[serde(deserialize_with = "bounded_vec")]
    lake: Vec<bool>,
    #[serde(deserialize_with = "bounded_vec")]
    temperature: Vec<f32>,
    #[serde(deserialize_with = "bounded_vec")]
    rain: Vec<f32>,
    #[serde(deserialize_with = "bounded_vec")]
    biome: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredRealmV1 {
    seed: u64,
    params: ParamsWire,
    map: MapWire,
    digest: [u8; 32],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StoredRealm {
    V1(StoredRealmV1),
}
fn biome_from_tag(b: u8) -> Result<RBiome, &'static str> {
    Ok(match b {
        0 => RBiome::Ocean,
        1 => RBiome::Lake,
        2 => RBiome::Ice,
        3 => RBiome::Tundra,
        4 => RBiome::Taiga,
        5 => RBiome::TemperateForest,
        6 => RBiome::Grassland,
        7 => RBiome::Steppe,
        8 => RBiome::Desert,
        9 => RBiome::Savanna,
        10 => RBiome::Rainforest,
        11 => RBiome::Swamp,
        12 => RBiome::Mountain,
        _ => return Err("unknown biome"),
    })
}
impl StoredRealmV1 {
    pub fn capture(seed: u64, p: &RealmParams, m: &RealmMap) -> Result<Self, &'static str> {
        let digest = fingerprint(seed, p, m)?;
        validate_drainage(&m.down, m.size)?;
        Ok(Self {
            seed,
            params: ParamsWire {
                size: p.size as u64,
                sea_fraction: p.sea_fraction,
                ranges: p.ranges,
                north_temp: p.north_temp,
                south_temp: p.south_temp,
            },
            map: MapWire {
                size: m.size as u64,
                sea_level: m.sea_level,
                elevation: m.elevation.clone(),
                filled: m.filled.clone(),
                down: m
                    .down
                    .iter()
                    .map(|v| {
                        if *v == usize::MAX {
                            u64::MAX
                        } else {
                            *v as u64
                        }
                    })
                    .collect(),
                flow: m.flow.clone(),
                river: m.river.clone(),
                lake: m.lake.clone(),
                temperature: m.temperature.clone(),
                rain: m.rain.clone(),
                biome: m.biome.iter().map(|b| biometag(*b)).collect(),
            },
            digest,
        })
    }
    pub fn checked(&self, expected_seed: u64) -> Result<(RealmParams, RealmMap), &'static str> {
        if self.seed != expected_seed {
            return Err("wrong seed");
        }
        let p = RealmParams {
            size: usize::try_from(self.params.size).map_err(|_| "size overflow")?,
            sea_fraction: self.params.sea_fraction,
            ranges: self.params.ranges,
            north_temp: self.params.north_temp,
            south_temp: self.params.south_temp,
        };
        let down: Vec<usize> = self
            .map
            .down
            .iter()
            .map(|v| {
                if *v == u64::MAX {
                    Ok(usize::MAX)
                } else {
                    usize::try_from(*v).map_err(|_| "down overflow")
                }
            })
            .collect::<Result<_, _>>()?;
        let biome: Vec<RBiome> = self
            .map
            .biome
            .iter()
            .map(|b| biome_from_tag(*b))
            .collect::<Result<_, _>>()?;
        let m = RealmMap {
            size: usize::try_from(self.map.size).map_err(|_| "size overflow")?,
            sea_level: self.map.sea_level,
            elevation: self.map.elevation.clone(),
            filled: self.map.filled.clone(),
            down,
            flow: self.map.flow.clone(),
            river: self.map.river.clone(),
            lake: self.map.lake.clone(),
            temperature: self.map.temperature.clone(),
            rain: self.map.rain.clone(),
            biome,
        };
        let actual_digest = fingerprint(self.seed, &p, &m)?;
        validate_drainage(&m.down, m.size)?;
        if actual_digest != self.digest {
            return Err("digest mismatch");
        };
        Ok((p, m))
    }
}
// A provisional, explicit scale assumption. Not game-calibrated or seam-aware.
#[allow(
    dead_code,
    reason = "retained for the unintegrated site-origin experiment"
)]
#[derive(Clone, Debug, Serialize, Deserialize)]
struct OriginModelV1 {
    sea_datum_mm: i64,
    elevation_span_mm: u32,
}
#[allow(
    dead_code,
    reason = "retained for the unintegrated site-origin experiment"
)]
impl OriginModelV1 {
    fn origin(&self, m: &RealmMap, region: usize) -> Result<i64, &'static str> {
        if self.elevation_span_mm == 0 || region >= m.elevation.len() {
            return Err("invalid origin model or region");
        }
        let value = ((m.elevation[region] as f64 - m.sea_level as f64)
            * f64::from(self.elevation_span_mm))
        .round();
        if !value.is_finite() || value < i64::MIN as f64 || value >= i64::MAX as f64 {
            return Err("origin overflow");
        }
        self.sea_datum_mm
            .checked_add(value as i64)
            .ok_or("origin overflow")
    }
}

impl StoredRealm {
    pub fn capture(seed: u64, p: &RealmParams, map: &RealmMap) -> Result<Self, &'static str> {
        StoredRealmV1::capture(seed, p, map).map(Self::V1)
    }
    pub fn checked(&self, seed: u64) -> Result<(RealmParams, RealmMap), &'static str> {
        let Self::V1(v) = self;
        v.checked(seed)
    }
}

/// Framed research realm. Its inner MessagePack payload is limited independently of
/// the enclosing snapshot; older snapshots omit this field entirely.
#[derive(Clone, Debug)]
pub struct BoundedRealm(StoredRealm);
impl BoundedRealm {
    pub fn capture(seed: u64, params: &RealmParams, map: &RealmMap) -> Result<Self, &'static str> {
        StoredRealm::capture(seed, params, map).map(Self)
    }
    pub fn checked(&self, seed: u64) -> Result<(RealmParams, RealmMap), &'static str> {
        self.0.checked(seed)
    }
}
impl Serialize for BoundedRealm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::Error;
        let bytes = rmp_serde::to_vec_named(&self.0).map_err(S::Error::custom)?;
        if bytes.len() > MAX_WIRE_BYTES {
            return Err(S::Error::custom("realm payload too large"));
        }
        serializer.serialize_bytes(&bytes)
    }
}
impl<'de> Deserialize<'de> for BoundedRealm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{Error, Visitor};
        struct Framed;
        impl<'de> Visitor<'de> for Framed {
            type Value = BoundedRealm;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a bounded MessagePack realm binary payload")
            }
            fn visit_bytes<E: Error>(self, bytes: &[u8]) -> Result<Self::Value, E> {
                decode_stored(bytes).map(BoundedRealm).map_err(E::custom)
            }
            fn visit_borrowed_bytes<E: Error>(self, bytes: &'de [u8]) -> Result<Self::Value, E> {
                self.visit_bytes(bytes)
            }
            fn visit_byte_buf<E: Error>(self, bytes: Vec<u8>) -> Result<Self::Value, E> {
                self.visit_bytes(&bytes)
            }
        }
        deserializer.deserialize_bytes(Framed)
    }
}

#[cfg(test)]
mod framed_tests {
    use super::*;
    struct Binary<'a>(&'a [u8]);
    impl Serialize for Binary<'_> {
        fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_bytes(self.0)
        }
    }
    #[derive(Serialize)]
    struct Outer<'a, T: Serialize> {
        seed: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        realm: Option<T>,
        other: Binary<'a>,
    }
    #[derive(Deserialize)]
    struct Read {
        seed: u64,
        #[serde(default)]
        realm: Option<BoundedRealm>,
        #[serde(rename = "other")]
        _other: serde::de::IgnoredAny,
    }
    #[test]
    fn malformed_hydrology_is_not_accepted_as_a_stored_realm() {
        let p = RealmParams {
            size: 32,
            ..Default::default()
        };
        let mut m = super::super::generate(3, &p);
        assert!(StoredRealm::capture(3, &p, &m).is_ok());
        m.filled[0] = m.elevation[0] - 1.0;
        assert!(
            StoredRealm::capture(3, &p, &m).is_err(),
            "filled height below the ground"
        );
        m = super::super::generate(3, &p);
        m.flow[0] = -1.0;
        assert!(
            StoredRealm::capture(3, &p, &m).is_err(),
            "negative accumulated flow"
        );
    }
    #[test]
    fn missing_legacy_field_and_valid_framed_roundtrip() {
        let legacy = Outer::<Binary<'_>> {
            seed: 3,
            realm: None,
            other: Binary(&[1, 2, 3]),
        };
        let bytes = rmp_serde::to_vec_named(&legacy).unwrap();
        let decoded: Read = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(decoded.seed, 3);
        assert!(decoded.realm.is_none());
        let p = RealmParams {
            size: 32,
            ..Default::default()
        };
        let m = super::super::generate(3, &p);
        let realm = BoundedRealm::capture(3, &p, &m).unwrap();
        let out = Outer {
            seed: 3,
            realm: Some(&realm),
            other: Binary(&[7, 8]),
        };
        let bytes = rmp_serde::to_vec_named(&out).unwrap();
        let decoded: Read = rmp_serde::from_slice(&bytes).unwrap();
        assert!(decoded.realm.unwrap().checked(3).is_ok());
    }
    #[test]
    fn embedded_realm_cap_does_not_cap_other_snapshot_bytes() {
        let oversized = vec![0u8; MAX_WIRE_BYTES + 1];
        let invalid = Outer {
            seed: 3,
            realm: Some(Binary(&oversized)),
            other: Binary(&[]),
        };
        let bytes = rmp_serde::to_vec_named(&invalid).unwrap();
        assert!(rmp_serde::from_slice::<Read>(&bytes).is_err());
        let legacy = Outer::<Binary<'_>> {
            seed: 3,
            realm: None,
            other: Binary(&oversized),
        };
        let bytes = rmp_serde::to_vec_named(&legacy).unwrap();
        assert!(bytes.len() > MAX_WIRE_BYTES);
        let decoded: Read = rmp_serde::from_slice(&bytes).unwrap();
        assert!(decoded.realm.is_none());
    }
}
