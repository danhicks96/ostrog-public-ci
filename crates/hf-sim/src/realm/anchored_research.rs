//! Experimental versioned realm elevation boundary for new-site research.
//!
//! This research draft is not connected to WorldSetup or normal site generation.
//! Its experimental metadata can be included in snapshots, but real save integration
//! has not yet been validated. Normalized coarse samples do not represent physical
//! elevation or water stage.

use serde::{Deserialize, Serialize};

use super::{generate, RBiome, RealmMap, RealmParams};

#[path = "research_provenance.rs"]
mod research_provenance;
#[path = "research_stored_realm.rs"]
pub mod research_stored_realm;

/// Wire-level research choice. A missing future optional field must mean Legacy.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub enum ElevationProfile {
    #[default]
    Legacy,
    SharedV1(RealmInputs),
}

/// V1 retains its complete generating inputs. The map is generated internally so a
/// caller cannot bind an unrelated map to the claimed seed. The generator itself is
/// not yet frozen across versions, so this is not ready for save integration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RealmInputs {
    pub seed: u64,
    pub size: u16,
    pub sea_fraction: f32,
    pub ranges: u32,
    pub north_temp: f32,
    pub south_temp: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElevationError {
    WrongSeed,
    InvalidParameters,
    InvalidRegion,
    InvalidLocalCoordinate,
    OutsideRealm,
}

/// Kept immutable after construction; it cannot be deserialized as a validated map.
pub struct AnchoredElevation {
    map: RealmMap,
}

impl ElevationProfile {
    /// Preparing Legacy never generates or changes a map. V1 is explicit and fallible.
    pub fn prepare(&self, world_seed: u64) -> Result<Option<AnchoredElevation>, ElevationError> {
        let Self::SharedV1(inputs) = self else {
            return Ok(None);
        };
        if inputs.seed != world_seed {
            return Err(ElevationError::WrongSeed);
        }
        // Provisional resource limits, not a claim about canonical world dimensions.
        if !(2..=512).contains(&inputs.size)
            || inputs.ranges > 32
            || !inputs.sea_fraction.is_finite()
            || !(0.0..1.0).contains(&inputs.sea_fraction)
            || !inputs.north_temp.is_finite()
            || !inputs.south_temp.is_finite()
        {
            return Err(ElevationError::InvalidParameters);
        }
        let params = RealmParams {
            size: inputs.size as usize,
            sea_fraction: inputs.sea_fraction,
            ranges: inputs.ranges,
            north_temp: inputs.north_temp,
            south_temp: inputs.south_temp,
        };
        let map = generate(inputs.seed, &params);
        if !map.sea_level.is_finite()
            || map
                .elevation
                .iter()
                .chain(&map.filled)
                .chain(&map.rain)
                .chain(&map.flow)
                .chain(&map.temperature)
                .any(|v| !v.is_finite())
        {
            return Err(ElevationError::InvalidParameters);
        }
        Ok(Some(AnchoredElevation { map }))
    }
}

impl AnchoredElevation {
    /// 256 subunits per region; 0 and 256 are shared mathematical boundaries.
    /// Values are normalized realm elevations only, never a local physical z level.
    pub fn sample(&self, region: usize, x: u16, y: u16) -> Result<f64, ElevationError> {
        const SUB: i64 = 256;
        if region >= self.map.elevation.len() {
            return Err(ElevationError::InvalidRegion);
        }
        if x > 256 || y > 256 {
            return Err(ElevationError::InvalidLocalCoordinate);
        }
        fn axis(v: i64, n: usize) -> Option<(usize, usize, f64)> {
            let shifted = v.checked_sub(128)?;
            let base = shifted.div_euclid(256);
            let t = shifted.rem_euclid(256) as f64 / 256.0;
            if base < 0 || (base as usize).checked_add(1)? >= n {
                return None;
            }
            Some((base as usize, base as usize + 1, t))
        }
        let rx = (region % self.map.size) as i64;
        let ry = (region / self.map.size) as i64;
        let wx = rx.checked_mul(SUB).and_then(|v| v.checked_add(x as i64));
        let wy = ry.checked_mul(SUB).and_then(|v| v.checked_add(y as i64));
        let (x0, x1, tx) = axis(wx.ok_or(ElevationError::OutsideRealm)?, self.map.size)
            .ok_or(ElevationError::OutsideRealm)?;
        let (y0, y1, ty) = axis(wy.ok_or(ElevationError::OutsideRealm)?, self.map.size)
            .ok_or(ElevationError::OutsideRealm)?;
        let v = |xx, yy| self.map.elevation[yy * self.map.size + xx] as f64;
        Ok((1.0 - ty) * ((1.0 - tx) * v(x0, y0) + tx * v(x1, y0))
            + ty * ((1.0 - tx) * v(x0, y1) + tx * v(x1, y1)))
    }
}

/// Explicitly configured site frame; values are illustrative until calibrated.
/// Serialized input is untrusted and cannot be used until validated.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RawVerticalFrame {
    pub world_origin_mm: i64,
    pub millimeters_per_level: u32,
    pub z_min: i32,
    pub z_max: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerticalFrameError {
    InvalidScale,
    InvalidBounds,
    Overflow,
    OutsideSite,
    BetweenLevels,
}

/// Experimental metadata only: it neither generates terrain nor supplies water.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SiteVerticalFrame {
    V1 {
        seed: u64,
        place: u64,
        frame: RawVerticalFrame,
        inputs: RealmInputs,
        region: u32,
        receipt: research_provenance::RealmReceipt,
    },
}

impl SiteVerticalFrame {
    /// Research-only: bind an explicit frame to a regenerated realm and region.
    pub fn try_new(
        inputs: RealmInputs,
        region: u32,
        frame: RawVerticalFrame,
    ) -> Result<Self, &'static str> {
        let profile = ElevationProfile::SharedV1(inputs.clone());
        let prepared = profile
            .prepare(inputs.seed)
            .map_err(|_| "invalid realm inputs")?
            .ok_or("missing realm")?;
        if region as usize >= prepared.map.elevation.len() {
            return Err("invalid region");
        }
        frame.validate().map_err(|_| "invalid frame")?;
        let params = RealmParams {
            size: inputs.size as usize,
            sea_fraction: inputs.sea_fraction,
            ranges: inputs.ranges,
            north_temp: inputs.north_temp,
            south_temp: inputs.south_temp,
        };
        let sha256 = research_provenance::fingerprint(inputs.seed, &params, &prepared.map)?;
        let place = crate::setup::place_of(inputs.seed, &prepared.map, region as usize);
        Ok(Self::V1 {
            seed: inputs.seed,
            place,
            frame,
            inputs,
            region,
            receipt: research_provenance::RealmReceipt::V1 { sha256 },
        })
    }

    /// Verify against persisted realm data without rerunning the realm generator.
    pub fn validate_for_stored(
        &self,
        seed: u64,
        place: u64,
        z_min: i32,
        z_max: i32,
        stored: &research_stored_realm::BoundedRealm,
    ) -> Result<VerticalFrame, &'static str> {
        let Self::V1 {
            seed: expected_seed,
            place: expected_place,
            frame,
            inputs,
            region,
            receipt,
        } = self;
        if *expected_seed != seed || inputs.seed != seed || *expected_place != place {
            return Err("site binding mismatch");
        }
        if frame.z_min != z_min || frame.z_max != z_max {
            return Err("site bounds mismatch");
        }
        let (p, map) = stored.checked(seed)?;
        if p.size != inputs.size as usize
            || p.ranges != inputs.ranges
            || p.sea_fraction.to_bits() != inputs.sea_fraction.to_bits()
            || p.north_temp.to_bits() != inputs.north_temp.to_bits()
            || p.south_temp.to_bits() != inputs.south_temp.to_bits()
        {
            return Err("realm parameters mismatch");
        }
        let research_provenance::RealmReceipt::V1 { sha256 } = receipt;
        if research_provenance::fingerprint(seed, &p, &map)? != *sha256 {
            return Err("frame realm mismatch");
        }
        if *region as usize >= map.elevation.len()
            || crate::setup::place_of(seed, &map, *region as usize) != place
        {
            return Err("region and site mismatch");
        }
        frame.validate().map_err(|_| "invalid vertical frame")
    }

    /// Reject a frame bound to a different world, site, or local grid.
    pub fn validate_for(
        &self,
        seed: u64,
        place: u64,
        z_min: i32,
        z_max: i32,
    ) -> Result<VerticalFrame, &'static str> {
        let Self::V1 {
            seed: expected_seed,
            place: expected_place,
            frame,
            inputs,
            region,
            receipt,
        } = self;
        if *expected_seed != seed || *expected_place != place {
            return Err("vertical frame belongs to another world or site");
        }
        if frame.z_min != z_min || frame.z_max != z_max {
            return Err("vertical frame bounds differ from site grid");
        }
        if inputs.seed != seed {
            return Err("realm seed mismatch");
        }
        let params = RealmParams {
            size: inputs.size as usize,
            sea_fraction: inputs.sea_fraction,
            ranges: inputs.ranges,
            north_temp: inputs.north_temp,
            south_temp: inputs.south_temp,
        };
        research_provenance::verify_regenerated(receipt, seed, &params)?;
        let map = generate(seed, &params);
        if *region as usize >= map.elevation.len()
            || crate::setup::place_of(seed, &map, *region as usize) != place
        {
            return Err("region and site mismatch");
        }
        frame.validate().map_err(|_| "invalid vertical frame")
    }
}

/// Validated site-local z frame.

pub struct VerticalFrame {
    origin_mm: i64,
    mm_per_level: i64,
    z_min: i32,
    z_max: i32,
}

impl RawVerticalFrame {
    pub fn validate(&self) -> Result<VerticalFrame, VerticalFrameError> {
        if self.millimeters_per_level == 0 {
            return Err(VerticalFrameError::InvalidScale);
        }
        if self.z_min > self.z_max {
            return Err(VerticalFrameError::InvalidBounds);
        }
        let frame = VerticalFrame {
            origin_mm: self.world_origin_mm,
            mm_per_level: i64::from(self.millimeters_per_level),
            z_min: self.z_min,
            z_max: self.z_max,
        };
        frame.to_world_mm(self.z_min)?;
        frame.to_world_mm(self.z_max)?;
        Ok(frame)
    }
}

impl VerticalFrame {
    pub fn to_world_mm(&self, z: i32) -> Result<i64, VerticalFrameError> {
        if z < self.z_min || z > self.z_max {
            return Err(VerticalFrameError::OutsideSite);
        }
        i64::from(z)
            .checked_mul(self.mm_per_level)
            .and_then(|delta| self.origin_mm.checked_add(delta))
            .ok_or(VerticalFrameError::Overflow)
    }

    /// Exact conversion only; choosing a rounding rule requires a separate terrain policy.
    pub fn to_local_z(&self, world_mm: i64) -> Result<i32, VerticalFrameError> {
        let delta = world_mm
            .checked_sub(self.origin_mm)
            .ok_or(VerticalFrameError::Overflow)?;
        if delta % self.mm_per_level != 0 {
            return Err(VerticalFrameError::BetweenLevels);
        }
        let z = i32::try_from(delta / self.mm_per_level)
            .map_err(|_| VerticalFrameError::OutsideSite)?;
        if z < self.z_min || z > self.z_max {
            return Err(VerticalFrameError::OutsideSite);
        }
        Ok(z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(seed: u64) -> RealmInputs {
        let p = RealmParams::default();
        RealmInputs {
            seed,
            size: p.size as u16,
            sea_fraction: p.sea_fraction,
            ranges: p.ranges,
            north_temp: p.north_temp,
            south_temp: p.south_temp,
        }
    }

    #[test]
    fn legacy_and_wire_defaults_do_not_select_a_new_field() {
        #[derive(Serialize, Deserialize)]
        struct Holder {
            seed: u64,
            #[serde(default, skip_serializing_if = "is_legacy")]
            profile: ElevationProfile,
        }
        fn is_legacy(p: &ElevationProfile) -> bool {
            matches!(p, ElevationProfile::Legacy)
        }
        let old: Holder = serde_json::from_str(r#"{"seed":3}"#).unwrap();
        assert!(old.profile.prepare(old.seed).unwrap().is_none());
        assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"seed":3}"#);
        let encoded = rmp_serde::to_vec_named(&old).unwrap();
        let decoded: Holder = rmp_serde::from_slice(&encoded).unwrap();
        assert!(decoded.profile.prepare(decoded.seed).unwrap().is_none());
    }

    #[test]
    fn distinct_site_origins_preserve_exact_world_heights() {
        let raw_a = RawVerticalFrame {
            world_origin_mm: 1_000,
            millimeters_per_level: 2_000,
            z_min: -16,
            z_max: 8,
        };
        let raw_b = RawVerticalFrame {
            world_origin_mm: 3_000,
            ..raw_a.clone()
        };
        let a = raw_a.validate().unwrap();
        let b = raw_b.validate().unwrap();
        assert_eq!(a.to_world_mm(2), Ok(5_000));
        assert_eq!(b.to_world_mm(1), Ok(5_000));
        assert_eq!(a.to_local_z(5_000), Ok(2));
        assert_eq!(b.to_local_z(5_000), Ok(1));
        assert_eq!(a.to_local_z(5_001), Err(VerticalFrameError::BetweenLevels));
        assert_eq!(a.to_world_mm(9), Err(VerticalFrameError::OutsideSite));
        let wire = rmp_serde::to_vec_named(&raw_a).unwrap();
        let restored: RawVerticalFrame = rmp_serde::from_slice(&wire).unwrap();
        assert_eq!(restored.validate().unwrap().to_world_mm(2), Ok(5_000));
        let mut shifted = raw_a.clone();
        shifted.world_origin_mm = 2_000;
        assert_eq!(
            shifted.validate().unwrap().to_local_z(5_000),
            Err(VerticalFrameError::BetweenLevels)
        );
        let mut zero = raw_a.clone();
        zero.millimeters_per_level = 0;
        assert!(matches!(
            zero.validate(),
            Err(VerticalFrameError::InvalidScale)
        ));
        let mut overflow = raw_a;
        overflow.world_origin_mm = i64::MAX;
        assert!(matches!(
            overflow.validate(),
            Err(VerticalFrameError::Overflow)
        ));
    }

    #[test]
    fn explicit_profile_roundtrips_its_inputs() {
        let p = ElevationProfile::SharedV1(inputs(3));
        let bytes = rmp_serde::to_vec_named(&p).unwrap();
        let restored: ElevationProfile = rmp_serde::from_slice(&bytes).unwrap();
        let before = p.prepare(3).unwrap().unwrap();
        let after = restored.prepare(3).unwrap().unwrap();
        assert_eq!(before.sample(8517, 37, 99), after.sample(8517, 37, 99));
    }

    #[test]
    fn explicit_profile_rejects_wrong_and_invalid_inputs() {
        let p = ElevationProfile::SharedV1(inputs(3));
        assert!(matches!(p.prepare(4), Err(ElevationError::WrongSeed)));
        let mut bad = inputs(3);
        bad.sea_fraction = f32::NAN;
        assert!(matches!(
            ElevationProfile::SharedV1(bad).prepare(3),
            Err(ElevationError::InvalidParameters)
        ));
        let mut full_sea = inputs(3);
        full_sea.sea_fraction = 1.0;
        assert!(matches!(
            ElevationProfile::SharedV1(full_sea).prepare(3),
            Err(ElevationError::InvalidParameters)
        ));
        let mut extreme = inputs(3);
        extreme.north_temp = f32::MAX;
        extreme.south_temp = -f32::MAX;
        assert!(matches!(
            ElevationProfile::SharedV1(extreme).prepare(3),
            Err(ElevationError::InvalidParameters)
        ));
        assert!(serde_json::from_str::<ElevationProfile>(r#"{"SharedV99":{}}"#).is_err());
    }

    #[test]
    fn matching_world_coordinates_are_order_independent() {
        let f = ElevationProfile::SharedV1(inputs(3))
            .prepare(3)
            .unwrap()
            .unwrap();
        for n in 0..=128 {
            let t = n * 2;
            assert_eq!(f.sample(8516, 256, t), f.sample(8517, 0, t));
            assert_eq!(f.sample(8708, 256, t), f.sample(8709, 0, t));
            assert_eq!(f.sample(8516, t, 256), f.sample(8708, t, 0));
            assert_eq!(f.sample(8517, t, 256), f.sample(8709, t, 0));
        }
        let c = f.sample(8516, 256, 256).unwrap();
        assert_eq!(c, f.sample(8517, 0, 256).unwrap());
        assert_eq!(c, f.sample(8708, 256, 0).unwrap());
        assert_eq!(c, f.sample(8709, 0, 0).unwrap());
        assert_eq!(
            f.sample(usize::MAX, 0, 0),
            Err(ElevationError::InvalidRegion)
        );
        assert_eq!(
            f.sample(8517, 257, 0),
            Err(ElevationError::InvalidLocalCoordinate)
        );
        assert_eq!(f.sample(0, 0, 0), Err(ElevationError::OutsideRealm));
    }
}
#[cfg(test)]
mod bound_frame_tests {
    use super::*;
    #[test]
    fn bound_frame_roundtrips_and_rejects_mismatched_realm_region_and_grid() {
        let inputs = RealmInputs {
            seed: 3,
            size: 32,
            sea_fraction: 0.42,
            ranges: 5,
            north_temp: -6.,
            south_temp: 33.,
        };
        let raw = RawVerticalFrame {
            world_origin_mm: 1000,
            millimeters_per_level: 500,
            z_min: -16,
            z_max: 8,
        };
        let frame = SiteVerticalFrame::try_new(inputs, 10, raw).unwrap();
        let bytes = rmp_serde::to_vec_named(&frame).unwrap();
        let frame: SiteVerticalFrame = rmp_serde::from_slice(&bytes).unwrap();
        let SiteVerticalFrame::V1 { seed, place, .. } = &frame;
        assert!(frame.validate_for(*seed, *place, -16, 8).is_ok());
        let rp = RealmParams {
            size: 32,
            ..Default::default()
        };
        let map = generate(*seed, &rp);
        let stored = research_stored_realm::BoundedRealm::capture(*seed, &rp, &map).unwrap();
        let bytes = rmp_serde::to_vec_named(&stored).unwrap();
        let loaded: research_stored_realm::BoundedRealm = rmp_serde::from_slice(&bytes).unwrap();
        assert!(frame
            .validate_for_stored(*seed, *place, -16, 8, &loaded)
            .is_ok());
        let other =
            research_stored_realm::BoundedRealm::capture(*seed + 1, &rp, &generate(*seed + 1, &rp))
                .unwrap();
        assert!(frame
            .validate_for_stored(*seed, *place, -16, 8, &other)
            .is_err());
        assert!(frame.validate_for(*seed + 1, *place, -16, 8).is_err());
        assert!(frame.validate_for(*seed, *place, -15, 8).is_err());
        let mut corrupted = frame.clone();
        let SiteVerticalFrame::V1 { inputs, .. } = &mut corrupted;
        inputs.north_temp += 1.;
        assert!(corrupted.validate_for(*seed, *place, -16, 8).is_err());
        let mut wrong_region = frame.clone();
        let SiteVerticalFrame::V1 { region, .. } = &mut wrong_region;
        *region = u32::MAX;
        assert!(wrong_region.validate_for(*seed, *place, -16, 8).is_err());
    }
}
