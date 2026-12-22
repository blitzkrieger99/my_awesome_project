use std::collections::HashMap;

use crate::BlockDefinition;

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
