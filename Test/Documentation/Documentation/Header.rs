//! # Test::Documentation::Documentation::Header: Header cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `HeaderReadsTheSourceFile`, `HeaderRefusesAnEmptySource`, `HeaderWritesOnce`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod HeaderReadsTheSourceFile;

pub mod HeaderRefusesAnEmptySource;

pub mod HeaderWritesOnce;
