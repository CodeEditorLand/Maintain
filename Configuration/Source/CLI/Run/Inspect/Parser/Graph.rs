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
pub fn Fn(Path: Option<std::path::PathBuf>) -> ErrorResultType<()> {
	let Parsed = match Path {
		Some(Path) => {
			let Text = crate::CLI::Run::Contract::ReadFile::Fn(&Path)?;

			let Parsed =
				Compositional::Graph::Structure::Connective::Parse::Fn(&Text)
					.map_err(|Why| {
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						Why.Text(),
					)
				})?;

			M!(Guard(
				Compositional::Graph::Structure::Connective::Check_Digest::Fn(
					&Parsed
				),
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					"graph digest does not match its text".to_string()
				)
			));

			Compositional::Graph::Structure::Connective::Validate::Fn(&Parsed)
				.map_err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
				)?;

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Done,
				&[&Path.display().to_string(), &Parsed.Body.Digest],
			);

			Parsed
		},

		None => {
			let Out = ::MaintainDeclaration::Assembly::Graph().map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Done,
				&["Maintain", &Out.Body.Digest],
			);

			Out
		},
	};

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Kind,
		&[
			"Graph",
			&Parsed.Body.Nodes.len().to_string(),
			&Parsed.Body.Connections.len().to_string(),
			&Compositional::Graph::Structure::Connective::Roots::Fn(&Parsed)
				.len()
				.to_string(),
			&Compositional::Graph::Structure::Connective::Leaves::Fn(&Parsed)
				.len()
				.to_string(),
		],
	);

	for Each in &Parsed.Body.Nodes {
		let Degree = format!(
			"{}/{}/{}/{}",
			Compositional::Graph::Structure::Connective::Out::Fn(&Parsed, Each)
				.len(),
			Compositional::Graph::Structure::Connective::In::Fn(&Parsed, Each)
				.len(),
			Compositional::Graph::Structure::Connective::Neighbors::Fn(
				&Parsed, Each
			)
			.len(),
			Compositional::Graph::Structure::Connective::Closure::Fn(
				&Parsed, Each
			)
			.len()
		);

		::Runtime::Report::Line::Fn(
			Evidential::Record::Word::Enum::RecordWord::Note,
			&[&format!("{Each:?}"), &Degree],
		);
	}

	let Roots = Compositional::Graph::Structure::Connective::Roots::Fn(&Parsed)
		.iter()
		.map(|Each| format!("{Each:?}"))
		.collect::<Vec<_>>()
		.join(", ");

	let Leaves =
		Compositional::Graph::Structure::Connective::Leaves::Fn(&Parsed)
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
