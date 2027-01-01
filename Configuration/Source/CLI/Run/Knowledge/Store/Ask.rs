//! # CLI::Run::Knowledge::Store::Ask: Poll the store: what has been published, for one Element or all.
//!
//! ## Contract
//!
//! - `Fn(<Element>, <Kind>, <Digest>, <Store>) -> Type<()>`: the `Ask` verb:
//!   Poll the store: what has been published, for one Element or all.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Poll the store: what has been published, for one Element or all.
pub fn Fn(
	Element: Option<String>,

	Kind: Option<String>,

	Digest: bool,

	Store: Option<String>,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	// `--Digest` is the build's helper: one artefact's digest, alone on
	// the line, so a shell can capture it without parsing prose. A
	// package that needs "which build is this" asks this question
	// rather than grepping the table a human reads.
	if Digest {
		let (Element, Kind) = match (Element.as_deref(), Kind.as_deref()) {
			(Some(Element), Some(Kind)) => (Element, Kind),

			_ => {
				return Err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						"--Digest names one artefact: pass --Element \
						 and --Kind"
							.to_string(),
					),
				);
			},
		};

		println!(
			"{}",
			::KnowledgeCore::Ask::One::One(
				std::path::Path::new(&Store),
				Element,
				Kind,
			)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?
			.Digest
		);

		return Ok(());
	}

	let Artefacts = ::KnowledgeCore::Ask::Fn::Fn(
		std::path::Path::new(&Store),
		Element.as_deref(),
	)
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?;

	let Artefacts: Vec<_> = Artefacts
		.into_iter()
		.filter(|Each| {
			match Kind.as_deref() {
				Some(Wanted) => Each.Kind == Wanted,

				None => true,
			}
		})
		.collect();

	println!("{} artefact(s) published", Artefacts.len());

	for Each in &Artefacts {
		println!(
			"  {:<18} {:<8} {:<44} {}",
			Each.Element, Each.Kind, Each.At, Each.Digest
		);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
