use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    pub name: String,
    pub version: String,
    pub description: String,
    pub enabled: bool,
    pub compatible: bool,
}

impl Plugin {
    pub fn new(
        name: &str,
        version: &str,
        description: &str,
    ) -> Self {
        Self {
            name: name.to_string(),
            version: version.to_string(),
            description: description.to_string(),
            enabled: false,
            compatible: false,
        }
    }
}
