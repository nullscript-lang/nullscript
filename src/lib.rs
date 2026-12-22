pub mod compiler;
pub mod language;
pub mod validation;

#[cfg(feature = "cli")]
pub mod cli;
#[cfg(feature = "cli")]
mod config;
#[cfg(feature = "cli")]
mod editor;
#[cfg(feature = "cli")]
mod errors;
#[cfg(feature = "cli")]
mod project;
#[cfg(feature = "cli")]
mod report;

#[cfg(target_arch = "wasm32")]
mod wasm;
