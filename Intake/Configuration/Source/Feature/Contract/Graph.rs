//! # Feature::Contract::Graph: the mechanism table
//!
//! ## Contract
//!
//! - `Const:&[(&str, &[&str])]`: one mechanism and the mechanisms it requires.
//!
//! ## Limits
//!
//! - One leaf of `Feature::Contract`; the parent module owns the shared
//!   contract.

/// One mechanism and the mechanisms it requires.
///
/// Order matters only for readability; `Resolve` sorts its answer.
pub const Const:&[(&str, &[&str])] = &[
	("Identity", &[]),

	("Policy", &[]),

	("Knowledge", &["Identity"]),

	("Oracle", &["Identity"]),

	("Derive", &["Identity", "Oracle"]),

	("Query", &["Derive", "Identity", "Knowledge"]),

	("Codegen", &["Derive", "Knowledge"]),

	("Repository", &["Identity"]),

	("Build", &["Knowledge", "Repository"]),

	("Maintain", &["Build", "Codegen", "Policy", "Query", "Repository"]),
];
