//! # CLI::Run::Inspect::Parser::Assembly: Parse an assembly file and print its digest.
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Type<()>`: the `Assembly` verb: Parse an assembly file and
//!   print its digest.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Parse an assembly file and print its digest.
pub fn Fn(Path: Option<std::path::PathBuf>) -> ErrorResultType<()> {
	match Path {
		Some(Path) => {
			let Text = crate::CLI::Run::Contract::ReadFile::Fn(&Path)?;

			let Parsed =
				Composite::Material::Assembly::MaterialAssembly::Parse(&Text)
					.ok_or_else(|| {
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						"assembly text did not parse".to_string(),
					)
				})?;

			Parsed.Check().map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Done,
				&[&Path.display().to_string(), &Parsed.Digest()],
			);

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Note,
				&[
					"Declaration",
					&Parsed.Materials.len().to_string(),
					&Parsed.Requires.len().to_string(),
					&Parsed.Provides.len().to_string(),
				],
			);
		},

		None => {
			let Declaration = ::MaintainDeclaration::Assembly::Declaration();

			Declaration.Check().map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			let Graph = ::MaintainDeclaration::Assembly::Graph().map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			let Root = Compositional::Graph::Vocabulary::Node::From_Kind::Fn(
				"assembly",
				&Declaration.Name,
			)
			.expect("assembly node kind");

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Kind,
				&[
					"Assembly",
					&Declaration.Name,
					&::MaintainDeclaration::Assembly::Addresses()
						.len()
						.to_string(),
					&Graph.Body.Nodes.len().to_string(),
					&Graph.Body.Connections.len().to_string(),
					&Compositional::Graph::Structure::Connective::Closure::Fn(
						&Graph, &Root,
					)
					.len()
					.to_string(),
				],
			);

			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Note,
				&[
					"Declaration",
					&Declaration.Materials.len().to_string(),
					&Declaration.Requires.len().to_string(),
					&Declaration.Provides.len().to_string(),
				],
			);
		},
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
