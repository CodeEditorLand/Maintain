//! # Codegen: the generators over the Land tree
//!
//! ## Contract
//!
//! - `Schema index`: declares the codegen dispatch category `Engine`; owns no
//!   definition.
//! - The generator contexts (`Generator`, `Output`, `Product`, `Sync` and
//!   `Engine::Contract`) live in the lower `Codegen` crate and are reached
//!   through `::Codegen::<Path>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: `--DryRun` is honoured once in `Run`, and the compiler forces a
//! new generator to add an arm there instead of a second entry point.
//!
//! Schema index: `Codegen` declares the codegen context of the crate.

pub mod Engine;
