//! # Knowledge::Dispatch::Outcome: what one dispatch run did

/// What one dispatch run did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// Evaluation rounds performed.
	pub Rounds:u32,

	/// Producers whose build command ran, in order.
	pub Ran:Vec<String>,

	/// Claims still waiting when the run stopped.
	pub Waiting:Vec<String>,

	/// The round row written after the run
	/// (`Store::Flow::Round::Advance::Fn`).
	pub Round:u64,

	/// Whether that round found the state unchanged.
	pub Settled:bool,
}
