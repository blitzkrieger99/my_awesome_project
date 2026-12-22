use crate::Block;

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub struct Chunk {
    blocks: [Block; CHUNK_VOLUME],
    dirty: bool,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            blocks: [Block::AIR; CHUNK_VOLUME],
            dirty: true,
        }
    }

    pub fn get_block(&self, x: usize, y: usize, z: usize) -> Option<&Block> {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return None;
        }

        let index = x + CHUNK_SIZE * (z + CHUNK_SIZE * y);

        self.blocks.get(index)
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, block: Block) -> bool {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return false;
        }

        let index = x + CHUNK_SIZE * (z + CHUNK_SIZE * y);

        if self.blocks[index] == block {
            return true;
        }

        self.blocks[index] = block;
        self.dirty = true;

        true
    }

    pub fn blocks(&self) -> &[Block; CHUNK_VOLUME] {
        &self.blocks
    }

    pub fn fill(&mut self, block: Block) {
        self.blocks.fill(block);
        self.dirty = true;
    }

    pub fn clear(&mut self) {
        self.fill(Block::AIR);
    }

    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn set_dirty(&mut self, dirty: bool) {
        self.dirty = dirty;
    }
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ChunkPosition {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPosition {
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub const fn offset(&self, x: i32, y: i32, z: i32) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            z: self.z + z,
        }
    }
}
