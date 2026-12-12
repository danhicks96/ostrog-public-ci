//! Row-major transfer of the world map to the renderer.

use hf_sim::ids::TilePos;
use hf_sim::world::{chunk::CHUNK_SIZE, WorldGrid};

/// Fill one level as `WorldGrid::get` would, with one map lookup per chunk.
pub(crate) fn write_level(grid: &WorldGrid, z: i32, out: &mut [i32]) {
    let (width, height) = (grid.width as usize, grid.height as usize);
    for y0 in (0..height).step_by(CHUNK_SIZE) {
        let rows = CHUNK_SIZE.min(height - y0);
        for x0 in (0..width).step_by(CHUNK_SIZE) {
            let cols = CHUNK_SIZE.min(width - x0);
            let key = ((x0 / CHUNK_SIZE) as i32, (y0 / CHUNK_SIZE) as i32, z);
            if let Some(chunk) = grid.chunks.get(&key) {
                for dy in 0..rows {
                    let start = (y0 + dy) * width + x0;
                    let src = &chunk.tiles[dy * CHUNK_SIZE..][..cols];
                    for (dst, tile) in out[start..][..cols].iter_mut().zip(src) {
                        *dst = tile.pack() as i32;
                    }
                }
            } else {
                for dy in 0..rows {
                    let y = y0 + dy;
                    let start = y * width + x0;
                    for (dx, dst) in out[start..][..cols].iter_mut().enumerate() {
                        let tile = grid.synthesized(TilePos::new((x0 + dx) as i32, y as i32, z));
                        *dst = tile.pack() as i32;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hf_sim::world::{Material, Tile, TileFlags};

    #[test]
    fn write_level_matches_every_tile_across_chunk_edges_and_unallocated_strata() {
        let mut grid = WorldGrid::new(67, 35, -3, 4);
        for y in 0..grid.height {
            for x in 0..grid.width {
                let i = grid.col(x, y);
                grid.ground[i] = (x + 2 * y) % 4;
                grid.bedrock[i] = if x % 2 == 0 {
                    Material::BASALT
                } else {
                    Material::GRANITE
                };
            }
        }
        for p in [
            TilePos::new(31, 31, 0),
            TilePos::new(32, 32, 0),
            TilePos::new(66, 34, 1),
        ] {
            let (_, x, y) = WorldGrid::key(p);
            let mut tile = Tile::floor(Material::WOOD);
            tile.flags = TileFlags(TileFlags::FULL | TileFlags::FIRE);
            grid.chunk_mut(p).set(x, y, tile);
        }
        let mut actual = vec![0; (grid.width * grid.height) as usize];
        for z in -4..=5 {
            write_level(&grid, z, &mut actual);
            for y in 0..grid.height {
                for x in 0..grid.width {
                    assert_eq!(
                        actual[grid.col(x, y)],
                        grid.get(TilePos::new(x, y, z)).pack() as i32,
                        "packed tile at ({x}, {y}, {z})"
                    );
                }
            }
        }
    }
}
