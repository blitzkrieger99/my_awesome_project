pub mod block;
pub use block::{Block, BlockDefinition, BlockRegistry};

pub mod chunk;
pub use chunk::{CHUNK_SIZE, CHUNK_VOLUME, Chunk, ChunkPosition};

pub mod world;

pub fn main() {}
