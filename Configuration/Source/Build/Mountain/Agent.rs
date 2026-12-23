//! # Build::Mountain::Agent: Mountain's agent directories from Rest's facts
//!
//! ## Contract
//!
//! - `EmitAgentDirectories(&mut Build) -> Result<(), Box<dyn
//!   std::error::Error>>`: read `../Rest/Generated/Fact/promptLocations.json`
//!   (Rest's compile-time reflection of `promptFileLocations.ts`) into the one
//!   shared record `Common::Agent::Directory::Row`, join every row with
//!   `Common::Agent::Directory` policy and extras, and write
//!   `Configuration/Generated/Rest/AgentDirectories.rs`.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text; every
//!   row carries its `Origin` pointer into the upstream source.
//! - `MUST` keep the upstream paths out of this file: only the fact path and
//!   the policy selectors are literals (mechanism: the join over
//!   `Common::Agent::Directory::Row`).
//! - `MUST` refuse a missing fact instead of reusing a stale generated file
//!   (mechanism: `Require_Fact` returns `Err` and `EmitAgentDirectories`
//!   propagates it).
//! - Refuses a fact file that cannot be read or parsed (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer paths itself; Rest owns the upstream scan.
//! - Does not create the directories; Mountain's `AppLifecycle` reads the
//!   generated `Rows`.

use super::*;

/// The upstream fact Rest writes for the prompt and agent paths.
const Facts:&str = "../Rest/Generated/Fact/promptLocations.json";

/// The generated file in `Generated()`.
const File:&str = "AgentDirectories.rs";

/// Emit `Generated/Rest/AgentDirectories.rs` from Rest's prompt-location fact.
///
/// # Errors
///
/// Returns an error when the fact is absent, cannot be read or parsed, or the
/// generated file cannot be written.
pub(super) fn EmitAgentDirectories(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch(Facts);

	Require_Fact(Path::new(Facts), "prompt-location", File)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub(super) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let Parsed:Vec<Common::Agent::Directory::Row> = serde_json::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Rows:Vec<String> = Vec::new();

	for Each in &Parsed {
		let (Create, Toggle) =
			Common::Agent::Directory::Create(&Each.Family, &Each.Source);

		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		Rows.push(Hosted::Rust::Value::Fn(
			"Row",
			&[
				("Path", Hosted::Rust::Quote::Fn(Path)),
				("Create", Create.to_string()),
				("Benign", Hosted::Rust::Quote::Fn(Path)),
				("Toggle", Hosted::Rust::Quote::Fn(Toggle)),
				("Origin", Hosted::Rust::Quote::Fn(&Each.Origin)),
			],
		));
	}

	for Each in Common::Agent::Directory::Extras {
		Rows.push(Hosted::Rust::Value::Fn(
			"Row",
			&[
				("Path", Hosted::Rust::Quote::Fn(Each.Path)),
				("Create", false.to_string()),
				("Benign", Hosted::Rust::Quote::Fn(Each.Path)),
				("Toggle", Hosted::Rust::Quote::Fn(Each.Toggle)),
				(
					"Origin",
					Hosted::Rust::Quote::Fn(
						Common::Agent::Directory::Origin_Extras,
					),
				),
			],
		));
	}

	let Fields:Vec<String> = vec![
		Hosted::Rust::Field::Fn("Path", "&'static str"),
		Hosted::Rust::Field::Fn("Create", "bool"),
		Hosted::Rust::Field::Fn("Benign", "&'static str"),
		Hosted::Rust::Field::Fn("Toggle", "&'static str"),
		Hosted::Rust::Field::Fn("Origin", "&'static str"),
	];

	let Enabled = Hosted::Rust::Fn::Fn(
		"pub fn Enabled(Row:&Row) -> bool",
		&Hosted::Rust::Block::Fn(&[String::from(
			"Common::Agent::Directory::Enabled(Row.Toggle)",
		)]),
	);

	let Creatable = Hosted::Rust::Fn::Fn(
		"pub fn Creatable() -> Vec<&'static Row>",
		&Hosted::Rust::Block::Fn(&[String::from(
			"Rows.iter().filter(|Row| Row.Create && Enabled(Row)).collect()",
		)]),
	);

	let Benign = Hosted::Rust::Fn::Fn(
		"pub fn Benign() -> impl Iterator<Item = &'static str>",
		&Hosted::Rust::Block::Fn(&[String::from(
			"Rows.iter().map(|Row| Row.Benign).filter(|Each| !Each.is_empty())",
		)]),
	);

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(
		"// Agent and prompt directories derived by Maintain Build Mountain \
		 from Rest's",
	);

	Out.Line("// promptLocations fact and Common::Agent::Directory policy.");

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::Struct::Fn("Row", &Fields));

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::ConstTable::Fn("Rows", "Row", &Rows));

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::Doc::Fn(
		"Whether one row is switched on (the one toggle parser).",
	));

	Out.Line(&Enabled);

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::Doc::Fn(
		"The startup directories: enabled rows with `Create`.",
	));

	Out.Line(&Creatable);

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::Doc::Fn(
		"The benign-`ENOENT` substrings of the agent family.",
	));

	Out.Line(&Benign);

	Ok(Out.Finish())
}
