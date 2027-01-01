//! # Console::Dispatch::Schema: Schema category router
//!
//! ## Contract
//!
//! - Declares the `Schema` categories `Declarations` (schemas, adapters,
//!   adapter, extensions and type), `Contributions` (keybindings, menus, uses,
//!   needs and aliases); each category router declares its children from
//!   `Schema/<Child>.rs`.
//! - Public re-export contract: `pub use Declarations::*;`, `pub use
//!   Contributions::*;` preserve every old path `Schema::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Declarations;

pub mod Contributions;

pub use Declarations::*;

pub use Contributions::*;
