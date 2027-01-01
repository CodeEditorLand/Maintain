//! # Reconcile::Delta: the three ways a receipt can differ from a plan
//!
//! ## Contract
//!
//! - `Struct { Missing, Extra, Changed }`: the three ways a receipt can differ
//!   from a plan.
//! - `Empty::Fn(&Struct) -> bool`: true when all three lists are empty.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.
//!
//! Schema index: this file declares its children and owns `ReconcileDelta`.

pub mod Empty;

/// The three ways a receipt can differ from a plan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReconcileDelta {

	/// Selected, but nothing was observed for it.
	pub Missing: Vec<String>,

	/// Observed, but the plan does not select it.
	pub Extra: Vec<String>,

	/// Selected and observed, with a different digest than expected.
	pub Changed: Vec<String>,
}

/// Validates one reconcile delta: every list is sorted and unique.
pub fn Validate_Delta(Body: &ReconcileDelta) -> Result<(), String> {

	for (Label, List) in [
		("Missing", &Body.Missing),

		("Extra", &Body.Extra),

		("Changed", &Body.Changed),
	] {
		for Window in List.windows(2) {
			if Window[0] >= Window[1] {
				return Err(format!(
					"reconcile delta {Label}: sorted unique keys required at `{}`",

					Window[1]
				));
			}
		}
	}

	Ok(())
}

// Canonical reconcile-delta Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DeltaKind,

	"ReconcileDelta",

	ReconcileDelta,

	Columns = ["Missing", "Extra", "Changed"],

	Validate = Validate_Delta
);

/// Canonical Container row for one reconcile delta.
pub type DeltaContainer = Carrier::Row<DeltaKind>;

impl ReconcileDelta {

	/// Projects the three differences into the canonical Container delta
	/// measurement (Extra containers added, Missing containers removed, Changed
	/// containers changed).
	pub fn Measure(&self) -> Carrier::ContainerDelta {
		Carrier::ContainerDelta::New(
			Carrier::ContainerCount::New(self.Extra.len() as u64),

			Carrier::ContainerCount::New(self.Missing.len() as u64),

			Carrier::ContainerCount::New(self.Changed.len() as u64),
		)
	}

	/// Wraps this delta as one canonical Container row.
	pub fn As_Container(&self) -> DeltaContainer {
		DeltaContainer::From_Body(String::from("ReconcileDelta"), self.clone())
	}
}
