//! # CLI::Run::Inspect::Parser::Graph: Parse a graph file, validate it and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Graph` verb: Parse a graph file, validate
//!   it and print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse a graph file, validate it and print its digest.
pub fn Fn(Path:Option<std::path::PathBuf>) -> ErrorResultType<()> {
	let Parsed = match Path {
		Some(Path) => {
			let Text = crate::CLI::Run::Contract::ReadFile::Fn(&Path)?;

			let Parsed =
				Compositional::Graph::Structure::Connective::StructureConnective::Parse(
					&Text,
				)
				.map_err(|Why| {
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Why.Text())
				})?;

			M!(Guard(
				Parsed.Check_Digest(),
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					"graph digest does not match its text".to_string()
				)
			));

			Parsed
				.Validate()
				.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Done,
				&[&Path.display().to_string(), &Parsed.Digest],
			);

			Parsed
		},

		None => {
			let Out = ::MaintainDeclaration::Assembly::Graph()
				.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Done,
				&["Maintain", &Out.Digest],
			);

			Out
		},
	};

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Kind,
		&[
			"Graph",
			&Parsed.Nodes.len().to_string(),
			&Parsed.Connections.len().to_string(),
			&Parsed.Roots().len().to_string(),
			&Parsed.Leaves().len().to_string(),
		],
	);

	for Each in &Parsed.Nodes {
		let Degree = format!(
			"{}/{}/{}/{}",
			Parsed.Out(Each).len(),
			Parsed.In(Each).len(),
			Parsed.Neighbors(Each).len(),
			Parsed.Closure(Each).len()
		);

		::Runtime::Report::Line::Fn(
			Evidential::Record::Word::Enum::RecordWord::Note,
			&[&format!("{Each:?}"), &Degree],
		);
	}

	let Roots = Parsed
		.Roots()
		.iter()
		.map(|Each| format!("{Each:?}"))
		.collect::<Vec<_>>()
		.join(", ");

	let Leaves = Parsed
		.Leaves()
		.iter()
		.map(|Each| format!("{Each:?}"))
		.collect::<Vec<_>>()
		.join(", ");

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Note,
		&["Roots", &Roots],
	);

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Note,
		&["Leaves", &Leaves],
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
