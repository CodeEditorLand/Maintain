//! # Census::Report: the counts for one tree walk
//!
//! ## Contract
//!
//! - `CensusReportRow`: the counts for one tree walk: `Files`, `Lines`, `Tests`,
//!   panic-prone token counts, `Raw_Cfg`, `Build_Script_Lines`,
//!   `Element_Assemblies` and `Materials`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.

/// The counts for one tree walk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CensusReportRow {

	/// Number of `.rs` files read.
	pub Files: usize,

	/// Total lines across those files.
	pub Lines: usize,

	/// Number of `#[test]` markers.
	pub Tests: usize,

	/// Number of `.unwrap(` call sites.
	pub Unwraps: usize,

	/// Number of `.expect(` call sites.
	pub Expects: usize,

	/// Number of `panic!(` call sites.
	pub Panics: usize,

	/// Number of `unreachable!(` call sites.
	pub Unreachables: usize,

	/// Number of `todo!(` call sites.
	pub Todos: usize,

	/// Number of `unimplemented!(` call sites.
	pub Unimplementeds: usize,

	/// Number of raw `#[cfg(...land_cap...)]` attribute lines.
	pub Raw_Cfg: usize,

	/// Lines in `Configuration/Build.rs` scripts and their `Build/` modules.
	pub Build_Script_Lines: usize,

	/// Number of `Element_Assembly!` macro declarations.
	pub Element_Assemblies: usize,

	/// Number of material tuples inside Element assembly declarations.
	pub Materials: usize,
}
