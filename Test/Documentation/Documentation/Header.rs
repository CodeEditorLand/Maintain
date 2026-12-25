//! # Test::Documentation::Documentation::Header: Header cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `HeaderReadsTheSourceFile`,
//!   `HeaderRefusesAnEmptySource`, `HeaderWritesOnce`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Header/HeaderReadsTheSourceFile.rs"]
pub mod HeaderReadsTheSourceFile;

#[path = "Header/HeaderRefusesAnEmptySource.rs"]
pub mod HeaderRefusesAnEmptySource;

#[path = "Header/HeaderWritesOnce.rs"]
pub mod HeaderWritesOnce;
