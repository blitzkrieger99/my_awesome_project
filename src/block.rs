use std::collections::HashMap;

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

#[derive(Debug, Clone, PartialEq)]
pub struct BlockDefinition {
    name: String,
    display_name: String,

    texture: String,

    solid: bool,
    transparent: bool,
    breakable: bool,

    hardness: f32,
}

impl BlockDefinition {
    pub fn new(name: String, display_name: String, texture: String) -> Self {
        Self {
            name,
            display_name,
            texture,
            solid: true,
            transparent: false,
            breakable: true,
            hardness: 1.0,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn texture(&self) -> &str {
        &self.texture
    }

    pub const fn is_solid(&self) -> bool {
        self.solid
    }

    pub fn with_solid(mut self, solid: bool) -> Self {
        self.solid = solid;
        self
    }

    pub const fn is_transparent(&self) -> bool {
        self.transparent
    }

    pub fn with_transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    pub const fn is_breakable(&self) -> bool {
        self.breakable
    }

    pub fn with_breakable(mut self, breakable: bool) -> Self {
        self.breakable = breakable;
        self
    }

    pub const fn hardness(&self) -> f32 {
        self.hardness
    }

    pub fn with_hardness(mut self, hardness: f32) -> Self {
        self.hardness = hardness;
        self
    }
}

pub struct BlockRegistry {
    definitions: HashMap<u16, BlockDefinition>,
}

impl BlockRegistry {
    pub fn new() -> Self {
        Self {
            definitions: HashMap::new(),
        }
    }

    pub fn register(
        &mut self,
        id: u16,
        definition: BlockDefinition,
    ) -> Result<(), BlockDefinition> {
        if self.contains(id) {
            return Err(definition);
        }

        self.definitions.insert(id, definition);
        Ok(())
    }

    pub fn get(&self, id: u16) -> Option<&BlockDefinition> {
        self.definitions.get(&id)
    }

    pub fn get_by_name(&self, name: &str) -> Option<(u16, &BlockDefinition)> {
        self.definitions
            .iter()
            .find(|(_, definition)| definition.name() == name)
            .map(|(&id, definition)| (id, definition))
    }

    pub fn contains(&self, id: u16) -> bool {
        self.definitions.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }
}

impl Default for BlockRegistry {
    fn default() -> Self {
        Self::new()
    }
}
