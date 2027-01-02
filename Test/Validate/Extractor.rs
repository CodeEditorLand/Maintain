//! # Test::Validate::Extractor: extractor and parser-backed descriptor tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `Descriptor`, `Handler`, `Runtime`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Extractor/Descriptor.rs"]
pub mod Descriptor;

#[path = "Extractor/Handler.rs"]
pub mod Handler;

#[path = "Extractor/Runtime.rs"]
pub mod Runtime;
