//! The grid's chunks: an ordered map from chunk key to chunk with a dense lookup index.
//!
//! `WorldGrid::get` runs for every tile a colonist looks at, and a `BTreeMap` search per read
//! was about a quarter of a busy tick. Here the chunks live in a vector and a flat index over
//! their bounding box finds one in a few instructions. Iteration is still in ascending key
//! order and the map serializes exactly as the `BTreeMap` did, so saves and digests do not
//! change.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::chunk::Chunk;
use super::grid::ChunkKey;

const NONE: u32 = u32::MAX;

#[derive(Clone, Debug, Default)]
pub struct ChunkMap {
    /// Chunks in insertion order; never removed.
    store: Vec<Chunk>,
    /// Key -> slot in `store`, ascending by key (the iteration order).
    order: BTreeMap<ChunkKey, u32>,
    /// Lowest key of the index box, and its size in chunks.
    lo: ChunkKey,
    dims: (usize, usize, usize),
    /// Slot per cell of the bounding box, `NONE` where there is no chunk.
    index: Vec<u32>,
}

impl ChunkMap {
    pub fn new() -> ChunkMap {
        ChunkMap::default()
    }

    #[inline]
    fn cell(&self, k: &ChunkKey) -> Option<usize> {
        let x = k.0.wrapping_sub(self.lo.0) as u32 as usize;
        let y = k.1.wrapping_sub(self.lo.1) as u32 as usize;
        let z = k.2.wrapping_sub(self.lo.2) as u32 as usize;
        if x < self.dims.0 && y < self.dims.1 && z < self.dims.2 {
            Some((z * self.dims.1 + y) * self.dims.0 + x)
        } else {
            None
        }
    }

    #[inline]
    fn slot(&self, k: &ChunkKey) -> Option<usize> {
        match self.index[self.cell(k)?] {
            NONE => None,
            s => Some(s as usize),
        }
    }

    #[inline]
    pub fn get(&self, k: &ChunkKey) -> Option<&Chunk> {
        let s = self.slot(k)?;
        Some(&self.store[s])
    }

    #[inline]
    pub fn get_mut(&mut self, k: &ChunkKey) -> Option<&mut Chunk> {
        let s = self.slot(k)?;
        Some(&mut self.store[s])
    }

    pub fn contains_key(&self, k: &ChunkKey) -> bool {
        self.slot(k).is_some()
    }

    pub fn len(&self) -> usize {
        self.store.len()
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// Add a chunk, replacing any at the same key.
    pub fn insert(&mut self, k: ChunkKey, c: Chunk) {
        if let Some(s) = self.slot(&k) {
            self.store[s] = c;
            return;
        }
        let s = self.store.len() as u32;
        self.store.push(c);
        self.order.insert(k, s);
        if self.cell(&k).is_none() {
            self.reindex();
        } else {
            let at = self.cell(&k).expect("inside the bounding box");
            self.index[at] = s;
        }
    }

    /// Size the index box to every key and refill it.
    fn reindex(&mut self) {
        let (mut lo, mut hi) = (ChunkKey::default(), ChunkKey::default());
        for (n, k) in self.order.keys().enumerate() {
            if n == 0 {
                (lo, hi) = (*k, *k);
            }
            lo = (lo.0.min(k.0), lo.1.min(k.1), lo.2.min(k.2));
            hi = (hi.0.max(k.0), hi.1.max(k.1), hi.2.max(k.2));
        }
        self.lo = lo;
        self.dims = (
            (hi.0 - lo.0 + 1) as usize,
            (hi.1 - lo.1 + 1) as usize,
            (hi.2 - lo.2 + 1) as usize,
        );
        self.index = vec![NONE; self.dims.0 * self.dims.1 * self.dims.2];
        let keys: Vec<(ChunkKey, u32)> = self.order.iter().map(|(k, s)| (*k, *s)).collect();
        for (k, s) in keys {
            let at = self.cell(&k).expect("inside the bounding box");
            self.index[at] = s;
        }
    }

    /// Keys in ascending order.
    pub fn keys(&self) -> impl Iterator<Item = &ChunkKey> {
        self.order.keys()
    }

    /// Entries in ascending key order.
    pub fn iter(&self) -> impl Iterator<Item = (&ChunkKey, &Chunk)> {
        self.order
            .iter()
            .map(|(k, &s)| (k, &self.store[s as usize]))
    }

    /// Chunks in no particular order.
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut Chunk> {
        self.store.iter_mut()
    }
}

impl<'a> IntoIterator for &'a ChunkMap {
    type Item = (&'a ChunkKey, &'a Chunk);
    type IntoIter = Box<dyn Iterator<Item = (&'a ChunkKey, &'a Chunk)> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

impl Serialize for ChunkMap {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(self.iter())
    }
}

impl<'de> Deserialize<'de> for ChunkMap {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<ChunkMap, D::Error> {
        let mut by_key = BTreeMap::<ChunkKey, Chunk>::deserialize(d)?;
        let mut m = ChunkMap::new();
        while let Some((k, c)) = by_key.pop_first() {
            m.store.push(c);
            m.order.insert(k, (m.store.len() - 1) as u32);
        }
        if !m.store.is_empty() {
            m.reindex();
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tile::Tile;

    fn chunk(n: u16) -> Chunk {
        let mut c = Chunk::filled(Tile::AIR);
        c.version = n as u64;
        c
    }

    #[test]
    fn reads_match_a_btreemap_and_order_is_by_key() {
        let mut m = ChunkMap::new();
        let mut b = BTreeMap::new();
        // Out of order and growing the bounding box both ways, negative keys included.
        let keys = [
            (5, 5, 3),
            (-2, 9, 0),
            (5, 5, 3),
            (0, 0, -4),
            (40, -7, 2),
            (1, 1, 1),
        ];
        for (n, k) in keys.iter().enumerate() {
            m.insert(*k, chunk(n as u16));
            b.insert(*k, chunk(n as u16));
        }
        assert_eq!(m.len(), b.len());
        for x in -5..45 {
            for y in -9..12 {
                for z in -5..5 {
                    let k = (x, y, z);
                    assert_eq!(m.get(&k).map(|c| c.version), b.get(&k).map(|c| c.version));
                    assert_eq!(m.contains_key(&k), b.contains_key(&k));
                }
            }
        }
        assert!(m.keys().eq(b.keys()));
        assert!(m
            .iter()
            .map(|(_, c)| c.version)
            .eq(b.values().map(|c| c.version)));
    }

    #[test]
    fn saves_as_the_btreemap_did() {
        let mut m = ChunkMap::new();
        let mut b = BTreeMap::new();
        for (n, k) in [(3, 1, 0), (-1, 2, 5), (0, 0, 0)].into_iter().enumerate() {
            m.insert(k, chunk(n as u16));
            b.insert(k, chunk(n as u16));
        }
        let (bm, bb) = (
            bincode::serialize(&m).unwrap(),
            bincode::serialize(&b).unwrap(),
        );
        assert_eq!(bm, bb);
        let back: ChunkMap = bincode::deserialize(&bm).unwrap();
        assert!(back.keys().eq(m.keys()));
        assert!(back.get(&(-1, 2, 5)).is_some());
        assert!(back.get(&(9, 9, 9)).is_none());
    }

    #[test]
    fn empty_map_reads_nothing() {
        let m = ChunkMap::new();
        assert!(m.get(&(0, 0, 0)).is_none());
        assert!(m.is_empty());
    }
}
