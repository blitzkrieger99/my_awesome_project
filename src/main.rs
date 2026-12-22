pub mod world;

pub use world::{World, WorldGenerator, WorldSerializer};

pub mod block;
pub mod chunk;

pub use block::{Block, BlockDefinition, BlockRegistry};
pub use chunk::{CHUNK_SIZE, CHUNK_VOLUME, Chunk, ChunkPosition};

pub fn main() {
    let mut world = World::new();
    let generator = WorldGenerator::new(12345);

    world.generate_chunk(&generator, ChunkPosition::new(0, 0, 0),);

    world.generate_chunk(&generator, ChunkPosition::new(0, 1, 0),);
}
