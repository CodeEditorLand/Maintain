//! # Codegen::Generator::Surface::Row: the derived surface row shapes and identifier rules
//!
//! ## Contract
//!
//! - `SurfaceRow`: one generated or override surface row (`Surface`, `Tile`,
//!   `Match`, `Provider`, `State`).
//! - `NativeRow`: one recorded Native handler row (`Surface`, `Kind`, `Args`,
//!   `Result`).
//! - `Valid_Segment`: whether a text is a non-empty surface segment without a
//!   `/` separator.
//!
//! ## Limits
//!
//! - Pure row shapes and predicates; derivation lives in
//!   `Codegen::Generator::Surface::Rows`.

/// One generated or override surface row.
#[derive(Clone)]
pub struct SurfaceRow {
	/// Exact surface name.
	pub Surface:String,

	/// Tile id.
	pub Tile:String,

	/// Match kind.
	pub Match:String,

	/// Dispatch provider (`Native`, `Relay`, `Discard` or `Passthrough`).
	pub Provider:String,

	/// Row state (`ProductTile` or `Override`).
	pub State:String,
}

/// One recorded Native handler row.
#[derive(Clone)]
pub struct NativeRow {
	/// Exact surface name.
	pub Surface:String,

	/// Handler kind (`pure`, `grammar`, `handler` or `default`).
	pub Kind:String,

	/// Recorded call arguments sample.
	pub Args:String,

	/// Recorded call result sample.
	pub Result:String,
}

/// Whether `Text` is a non-empty surface segment without a `/` separator.
pub fn Valid_Segment(Text:&str) -> bool {
	!Text.is_empty()
		&& !Text.contains('/')
		&& !Text.chars().any(|Each| Each.is_whitespace() || Each == '"')
}
