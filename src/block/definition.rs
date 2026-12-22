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
