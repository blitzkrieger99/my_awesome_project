pub mod definition;
pub mod registry;

pub use definition::BlockDefinition;
pub use registry::BlockRegistry;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Block {
    id: u16,
}

impl Block {
    pub const AIR: Self = Self { id: 0 };
    pub const GRASS: Self = Self { id: 1 };
    pub const DIRT: Self = Self { id: 2 };
    pub const STONE: Self = Self { id: 3 };

    pub const fn new(id: u16) -> Self {
        Self { id }
    }

    pub const fn id(&self) -> u16 {
        self.id
    }

    pub const fn is_air(&self) -> bool {
        self.id == 0
    }
}
