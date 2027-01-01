//! # Documentation::Render::Outcome: One tree's finished build: its name, its exit code and its own output.
//!
//! ## Contract
//!
//! - `Struct`: One tree's finished build: its name, its exit code and its own
//!   output.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// One tree's finished build: its name, its exit code and its own output.
#[derive(Clone)]
pub struct Struct {
	/// The Element's name, or `aggregate` for the workspace tree.
	pub Name: String,

	/// The builder's exit code; zero on success.
	pub Code: i32,

	/// Captured standard output of the tree builder.
	pub Stdout: String,

	/// Captured standard error of the tree builder.
	pub Stderr: String,

	/// Cache outcome of this tree.
	pub Cache: Hosted::Stage::Cache_Status,

	/// Why this tree was built or reused.
	pub Why: Hosted::Stage::Why_Rebuilt,

	/// SHA-256 of the tree's input digest.
	pub Input_Digest: String,

	/// SHA-256 of the recorded doc tree output, when produced.
	pub Output_Digest: Option<String>,

	/// Whether this pass changed the tree.
	pub Changed: bool,
}
