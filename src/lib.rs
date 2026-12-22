pub mod compiler;
pub mod language;
pub mod validation;

#[cfg(feature = "cli")]
pub mod cli;
#[cfg(feature = "cli")]
pub mod config;
#[cfg(feature = "cli")]
pub mod editor;
#[cfg(feature = "cli")]
pub mod errors;
#[cfg(feature = "cli")]
pub mod project;
#[cfg(feature = "cli")]
pub mod report;

#[cfg(target_arch = "wasm32")]
mod wasm;
