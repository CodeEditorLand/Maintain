//! # Derive::Diff::Extract::Read: the realization reader and its helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Declarations`, `Extractor`, `Form`, `Members`,
//!   `Statement`, `Unwrap`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Read/Declarations.rs"]
pub mod Declarations;

#[path = "Read/Extractor.rs"]
pub mod Extractor;

#[path = "Read/Form.rs"]
pub mod Form;

#[path = "Read/Members.rs"]
pub mod Members;

#[path = "Read/Statement.rs"]
pub mod Statement;

#[path = "Read/Unwrap.rs"]
pub mod Unwrap;
