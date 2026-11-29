use super::{generate, RBiome, RealmMap, RealmParams};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

// Experimental canonical byte schema. V1 denotes this schema, not a frozen generator.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum RealmReceipt {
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
pub(super) fn fingerprint(
    seed: u64,
    p: &RealmParams,
    m: &RealmMap,
) -> Result<[u8; 32], &'static str> {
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
pub(super) fn verify_regenerated(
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
    let generated = generate(seed, p);
    verify(receipt, seed, p, &generated)
}
