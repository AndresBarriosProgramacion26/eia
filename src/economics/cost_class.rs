use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostClass {
    pub name: String,
    pub micro_usd: u64,
}

#[derive(Debug, Default)]
pub struct CostClasses {
    classes: HashMap<String, CostClass>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CostError {
    #[error("unknown cost class: {0}")]
    UnknownClass(String),
    #[error("cost class name cannot be empty")]
    EmptyName,
}

impl CostClasses {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, name: impl Into<String>, micro_usd: u64) -> Result<(), CostError> {
        let name = name.into();
        if name.is_empty() {
            return Err(CostError::EmptyName);
        }
        self.classes
            .insert(name.clone(), CostClass { name, micro_usd });
        Ok(())
    }

    pub fn get(&self, name: &str) -> Result<&CostClass, CostError> {
        self.classes
            .get(name)
            .ok_or_else(|| CostError::UnknownClass(name.to_owned()))
    }

    pub fn list(&self) -> Vec<&CostClass> {
        let mut classes: Vec<_> = self.classes.values().collect();
        classes.sort_by(|a, b| a.name.cmp(&b.name));
        classes
    }
}
