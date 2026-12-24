//! # Build::Contract::Environment: the variables a bundle carries
//!
//! ## Contract
//!
//! - Declares the two children of the bundle environment: `Cocoon`, the
//!   tier-define variable name, and `Plist`, the `LSEnvironment` collector.
//! - `MUST` each variable name is stated once and the collector and the child
//!   process share that spelling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   collector and the variable name.
//!
//! Schema index: `Environment` declares the bundle environment.

pub mod Cocoon;

pub mod Plist;
