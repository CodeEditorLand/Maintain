//! # Build::Transaction::Mountain::Fact::Agent::Fn: Render the generated module from the fact file.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let Parsed:Vec<Common::Agent::Directory::Type::Row::Struct> = serde_json::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Rows:Vec<String> = Vec::new();

	for Each in &Parsed {
		let (Create, Toggle) =
			Common::Agent::Directory::Policy::Create::Fn(&Each.Family, &Each.Source);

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

	for Each in Common::Agent::Directory::Table::Extras::Const {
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
						Common::Agent::Directory::Table::Origin_Extras::Const,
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
			"Common::Agent::Directory::Policy::Enabled::Fn(Row.Toggle)",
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

	let mut Out = Hosted::Text::Builder::Struct::New();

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

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Fact::Agent::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Agent::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Agent::EmitAgentDirectories::Fn as EmitAgentDirectories;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
