//! # Tools::TauriSurface::Validation: the whole-repository surface validation report and its CSP helper checks
//!
//! ## Contract
//!
//! - Schema index: declares the children `Check`, `Csp`, `Display`, `Loopback`,
//!   `Repository`, `Result`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the whole-repository surface validation report and its CSP helper
//! checks.

pub mod Check;

pub mod Csp;

pub mod Display;

pub mod Loopback;

pub mod Repository;

pub mod Result;
