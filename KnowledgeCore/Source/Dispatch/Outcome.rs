//! # Knowledge::Dispatch::Outcome: what one dispatch run did

/// What one dispatch run did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchOutcomeRow {
	/// Evaluation rounds performed.
	pub Rounds: u32,

	/// Producers whose build command ran, in order.
	pub Ran: Vec<String>,

	/// Claims still waiting when the run stopped.
	pub Waiting: Vec<String>,

	/// The round row written after the run
	/// (`Store::Flow::Round::Advance::Fn`).
	pub Round: u64,

	/// Whether that round found the state unchanged.
	pub Settled: bool,
}

// Canonical KnowledgeCoreDispatchOutcomeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DispatchOutcomeRowKind,
	"KnowledgeCoreDispatchOutcomeRow",
	DispatchOutcomeRow,
	Columns = ["Rounds", "Ran", "Waiting", "Round", "Settled"]
);

/// Canonical Container row for one DispatchOutcomeRow.
pub type DispatchOutcomeRowContainer = Carrier::Row<DispatchOutcomeRowKind>;

impl DispatchOutcomeRow {
	/// Wraps this DispatchOutcomeRow row as one canonical Container row.
	pub fn As_Container(&self) -> DispatchOutcomeRowContainer {
		DispatchOutcomeRowContainer::From_Body(
			format!("KnowledgeCoreDispatchOutcomeRow:{}", self.Rounds),
			self.clone(),
		)
	}
}
