//! # CLI::Run::Inspect::Report::Census: Count Rust files, lines, tests and panic-prone tokens in the tree.
//!
//! ## Contract
//!
//! - `Fn(<Tree>, <Out>, <ByCrate>) -> Type<()>`: the `Census` verb: Count Rust
//!   files, lines, tests and panic-prone tokens in the tree.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Count Rust files, lines, tests and panic-prone tokens in the tree.
pub fn Fn(
	Tree:Option<std::path::PathBuf>,

	Out:Option<std::path::PathBuf>,

	ByCrate:bool,
) -> ErrorResultType<()> {

	let Root = M!(Take_Some_Or(Tree, Path, {
		std::env::current_dir()
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::IO)?
	}));

	if ByCrate {
	let Rows = ::Census::By_Crate::Fn(&Root)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		for (Name, Each) in &Rows {
			::Runtime::Report::Line::Fn(
				Evidential::Record::Word::Enum::RecordWord::Note,

				&[
					Name,

					&Each.Files.to_string(),

					&Each.Lines.to_string(),

					&Each.Tests.to_string(),
				],
			);
		}

		return Ok(());
	}

	let Counts = ::Census::Fn::Fn(&Root)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Kind,

		&[
			"Census",

			&Counts.Files.to_string(),

			&Counts.Lines.to_string(),

			&Counts.Tests.to_string(),
		],
	);

	let Panic = [
		"Panic",

		&Counts.Unwraps.to_string(),

		&Counts.Expects.to_string(),

		&Counts.Panics.to_string(),

		&Counts.Unreachables.to_string(),

		&Counts.Todos.to_string(),

		&Counts.Unimplementeds.to_string(),
	];

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Note,

		&Panic,
	);

	let Central = [
		"Census",

		&Counts.Raw_Cfg.to_string(),

		&Counts.Build_Script_Lines.to_string(),

		&Counts.Element_Assemblies.to_string(),

		&Counts.Materials.to_string(),
	];

	::Runtime::Report::Line::Fn(
		Evidential::Record::Word::Enum::RecordWord::Kind,

		&Central,
	);

	match Out {
		Some(Out) => {
			Hosted::File::WriteChanged::Fn(
				&Out,

				&format!(
					"{}\n{}\n{}\n",

					Evidential::Record::Text::Fn(
						Evidential::Record::Word::Enum::RecordWord::Kind,

						&[
							"Census",

							&Counts.Files.to_string(),

							&Counts.Lines.to_string(),

							&Counts.Tests.to_string(),
						],
					),

					Evidential::Record::Text::Fn(
						Evidential::Record::Word::Enum::RecordWord::Note,

						&Panic
					),

					Evidential::Record::Text::Fn(
						Evidential::Record::Word::Enum::RecordWord::Kind,

						&Central
					)
				),
			)
			.map_err(|Cause| {
				::Generator::Runtime::Error::RuntimeErrorEnum::IO(std::io::Error::other(
					Cause,
				))
			})?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(&Out);
		},

		None => {},
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
