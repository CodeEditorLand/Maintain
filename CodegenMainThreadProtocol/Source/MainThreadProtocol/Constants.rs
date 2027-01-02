//! # CodegenMainThreadProtocol::MainThreadProtocol::Constants: the MainThread protocol generator locations and identity
//!
//! ## Contract
//!
//! - `Facts`, `Target`, `Producer`, `Renderer` and `Provenance`: the upstream
//!   fact label, generated module path, pre-render producer, renderer
//!   identity/version and derived-row provenance of
//!   `Maintain.Codegen.MainThreadProtocol`.
//! - `Direction` and `StockRoot`: the derived-row direction and the pinned
//!   stock customer directory.
//!
//! ## Limits
//!
//! - Literal labels only; the generator owns every read, write and hash.
//!
//! Schema index: `Constants` declares its children and owns no definition of
//! its own.

pub mod Direction;

pub mod Facts;

pub mod Producer;

pub mod Provenance;

pub mod Renderer;

pub mod StockRoot;

pub mod Target;
