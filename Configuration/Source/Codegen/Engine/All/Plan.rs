//! # Codegen::Engine::All::Plan: dependency-safe waves of independent codegen verbs
//!
//! ## Contract
//!
//! - `Waves() -> Vec<Vec<(&'static str, Registry::Codegen::Table::VerbTable::Enum)>>`: partition
//!   `Registry::Codegen::Table::VerbTable::Operations::Const` into ordered waves so verbs in one wave are
//!   independent and every wave runs after the waves it depends on. Two verbs
//!   conflict when one's declared `Registry::Generators()` output matches the
//!   other's declared input in either direction through the shared
//!   `Ownership::Collect::Input_Matches` path/glob selector, when their
//!   declared outputs overlap (same path or one directory contains the other),
//!   or when one writes `Target/Knowledge.redb` and the other reads or writes
//!   it. A verb that writes under `Substrate/` is serialized with every other
//!   verb because per-artifact pre-render identities digest the Substrate
//!   renderer and write-stage source trees (`Emit::Skip::Source_Digest`).
//!   Conflicting pairs keep their `Registry::Codegen::Table::VerbTable::Operations::Const` relative order;
//!   independent pairs share a wave.
//! - `Run(Waves, Work) -> Type<Vec<(&'static str, Out)>>`: run each wave
//!   through the bounded ordered `Runtime::Pool::Ordered::Each::Fn` executor,
//!   returning one `(name, out)` row per operation in wave order and the first
//!   failure in that wave's input order; a failing wave stops later waves.
//! - `MUST` derive every edge from the single `GeneratorRegistry::Generator::Generators::Fn()`
//!   and `Registry::Codegen::Table::VerbTable::Operations::Const` owners; no hand-maintained lane table (mechanism:
//!   `Declarations()` reads the registry rows).
//! - `MUST` keep `Registry::Codegen::Table::VerbTable::Operations::Const` order inside every wave and return every
//!   operation exactly once (mechanism: index order and one level per row).
//! - `MUST` use the shared Maintain worker topology; no local thread, pool or
//!   worker cap (mechanism: `Runtime::Pool::Ordered`).
//!
//! ## Limits
//!
//! - Declaration-level ordering, not a call-graph proof: a runtime read or
//!   write not declared in the generation ledger cannot create an edge.
//! - Conservative on broad directory inputs and on every
//!   `Target/Knowledge.redb` reader/writer pair, so a wave never races the
//!   single-writer store or a directory scan against a generated write.
//!
//! Because: independent Codegen verbs can run in bounded parallel lanes while
//! declared producer/consumer order, redb single-writer access and the changed
//! result order stay deterministic.

/// One declared codegen verb, normalized from the generation registry.
struct Declaration {
	Name: &'static str,

	Operation: Enum,

	Inputs: Vec<String>,

	Outputs: Vec<String>,

	Redb_Write: bool,

	Redb_Read: bool,
}

/// Partition `Registry::Codegen::Table::VerbTable::Operations::Const` into dependency-safe waves.
pub fn Waves() -> Vec<Vec<(&'static str, Enum)>> {
	let Declared = Declarations();

	let mut Levels: Vec<usize> = vec![0; Declared.len()];

	for Later in 0..Declared.len() {
		for Earlier in 0..Later {
			if Conflicts(&Declared[Earlier], &Declared[Later]) {
				Levels[Later] = Levels[Later].max(Levels[Earlier] + 1);
			}
		}
	}

	let mut Waves: Vec<Vec<(&'static str, Enum)>> =
		match Levels.iter().copied().max() {
			Some(Maximum) => vec![Vec::new(); Maximum + 1],

			None => Vec::new(),
		};

	for (Index, Each) in Declared.iter().enumerate() {
		Waves[Levels[Index]].push((Each.Name, Each.Operation));
	}

	Waves
}

/// Run each wave in order through the bounded ordered pool.
///
/// # Errors
///
/// Returns the first failure of the earliest failing wave in that wave's input
/// order, naming the operation through the caller's `Work` error.
pub fn Run<Out, Work>(
	Waves: &[Vec<(&'static str, Enum)>],

	Work: Work,
) -> ErrorResultType<Vec<(&'static str, Out)>>
where
	Out: Send,
	Work: Fn(&'static str, Enum) -> ErrorResultType<Out> + Sync, {
	let mut Results: Vec<(&'static str, Out)> = Vec::new();

	for Wave in Waves {
		let Done =
			::Runtime::Pool::Ordered::Each::Fn(Wave, |(Name, Operation)| {
				Work(*Name, *Operation).map(|Out| (*Name, Out))
			})?;

		Results.extend(Done);
	}

	Ok(Results)
}

fn Declarations() -> Vec<Declaration> {
	let Generators = ::GeneratorRegistry::Generator::Generators::Fn();

	let mut Out: Vec<Declaration> = Vec::new();

	for (Name, Operation) in crate::Registry::Codegen::Table::VerbTable::Operations::Const.iter() {
		let Row = Generators.iter().find(|Each| Each.Verb == *Name);

		let (Inputs, Outputs) = match Row {
			Some(Row) => {
				(
					Row.Inputs.iter().map(|Each| Clean_Input(*Each)).collect(),
					Row.Outputs
						.iter()
						.map(|Each| Clean_Output(*Each))
						.collect(),
				)
			},

			None => (Vec::new(), Vec::new()),
		};

		let Redb_Write = Outputs
			.iter()
			.any(|Each| Common::Profile::Layout::Build::StoreFile::Is_Selector(Each.as_str()));

		let Redb_Read = Inputs
			.iter()
			.any(|Each| Common::Profile::Layout::Build::StoreFile::Is_Selector(Each.as_str()));

		Out.push(Declaration {
			Name: *Name,

			Operation: *Operation,

			Inputs,

			Outputs,

			Redb_Write,

			Redb_Read,
		});
	}

	Out
}

fn Conflicts(Left: &Declaration, Right: &Declaration) -> bool {
	if Left.Outputs.iter().any(|Each| Each.starts_with("Substrate/"))
		|| Right.Outputs.iter().any(|Each| Each.starts_with("Substrate/"))
	{
		return true;
	}

	for Output in &Left.Outputs {
		for Input in &Right.Inputs {
			if Selector_Matches(Output, Input) {
				return true;
			}
		}
	}

	for Output in &Right.Outputs {
		for Input in &Left.Inputs {
			if Selector_Matches(Output, Input) {
				return true;
			}
		}
	}

	for Left_Output in &Left.Outputs {
		for Right_Output in &Right.Outputs {
			if Left_Output == Right_Output
				|| Left_Output.starts_with(format!("{Right_Output}/").as_str())
				|| Right_Output.starts_with(format!("{Left_Output}/").as_str())
			{
				return true;
			}
		}
	}

	(Left.Redb_Write && (Right.Redb_Write || Right.Redb_Read))
		|| (Right.Redb_Write && Left.Redb_Read)
}

fn Selector_Matches(Output: &str, Input: &str) -> bool {
	let Output = Output.trim();

	let Input = Input.trim();

	if Output.is_empty() || Input.is_empty() {
		return false;
	}

	if let Some((Out_File, Out_Kind)) = Output.split_once('#') {
		if Out_File == Common::Profile::Layout::Build::StoreFile::Const {
			return match Input.split_once('#') {
				Some((In_File, In_Kind)) => {
					In_File == Out_File && In_Kind == Out_Kind
				},

				None => false,
			};
		}
	}

	if let Some((In_File, In_Kind)) = Input.split_once('#') {
		if In_File == Common::Profile::Layout::Build::StoreFile::Const {
			return match Output.split_once('#') {
				Some((Out_File, Out_Kind)) => {
					Out_File == In_File && Out_Kind == In_Kind
				},

				None => Output == In_File,
			};
		}
	}

	if Output == Input {
		return true;
	}

	crate::Ownership::Collect::Input_Matches(Input, Output)
		|| crate::Ownership::Collect::Input_Matches(Output, Input)
}

fn Clean_Input(Raw: &str) -> String {
	let mut Text = Raw.trim();

	if Text.ends_with(')') {
		if let Some(Open) = Text.rfind('(') {
			Text = Text[..Open].trim_end();
		}
	}

	Hosted::Path::Slash::Fn(Text).trim_end_matches('/').to_string()
}

fn Clean_Output(Raw: &str) -> String {
	let Trimmed = Raw.trim();

	if Common::Profile::Layout::Build::StoreFile::Has_Selector(Trimmed) {
		return Hosted::Path::Slash::Fn(Trimmed);
	}

	let Base = Trimmed.split('#').next().unwrap_or(Trimmed).trim();

	Hosted::Path::Slash::Fn(Base.trim_end_matches('/'))
}

#[cfg(test)]
mod Test {
	use ::Generator::Runtime::Error::{
		Result::ErrorResultType,
		RuntimeErrorEnum,
	};

	use super::{Conflicts, Declarations, Run, Waves};

	use crate::Registry::Codegen::Table::VerbTable::Enum;

	#[test]
	fn WavesAreDeterministicCompleteAndIndependent() {
		let First = Waves();

		let Second = Waves();

		assert_eq!(First, Second, "wave plan must be deterministic");

		let Declared = Declarations();

		let mut Seen: Vec<&'static str> = Vec::new();

		for Wave in &First {
			for (Index, (Name, _)) in Wave.iter().enumerate() {
				assert!(!Seen.contains(Name), "duplicate operation {Name}");

				let Left = Declared
					.iter()
					.find(|Each| Each.Name == *Name)
					.expect("declaration for operation");

				for (Other, _) in Wave.iter().skip(Index + 1) {
					let Right = Declared
						.iter()
						.find(|Each| Each.Name == *Other)
						.expect("declaration for sibling operation");

					assert!(
						!Conflicts(Left, Right),
						"{Name} and {Other} conflict inside one wave"
					);
				}

				Seen.push(*Name);
			}
		}

		let mut Expected: Vec<&'static str> = crate::Registry::Codegen::Table::VerbTable::Operations::Const
			.iter()
			.map(|(Name, _)| *Name)
			.collect();

		Seen.sort();

		Expected.sort();

		assert_eq!(Seen, Expected, "every operation appears once");
	}

	#[test]
	fn RunPreservesWaveOrderAndReportsFirstFailureInWaveOrder() {
		let Waves = Waves();

		let Names: Vec<&'static str> =
			Waves.iter().flatten().map(|(Name, _)| *Name).collect();

		let Work =
			|Name: &'static str, _: Enum| -> ErrorResultType<usize> {
				Ok(Names.iter().position(|Each| *Each == Name).unwrap_or(0))
			};

		let First = Run(&Waves, &Work).expect("first run");

		let Second = Run(&Waves, &Work).expect("second run");

		assert_eq!(First, Second, "results must be deterministic");

		assert_eq!(First.len(), Names.len());

		let Pair = Waves
			.iter()
			.find(|Wave| Wave.len() >= 2)
			.expect("a wave with at least two independent verbs");

		let Earlier = Pair[0].0;

		let Later = Pair[1].0;

		let Failed = Run(
			&Waves,
			|Name: &'static str, _: Enum| -> ErrorResultType<()> {
				if Name == Earlier || Name == Later {
					Err(RuntimeErrorEnum::Refused(Name.to_string()))
				} else {
					Ok(())
				}
			},
		)
		.expect_err("the failing wave must fail");

		let Message = Failed.to_string();

		assert!(
			Message.contains(Earlier),
			"the earlier wave member is reported: {Message}"
		);
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Registry::Codegen::Table::VerbTable::Enum;
