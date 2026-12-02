// SPDX-License-Identifier: BSD-3-Clause
// Copyright 2025. Triad National Security, LLC.

use std::collections::HashMap;

use crate::{
    ast::*,
    ir::{DefinitionSize, ValidatedDefinition},
    XdrError,
};

pub type SizeTab = HashMap<String, DefinitionSize>;

#[derive(Debug)]
pub struct ValidatedSymbolTable {
    tab: HashMap<UnresolvedName, ValidatedDefinition>,
    size_tab: SizeTab,
}

impl ValidatedSymbolTable {
    pub fn new_empty() -> ValidatedSymbolTable {
        ValidatedSymbolTable {
            tab: HashMap::<String, ValidatedDefinition>::new(),
            size_tab: SizeTab::new(),
        }
    }

    pub fn insert_definition(&mut self, name: String, def: ValidatedDefinition) {
        if let ValidatedDefinition::Enum(ref e) = def {
            // Enumeration variants are added to the global symbol table as constants:
            for variant in &e.variants {
                let name = variant.0.clone();
                let value: u64 = variant
                    .1
                    .try_into()
                    .expect("Enum variants < 0 are not supported.");

                let var_def = ValidatedDefinition::Const(ConstDefinition {
                    name: name.clone(),
                    value,
                });

                if self.tab.insert(name.clone(), var_def).is_some() {
                    panic!("Error: multiple definitions of '{name}'.");
                }
            }
        }

        if self.tab.insert(name.clone(), def).is_some() {
            panic!("Error: multiple definitions of '{name}'.");
        }
    }

    pub fn insert_size(&mut self, name: String, size: DefinitionSize) {
        if self.size_tab.insert(name.clone(), size).is_some() {
            panic!("Error: multiple definitions of '{name}'.");
        }
    }

    /// Tries to resolve a name to its underlying type.
    pub fn lookup_definition_fallible(&self, name: &str) -> Result<&ValidatedDefinition, XdrError> {
        match self.tab.get(name) {
            Some(ent) => Ok(ent),
            None => Err(XdrError::UndefinedName(name.to_string())),
        }
    }

    pub fn lookup_definition(&self, name: &str) -> &ValidatedDefinition {
        self.lookup_definition_fallible(name)
            .unwrap_or_else(|_| panic!("Could not find name \"{name}\""))
    }

    pub fn lookup_size(&self, name: &str) -> &DefinitionSize {
        self.size_tab
            .get(name)
            .unwrap_or_else(|| panic!("could not find size information for type \"{name}\""))
    }
}
