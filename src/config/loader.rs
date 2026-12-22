use crate::config::schema::NullScriptConfigSchema;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

// Re-export the schema as the main config type
pub type NullScriptConfig = NullScriptConfigSchema;

impl NullScriptConfig {
    /// Loads configuration from nsconfig.json with strict schema validation
    /// This will throw compilation errors if the schema doesn't match exactly
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        // Use strict schema validation
        Self::validate_json(&content)
            .with_context(|| format!("Schema validation failed for: {}", path.display()))
    }

    pub fn load_or_default(project_root: &Path) -> Result<Self> {
        let config_path = project_root.join("nsconfig.json");
        if config_path.exists() {
            Self::load_from_file(&config_path)
        } else {
            Ok(Self::default())
        }
    }

    /// Saves configuration to nsconfig.json with proper formatting
    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let content = self
            .to_pretty_json()
            .context("Failed to serialize configuration")?;

        fs::write(path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;

        Ok(())
    }

    /// Creates a default nsconfig.json file
    pub fn create_default_config(project_root: &Path) -> Result<()> {
        let config_path = project_root.join("nsconfig.json");
        let default_config = Self::default();
        default_config.save_to_file(&config_path)?;
        Ok(())
    }

    /// Validates an existing nsconfig.json file without loading it
    pub fn validate_file(path: &Path) -> Result<()> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        Self::validate_json(&content)
            .with_context(|| format!("Schema validation failed for: {}", path.display()))?;

        Ok(())
    }
}
