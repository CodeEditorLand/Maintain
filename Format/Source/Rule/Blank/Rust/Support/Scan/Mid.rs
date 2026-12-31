//! # Format::Rule::Blank::Rust::Mid: The string and comment state a line leaves open.
//!
//! ## Contract
//!
//! - `Struct`: The string and comment state a line leaves open, including the
//!   nesting depth of an open `/* */` comment (Rust block comments nest).
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

/// The string and comment state a line leaves open.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScanMid {
	/// Whether the line starts or ends inside a `/* */` comment.
	pub(in crate::Rule::Blank::Rust) Block:bool,

	/// How many `/* */` comments are open; zero when outside a comment.
	pub(in crate::Rule::Blank::Rust) Depth:usize,

	/// The number of `#` in an open raw string, or none.
	pub(in crate::Rule::Blank::Rust) Raw:Option<usize>,

	/// Whether the line starts or ends inside a double-quoted string.
	pub(in crate::Rule::Blank::Rust) Double:bool,
}

/// Canonical FormatScanMid Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ScanMidKind,
	"FormatScanMid",
	ScanMid,
	Columns = ["Block", "Depth", "Raw", "Double"]
);
/// Canonical Container row for one ScanMid.
pub type ScanMidContainer = Carrier::Row<ScanMidKind>;

impl ScanMid {
	/// Wraps this ScanMid row as one canonical Container row.
	pub fn As_Container(&self) -> ScanMidContainer {
		ScanMidContainer::From_Body(format!("FormatScanMid:{}", self.Block), self.clone())
	}
}
