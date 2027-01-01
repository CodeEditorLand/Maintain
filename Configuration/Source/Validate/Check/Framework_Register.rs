//! # Validate::Check::Framework_Register: canonical framework register laws
//!
//! ## Contract
//!
//! - Canonical owner: `Substrate/Carrier/Source/Ontology/Framework.rs` holds
//!   the `FrameworkDescriptor` rows, the closed `FrameworkStatus` family and
//!   `Validate_Register`.
//! - `Check_Register` enforces the register laws over typed rows: unique
//!   framework names (one owner per framework), closed status, non-empty
//!   owner/consumers/ migration/acceptance slots, canonical owner/consumer
//!   references, resolved relation targets and coverage of every required
//!   concept in `Seed_Names`.
//! - `Run` validates `Seed_Descriptors()` and checks the rendered
//!   `Documentation/GitHub/FrameworkRegister.md` equals
//!   `CodegenFramework::Framework::Render()` (fresh, generated from the one
//!   owner).
//!
//! ## Limits
//!
//! - Static register algebra and rendered-document freshness only; no compile
//!   or runtime probe.

/// Enforces the framework register laws over typed rows.
pub fn Check_Register(
	Rows: &[Common::Ontology::Framework::FrameworkDescriptor],
) -> Vec<String> {
	match Common::Ontology::Framework::Validate_Register(Rows) {
		Ok(()) => Vec::new(),

		Err(Why) => vec![Why],
	}
}

/// Runs the framework register laws over the canonical owner and rendered
/// document.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("framework-register");

	let Rows = Common::Ontology::Framework::Seed_Descriptors();

	let Errors = Check_Register(&Rows);

	if Errors.is_empty() {
		Out.Pass(
			"register-laws",

			&format!(
				"{} framework descriptors satisfy unique name, closed status, owner/consumer reference, relation resolution and required-concept coverage laws",

				Rows.len()
			),
		);
	} else {
		for Error in Errors {
			Out.Error("register-laws", &Error);
		}
	}

	let Expected = ::CodegenFramework::Framework::Render();

	let Path = Root.join("Documentation/GitHub/FrameworkRegister.md");

	match std::fs::read_to_string(&Path) {
		Ok(Actual) if Actual == Expected => Out.Pass(
			"register-document",

			"Documentation/GitHub/FrameworkRegister.md equals the rendered Carrier framework register",
		),

		Ok(_) => Out.Error(
			"register-document",

			"Documentation/GitHub/FrameworkRegister.md is stale; run `cargo run -q -p Maintain -- Codegen Framework`",
		),

		Err(Why) => Out.Error(
			"register-document",

			&format!("Documentation/GitHub/FrameworkRegister.md cannot be read: {Why}"),
		),
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn NegativeControlRejectsDuplicateOwnerlessUnresolvedAndUncoveredRegisters()
	{
		let Good = Common::Ontology::Framework::Seed_Descriptors();

		assert!(Check_Register(&Good).is_empty());

		let mut Duplicate = Good.clone();

		Duplicate.push(Good[0].clone());

		assert!(!Check_Register(&Duplicate).is_empty());

		let mut Missing_Consumer = Good.clone();

		Missing_Consumer[0].Body.Consumers.clear();

		assert!(!Check_Register(&Missing_Consumer).is_empty());

		let mut Bad_Owner = Good.clone();

		Bad_Owner[0].Body.Owner = String::from("Unknown/Owner");

		assert!(!Check_Register(&Bad_Owner).is_empty());

		let mut Unresolved = Good.clone();

		Unresolved[0].Body.Relations.push(
			Common::Ontology::Framework::Relation_Row(
				"MissingFramework",
				Common::Notice::RelationKind::Enum::Provides,
			),
		);

		assert!(!Check_Register(&Unresolved).is_empty());

		let Uncovered: Vec<Common::Ontology::Framework::FrameworkDescriptor> =
			Good.into_iter()
				.filter(|Each| Each.Body.Name != "SelfSolution")
				.collect();

		assert!(!Check_Register(&Uncovered).is_empty());
	}
}

use ::ValidateModel::{Options, Report};
