pub mod generator;

pub use generator::WorldGenerator;

use std::collections::HashMap;

use crate::{Block, BlockRegistry, CHUNK_SIZE, Chunk, ChunkPosition};

pub struct World {
    chunks: HashMap<ChunkPosition, Chunk>,
    block_registry: BlockRegistry,
}

impl World {
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
            block_registry: BlockRegistry::new(),
        }
    }

    // create a new chunk if it doesn't exist yet
    pub fn create_chunk(&mut self, position: ChunkPosition) -> bool {
        if self.has_chunk(&position) {
            return false;
        }

        self.add_chunk(position, Chunk::new());
        true
    }

    pub fn generate_chunk(&mut self, generator: &WorldGenerator, position: ChunkPosition) -> bool {
        if self.has_chunk(&position) {
            return false;
        }

        let chunk = generator.generate(position);
        self.add_chunk(position, chunk);

        true
    }

    // add a ready-made chunk, replacing the existing one if the position matches
    pub fn add_chunk(&mut self, position: ChunkPosition, chunk: Chunk) -> Option<Chunk> {
        self.chunks.insert(position, chunk)
    }

    pub fn remove_chunk(&mut self, position: &ChunkPosition) -> Option<Chunk> {
        self.chunks.remove(position)
    }

    pub fn get_chunk(&self, position: &ChunkPosition) -> Option<&Chunk> {
        self.chunks.get(position)
    }

    pub fn get_chunk_mut(&mut self, position: &ChunkPosition) -> Option<&mut Chunk> {
        self.chunks.get_mut(position)
    }

    pub fn get_block(&self, x: i32, y: i32, z: i32) -> Option<&Block> {
        let size = CHUNK_SIZE as i32;

        let position =
            ChunkPosition::new(x.div_euclid(size), y.div_euclid(size), z.div_euclid(size));

        let local_x = x.rem_euclid(size) as usize;
        let local_y = y.rem_euclid(size) as usize;
        let local_z = z.rem_euclid(size) as usize;

        self.get_chunk(&position)?
            .get_block(local_x, local_y, local_z)
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: Block) -> bool {
        let size = CHUNK_SIZE as i32;

        let position =
            ChunkPosition::new(x.div_euclid(size), y.div_euclid(size), z.div_euclid(size));

        let local_x = x.rem_euclid(size) as usize;
        let local_y = y.rem_euclid(size) as usize;
        let local_z = z.rem_euclid(size) as usize;

        match self.get_chunk_mut(&position) {
            Some(chunk) => chunk.set_block(local_x, local_y, local_z, block),
            None => false,
        }
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn has_chunk(&self, position: &ChunkPosition) -> bool {
        self.chunks.contains_key(position)
    }

    pub fn chunks(&self) -> impl Iterator<Item = (&ChunkPosition, &Chunk)> {
        self.chunks.iter()
    }

    pub fn block_registry(&self) -> &BlockRegistry {
        &self.block_registry
    }

    pub fn block_registry_mut(&mut self) -> &mut BlockRegistry {
        &mut self.block_registry
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
