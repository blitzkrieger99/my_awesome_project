use crate::{Block, CHUNK_SIZE, Chunk, ChunkPosition};

pub struct WorldGenerator {
    seed: u64,
}

impl WorldGenerator {
    pub fn new(seed: u64) -> Self {
        Self { seed }
    }

    pub fn generate(&self, position: ChunkPosition) -> Chunk {
        let mut chunk = Chunk::new();

        let surface_height = 3;
        let dirt_depth = 2;

        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    let world_y = position.y * CHUNK_SIZE as i32 + y as i32;

                    let block = if world_y > surface_height {
                        Block::AIR
                    } else if world_y == surface_height {
                        Block::GRASS
                    } else if world_y >= surface_height - dirt_depth {
                        Block::DIRT
                    } else {
                        Block::STONE
                    };

                    chunk.set_block(x, y, z, block);
                }
            }
        }

        chunk
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }
}
