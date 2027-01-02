//! # Codegen::Engine: the shared dispatch and contract support
//!
//! ## Contract
//!
//! - `Schema index`: declares the shared codegen dispatch children `All`,
//!   `Reconcile` and `Run`; owns no definition. The closed verb enum and ordered
//!   operation list live in `Registry::Codegen::Table::VerbTable` (`Enum`,
//!   `Operations::Const`), declared by the one authored table.
//! - The contract generator lives in the lower `Codegen` crate's
//!   `Engine::Contract`; consumers import it through
//!   `::CodegenEngine::Engine::Contract`.
//! - The write effect (`Emit`), the output lines (`Show`) and the TypeScript
//!   table template (`Table`) live in the lower `Generator` crate's
//!   `Codegen::Engine`; consumers import them through
//!   `::Generator::Codegen::Engine::{Emit, Show, Table}`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the generators share one dispatch list and one contract surface,
//! so the dispatch support lives in one category.
//!
//! Schema index: `Engine` declares the shared codegen support modules.

pub mod All;

pub mod Reconcile;

pub mod Run;
