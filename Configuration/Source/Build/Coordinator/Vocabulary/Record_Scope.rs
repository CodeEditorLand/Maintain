//! # Build::Coordinator::Vocabulary::Record_Scope: what one ledger row describes

/// What one ledger row describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// One stage settlement.
	Stage,

	/// One run settlement.
	Run,

	/// A control-plane event such as a stale completion.
	Control,
}
