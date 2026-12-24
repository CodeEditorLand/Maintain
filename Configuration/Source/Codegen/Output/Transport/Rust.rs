//! # Codegen::Output::Transport::Rust: the Rust transport manifest renderer
//!
//! ## Contract
//!
//! - `Schema index`: declares the public `RenderRust` renderer and its private
//!   `Quote`, `Wires`, `Names`, `Entry`, `Channel` and `Classified` helpers;
//!   owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Rust` declares the Rust manifest helpers and renderer.

pub mod RenderRust;

mod Channel;

mod Classified;

mod Entry;

mod Names;

mod Quote;

mod Wires;
