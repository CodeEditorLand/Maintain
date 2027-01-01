//! # Runtime: the one error type and its result alias
//!
//! ## Contract
//!
//! - `Schema index:` declares `Error` (the failure enum and
//!   `Result::ErrorResultType`); owns no definition.
//! - `MUST NOT` define a runtime value at this level; the child owns its own
//!   contract (mechanism: this file contains only module declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its contract.
//!
//! Schema index: `Runtime` declares the generator-support runtime modules and
//! owns no definition.

pub mod Error;
