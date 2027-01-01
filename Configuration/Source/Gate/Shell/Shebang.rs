//! # Gate::Shell::Shebang: The required shebang for every shell script.
//!
//! ## Contract
//!
//! - `Const`: The required shebang for every shell script.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// The required shebang for every shell script.
pub const Const: &str = "#!/usr/bin/env sh";
