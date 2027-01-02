//! # ValidateModel::Parse::Sky: astro.config.ts extractors
//!
//! ## Contract
//!
//! - `Sky_Define_Flags`, `Define_Block_Visitor`, `Define_Block_Finder` and
//!   `Extract_Sky_Define_Flags` read the `define: { ... }` block.
//! - `Sky_Baked_Flags`, `Baked_Visitor`, `Shim_Fallback_Visitor` and
//!   `Extract_Sky_Baked_Flags` read the `BakedRoute`/`BakedTierShim` invariants.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Sky_Define_Flags;
pub mod Define_Block_Visitor;
pub mod Define_Block_Finder;
pub mod Extract_Sky_Define_Flags;
pub mod Sky_Baked_Flags;
pub mod Baked_Visitor;
pub mod Shim_Fallback_Visitor;
pub mod Extract_Sky_Baked_Flags;
