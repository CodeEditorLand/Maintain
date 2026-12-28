//! # Validate::Check::Object_Ownership: per-object ownership contract, runtime registries and command-id uniqueness
//!
//! ## Contract
//!
//! - Validates the authored per-object ownership family table
//!   (`Common::ObjectOwnership::Table::Rows`) through
//!   `Common::ObjectOwnership::Validate::Table`.
//! - Verifies every runtime registry path and symbol named by the table exists
//!   under the repository root through
//!   `Codegen::Generator::ObjectOwnership::Verify_Runtime_Registries`.
//! - Verifies both generated projections
//!   (`Element/Common/Configuration/Source/Generated/ObjectOwnership.rs` and
//!   `Element/Common/TypeScript/Generated/ObjectOwnership.ts`) equal
//!   `Common::ObjectOwnership::Render::{Rust, TypeScript}`; a missing or stale
//!   file is an `Error` naming the regeneration command.
//! - Command-id uniqueness gate: the generated command catalogue
//!   `Element/Mountain/Configuration/Generated/Rest/Commands.rs` must carry
//!   unique `(ID, Side)` pairs (the emitter deduplicates by that pair, so one
//!   ID may appear for `both` and `browser`), its `COUNT` must equal the row
//!   count, and the generated runtime gateway rows in
//!   `Element/Rest/Configuration/Generated/ContributionRegistry.rs` must carry
//!   unique `ID` values.
//! - `MUST` report every fault; registration (`Validate/Check.rs`,
//!   `Registry::Validators`, `Test/Derivation/Registration.rs` pin) is reported
//!   by the owning lane; this module only exposes `Run`.
//!
//! ## Limits
//!
//! - Static file reads only; it does not start Mountain, run the generator or
//!   inspect a live DOM. DOM handle orphan/duplicate detection at runtime is
//!   `Hosted::Object::Registry::Registry::Audit_Dom` and the generated
//!   TypeScript `AuditObjectOwnershipDomHandles`.
//! - The command catalogue gate reads the generated files as text; it does not
//!   read `Target/Knowledge.redb`.

use std::collections::BTreeSet;

use crate::Validate::{Options, Report};

/// Runs the per-object ownership validation checks.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("object-ownership");

	let Rows = Common::ObjectOwnership::Table::Rows;

	match Common::ObjectOwnership::Validate::Table(Rows) {
		Ok(()) => {
			Out.Pass(
				"contract-table",

				&format!(
					"{} per-object ownership family rows validate",

					Rows.len()
				),
			)
		},

		Err(Cause) => Out.Error("contract-table", &Cause),
	}

	match crate::Codegen::Generator::ObjectOwnership::Verify_Runtime_Registries(
		&Root, Rows,
	) {
		Ok(()) => {
			Out.Pass(
				"runtime-registries",

				"every runtime registry path and symbol named by the contract exists",
			)
		},

		Err(Cause) => Out.Error("runtime-registries", &format!("{Cause:?}")),
	}

	let Generated:&[(&str, String)] = &[
		(
			"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",

			Common::ObjectOwnership::Render::Rust(),
		),

		(
			"Element/Common/TypeScript/Generated/ObjectOwnership.ts",

			Common::ObjectOwnership::Render::TypeScript(),
		),
	];

	for (Path, Expected) in Generated {
		match std::fs::read_to_string(Root.join(Path)) {
			Ok(Actual) if Actual == *Expected => Out.Pass(
				"generated-fresh",

				&format!("{Path} matches the authored contract"),
			),

			Ok(_) => Out.Error(
				"generated-fresh",

				&format!(
					"{Path} is stale; run `cargo run -q -p Maintain -- Codegen ObjectOwnership`"
				),
			),

			Err(Error) => Out.Error(
				"generated-fresh",

				&format!("{Path}: {Error}"),
			),
		}
	}

	Command_Catalogue(&Root, &mut Out);

	Gateway_Rows(&Root, &mut Out);

	Out
}

/// Checks the generated full command catalogue for unique `(ID, Side)` pairs.
fn Command_Catalogue(Root:&std::path::Path, Out:&mut Report::Report) {

	let Path = "Element/Mountain/Configuration/Generated/Rest/Commands.rs";

	let Text = match std::fs::read_to_string(Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error("command-catalogue", &format!("{Path}: {Error}"));

			return;
		},
	};

	let Strings = Quoted_Strings(&All_Body(&Text).unwrap_or_default());

	if Strings.len() % 2 != 0 {
		Out.Error(
			"command-catalogue",

			&format!(
				"{Path}: command row strings do not pair into (ID, Side) rows"
			),
		);

		return;
	}

	let mut Pairs:BTreeSet<(String, String)> = BTreeSet::new();

	let mut Duplicates:Vec<String> = Vec::new();

	for Pair in Strings.chunks(2) {
		let Key = (Pair[0].clone(), Pair[1].clone());

		if !Pairs.insert(Key.clone()) {
			Duplicates.push(format!("{}/{}", Key.0, Key.1));
		}
	}

	if Duplicates.is_empty() {
		Out.Pass(
			"command-catalogue",

			&format!(
				"{Path}: {} command rows have unique (ID, Side) pairs",

				Strings.len() / 2
			),
		);
	} else {
		Out.Error(
			"command-catalogue",

			&format!(
				"{Path}: duplicate command rows: {}",

				Duplicates.join(", ")
			),
		);
	}

	if let Some(Count) = Constant_Usize(&Text, "pub const COUNT: usize = ") {
		if Count != Strings.len() / 2 {
			Out.Error(
				"command-catalogue",

				&format!(
					"{Path}: COUNT is {Count} but ALL carries {} rows",

					Strings.len() / 2
				),
			);
		}
	}
}

/// Checks the generated runtime gateway rows for unique command IDs.
fn Gateway_Rows(Root:&std::path::Path, Out:&mut Report::Report) {

	let Path = "Element/Rest/Configuration/Generated/ContributionRegistry.rs";

	let Text = match std::fs::read_to_string(Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error("command-gateway", &format!("{Path}: {Error}"));

			return;
		},
	};

	let Marker = "ContributionCommand { ID:\"";

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	let mut Duplicates:Vec<String> = Vec::new();

	let mut Count = 0usize;

	let mut Rest = Text.as_str();

	while let Some(Index) = Rest.find(Marker) {
		let After = &Rest[Index + Marker.len()..];

		let Some(End) = After.find('"') else {
			break;
		};

		let Id = After[..End].to_string();

		Count += 1;

		if !Seen.insert(Id.clone()) {
			Duplicates.push(Id);
		}

		Rest = &After[End..];
	}

	if Duplicates.is_empty() {
		Out.Pass(
			"command-gateway",

			&format!("{Path}: {Count} gateway rows have unique command IDs"),
		);
	} else {
		Out.Error(
			"command-gateway",

			&format!(
				"{Path}: duplicate gateway command IDs: {}",

				Duplicates.join(", ")
			),
		);
	}
}

/// Returns the text between `pub const ALL` and the following `];`.
fn All_Body(Text:&str) -> Option<String> {

	let Start = Text.find("pub const ALL")?;

	let After = &Text[Start..];

	let Open = After.find("= &[")?;

	let Body_Start = Start + Open + "= &[".len();

	let Close = Text[Body_Start..].find("];")?;

	Some(Text[Body_Start..Body_Start + Close].to_string())
}

/// Collects double-quoted string literals in order, handling backslash escapes.
fn Quoted_Strings(Text:&str) -> Vec<String> {

	let mut Output = Vec::new();

	let mut Chars = Text.chars().peekable();

	while let Some(Character) = Chars.next() {
		if Character != '"' {
			continue;
		}

		let mut Value = String::new();

		while let Some(Inner) = Chars.next() {
			match Inner {
				'\\' => {
					if let Some(Escaped) = Chars.next() {
						Value.push(Escaped);
					}
				},

				'"' => break,

				Other => Value.push(Other),
			}
		}

		Output.push(Value);
	}

	Output
}

/// Reads a `pub const NAME: usize = <N>` constant.
fn Constant_Usize(Text:&str, Prefix:&str) -> Option<usize> {

	let Start = Text.find(Prefix)? + Prefix.len();

	let Digits:String = Text[Start..]
		.chars()
		.take_while(|Character| Character.is_ascii_digit())
		.collect();

	Digits.parse().ok()
}
