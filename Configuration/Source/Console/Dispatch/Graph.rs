//! # Console::Dispatch::Graph: Graph category router
//!
//! ## Contract
//!
//! - Declares the `Graph` categories `Endpoints` (port and route rows and
//!   singletons), `Objects` (tree, manifest and subscription rows, plus the
//!   touch journal); each category router declares its children from
//!   `Graph/<Child>.rs`.
//! - Public re-export contract: `pub use Endpoints::*;`, `pub use Objects::*;`
//!   preserve every old path `Graph::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Endpoints;

pub mod Objects;

pub use Endpoints::*;

pub use Objects::*;
