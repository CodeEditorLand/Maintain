//! # Build::Mountain::Agent: Mountain's agent directories from Rest's facts
//!
//! ## Contract
//!
//! - `EmitAgentDirectories(&mut Build) -> Result<(), Box<dyn
//!   std::error::Error>>`: read `../Rest/Generated/Facts/promptLocations.json`
//!   (Rest's compile-time reflection of `promptFileLocations.ts`), join every
//!   row with `Common::Agent::Directory` policy and extras, and write
//!   `Configuration/Source/Generated/AgentDirectories.rs`.
//! - `Fn(Facts:&Path) -> Result<String, String>`: render that module text;
//!   every row carries its `Origin` pointer into the upstream source.
//! - `MUST` keep the upstream paths out of this file: only the fact path and
//!   the policy selectors are literals (mechanism: the join over `FactRow`).
//! - `MUST` keep the existing generated file and warn when the fact is absent
//!   (mechanism: early return when `Facts` is not a file).
//! - Refuses a fact file that cannot be read or parsed (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer paths itself; Rest owns the upstream scan.
//! - Does not create the directories; Mountain's `AppLifecycle` reads the
//!   generated `Rows`.

use super::*;

/// The upstream fact Rest writes for the prompt and agent paths.
const Facts:&str = "../Rest/Generated/Facts/promptLocations.json";

/// The generated file in `Generated()`.
const File:&str = "AgentDirectories.rs";

/// One row of Rest's `promptLocations` fact.
#[derive(serde::Deserialize)]
#[allow(dead_code)]
struct FactRow {
	/// The upstream declaring array, or `Folder` for a constant.
	Family:String,

	/// The upstream symbol (`Array[index]` or the constant name).
	Name:String,

	/// The resolved upstream path.
	Path:String,

	/// The upstream `PromptFileSource` member, or empty.
	Source:String,

	/// The upstream `PromptsStorage` member, or empty.
	Storage:String,

	/// The upstream `<file>:<line>` pointer.
	Origin:String,
}

/// One row of the generated module.
struct Row {
	/// The home-relative path.
	Path:String,

	/// Whether Mountain ensures the directory exists at startup.
	Create:bool,

	/// The benign-`ENOENT` substring.
	Benign:String,

	/// The environment variable that switches the row off.
	Toggle:String,

	/// The upstream `<file>:<line>` pointer.
	Origin:String,
}

/// Emit `Generated/AgentDirectories.rs` from Rest's prompt-location fact.
///
/// # Errors
///
/// Returns an error when the fact cannot be read or parsed or the generated
/// file cannot be written.
pub(super) fn EmitAgentDirectories(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch(Facts);

	if !Path::new(Facts).is_file() {
		println!(
			"cargo:warning=prompt-location facts absent ({}); reusing \
			 existing {File}",
			Facts
		);

		return Ok(());
	}

	let Text = Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub(super) fn Fn(Facts:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(Facts)
		.map_err(|Each| format!("{}: {Each}", Facts.display()))?;

	let Parsed:Vec<FactRow> = serde_json::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", Facts.display()))?;

	let mut Rows:Vec<Row> = Vec::new();

	for Each in &Parsed {
		let (Create, Toggle) =
			Common::Agent::Directory::Create(&Each.Family, &Each.Source);

		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		Rows.push(Row {
			Benign:Path.to_string(),

			Create,

			Origin:Each.Origin.clone(),

			Path:Path.to_string(),

			Toggle:Toggle.to_string(),
		});
	}

	for Each in Common::Agent::Directory::Extras {
		Rows.push(Row {
			Benign:Each.Path.to_string(),

			Create:false,

			Origin:Common::Agent::Directory::Origin_Extras.to_string(),

			Path:Each.Path.to_string(),

			Toggle:Each.Toggle.to_string(),
		});
	}

	let Fields:Vec<String> = vec![
		Hosted::Rust::Field("Path", "&'static str"),
		Hosted::Rust::Field("Create", "bool"),
		Hosted::Rust::Field("Benign", "&'static str"),
		Hosted::Rust::Field("Toggle", "&'static str"),
		Hosted::Rust::Field("Origin", "&'static str"),
	];

	let Values:Vec<String> = Rows
		.iter()
		.map(|Each| {
			Hosted::Rust::Value(
				"Row",
				&[
					("Path", Hosted::Rust::Quote(&Each.Path)),
					("Create", Each.Create.to_string()),
					("Benign", Hosted::Rust::Quote(&Each.Benign)),
					("Toggle", Hosted::Rust::Quote(&Each.Toggle)),
					("Origin", Hosted::Rust::Quote(&Each.Origin)),
				],
			)
		})
		.collect();

	let Enabled = Hosted::Rust::Fn(
		"pub fn Enabled(Row:&Row) -> bool",
		&Hosted::Rust::Block(&[String::from(
			"Common::Agent::Directory::Enabled(Row.Toggle)",
		)]),
	);

	let Creatable = Hosted::Rust::Fn(
		"pub fn Creatable() -> Vec<&'static Row>",
		&Hosted::Rust::Block(&[String::from(
			"Rows.iter().filter(|Row| Row.Create && Enabled(Row)).collect()",
		)]),
	);

	let Benign = Hosted::Rust::Fn(
		"pub fn Benign() -> impl Iterator<Item = &'static str>",
		&Hosted::Rust::Block(&[String::from(
			"Rows.iter().map(|Row| Row.Benign).filter(|Each| !Each.is_empty())",
		)]),
	);

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(
		"// Agent and prompt directories derived by Maintain Build Mountain \
		 from Rest's",
	);

	Out.Line("// promptLocations fact and Common::Agent::Directory policy.");

	Out.Line(&Hosted::Rust::Blank());

	Out.Line(&Hosted::Rust::Struct("Row", &Fields));

	Out.Line(&Hosted::Rust::Blank());

	Out.Line(&Hosted::Rust::Const_Table("Rows", "Row", &Values));

	Out.Line(&Hosted::Rust::Blank());

	Out.Line(&Hosted::Rust::Doc(
		"Whether one row is switched on (the one toggle parser).",
	));

	Out.Line(&Enabled);

	Out.Line(&Hosted::Rust::Blank());

	Out.Line(&Hosted::Rust::Doc(
		"The startup directories: enabled rows with `Create`.",
	));

	Out.Line(&Creatable);

	Out.Line(&Hosted::Rust::Blank());

	Out.Line(&Hosted::Rust::Doc(
		"The benign-`ENOENT` substrings of the agent family.",
	));

	Out.Line(&Benign);

	Ok(Out.Finish())
}
