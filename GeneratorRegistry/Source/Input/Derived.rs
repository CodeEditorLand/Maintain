//! # GeneratorRegistry::Input::Derived: input declarations derived from generation-registry rows
//!
//! ## Contract
//!
//! - `Gate_Inputs(Gate, Include_Outputs)`: collects the source, source parent,
//!   declared inputs (classified as file or `Target/Knowledge.redb#...` digest)
//!   of every `Derivation` and `Extra_Artifact` row whose `Gate` equals the
//!   requested gate, plus the crate source root of every `Generator` row whose
//!   `Gate` matches. Rows whose `Gate` is empty are ignored.
//! - `Registry_Base` and `Profile_Base`: the shared fixed harness/profile input
//!   fragments referenced by gate and check builders instead of being re-listed
//!   in each registry row.
//! - `Gate_Derivation_Source` and `Gate_Checks_Source`: the one spelling of the
//!   two gate harness source files.
//! - `From_Path`: maps a registry path or selector to a file or digest
//!   declaration; `Push` keeps declaration order and removes duplicates.
//!
//! ## Limits
//!
//! - Read-only projection of committed registry data; it never scans the
//!   filesystem and never invents paths outside the rows or fixed fragments.
//! - Generator rows contribute their crate source root (not their full input
//!   list); derivation/artifact rows contribute their declared ledger inputs and
//!   optional outputs.

use crate::Artifact::Other_Artifacts::Fn as Other_Artifacts;

use crate::Derivation::Derivations::Fn as Derivations;

use crate::Generator::Generators::Fn as Generators;

use crate::Input::Declare_Digest::Fn as Declare_Digest;

use crate::Input::Declare_File::Fn as Declare_File;

use crate::Input::Input_Declaration::Struct as Input_Declaration;

/// The one gate-derivation harness source spelling.
pub const Gate_Derivation_Source: &str =
	"Element/Maintain/Configuration/Source/Gate/Derivation.rs";

/// The one gate-checks harness source spelling.
pub const Gate_Checks_Source: &str =
	"Element/Maintain/Configuration/Source/Gate/Checks.rs";

/// Push one declaration when it is not already present, preserving order.
pub fn Push(Out: &mut Vec<Input_Declaration>, Declaration: Input_Declaration) {
	if !Out.contains(&Declaration) {
		Out.push(Declaration);
	}
}

/// Classify one ledger path or selector as a file or digest declaration.
pub fn From_Path(Value: &'static str) -> Input_Declaration {
	match Value.starts_with("Target/Knowledge.redb#") {
		true => Declare_Digest(Value),

		false => Declare_File(Value),
	}
}

/// Shared registry harness inputs used by registry-level gates and checks.
pub fn Registry_Base() -> Vec<Input_Declaration> {
	vec![
		Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
		Declare_File("Element/Maintain/Configuration/Source/Registry"),
		Declare_File("Element/Maintain/GeneratorRegistry/Source"),
	]
}

/// Shared profile harness inputs used by profile and variant gates.
pub fn Profile_Base() -> Vec<Input_Declaration> {
	vec![
		Declare_File(
			"Element/Maintain/Configuration/Source/Build/Resolution/Profile_Descriptor",
		),
		Declare_File(
			"Element/Common/Configuration/Source/Domain/Profile",
		),
		Declare_File("Element/Mountain/Cargo.toml"),
		Declare_File(".config/land/generated/Profile_Descriptors.rs"),
		Declare_File(".config/land/generated/pairings.toml"),
	]
}

/// Input declarations derived from every registry row whose `Gate` equals `Gate`.
pub fn Gate_Inputs(Gate: &str, Include_Outputs: bool) -> Vec<Input_Declaration> {
	let mut Out: Vec<Input_Declaration> = Vec::new();

	for Row in Derivations() {
		if Row.Ledger.Gate != Gate {
			continue;
		}

		Push_Ledger(&mut Out, &Row.Ledger, Include_Outputs);
	}

	for Row in Other_Artifacts() {
		if Row.Ledger.Gate != Gate {
			continue;
		}

		Push_Ledger(&mut Out, &Row.Ledger, Include_Outputs);
	}

	for Row in Generators() {
		if Row.Gate != Gate {
			continue;
		}

		Push(&mut Out, Declare_File(Generator_Root(Row.Source)));
	}

	Out
}

fn Push_Ledger(
	Out: &mut Vec<Input_Declaration>,

	Ledger: &'static crate::Ledger::Ledger_Row::Struct,

	Include_Outputs: bool,
) {
	Push(Out, Declare_File(Ledger.Source));

	if let Some(Parent) = Source_Parent(Ledger.Source) {
		if !Skip_Parent(Parent) {
			Push(Out, Declare_File(Parent));
		}
	}

	Push_Inputs(Out, Ledger.Inputs);

	if Include_Outputs {
		Push_Inputs(Out, Ledger.Outputs);
	}
}

fn Push_Inputs(Out: &mut Vec<Input_Declaration>, Values: &'static [&'static str]) {
	for Value in Values {
		if Value.is_empty() || Value.contains(' ') {
			continue;
		}

		Push(Out, From_Path(Value));
	}
}

fn Source_Parent(Source: &'static str) -> Option<&'static str> {
	Source.rsplit_once('/').map(|(Parent, _)| Parent)
}

fn Skip_Parent(Parent: &str) -> bool {
	matches!(
		Parent,
		"Element/Maintain/Configuration/Source"
			| "Element/Maintain/Configuration/Source/Derivation"
	)
}

fn Generator_Root(Source: &'static str) -> &'static str {
	let Root = Source_Root(Source);

	match Root == "Element/Maintain/Configuration/Source" {
		true => Source,

		false => Root,
	}
}

fn Source_Root(Source: &'static str) -> &'static str {
	if let Some(Index) = Source.find("/Source/") {
		return &Source[..Index + "/Source".len()];
	}

	match Source.rsplit_once('/') {
		Some((Parent, _)) => Parent,

		None => Source,
	}
}
