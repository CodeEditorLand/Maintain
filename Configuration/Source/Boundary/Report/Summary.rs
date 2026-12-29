//! # Boundary::Report::Summary: the Maintain boundary report shape
//!
//! ## Contract
//!
//! - `Struct`: the Maintain plane boundary report fields.
//! - `Passed::Fn`: whether every Maintain boundary condition holds.
//! - `Detail::Fn`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - A plain data shape; `Report::Fn` fills it and `Check::Fn` reads
//!   `Passed::Fn`.
//!
//! Schema index: this file declares its children and owns `Struct`.

pub mod Detail;

pub mod Passed;

/// Maintain plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Product files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/research ledger files found under `Configuration`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Forbidden_Deps:Vec<String>,

	/// Cross-plane `pub use` facade lines found under Maintain source (local
	/// barrel re-exports are allowed).
	pub Facades:Vec<String>,
}
