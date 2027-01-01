//! # CLI::Run::Knowledge::Store::Knowledge: Fill the knowledge store from a fact, or show what it holds.
//!
//! ## Contract
//!
//! - `Fn(<Ingest>, <Store>, <Show>) -> Type<()>`: the `Knowledge` verb: Fill
//!   the knowledge store from a fact, or show what it holds.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Fill the knowledge store from a fact, or show what it holds.
pub fn Fn(
	Ingest: Option<String>,

	Store: Option<String>,

	Show: bool,
) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	// A stable address, not scratch: the store is derived, so it may be
	// rebuilt, but every verb must find it without being told where.
	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	if Show {
		let (Count, Keys) =
			::KnowledgeCore::Ingest::Show::Fn(std::path::Path::new(&Store))
				.map_err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge,
				)?;

		println!("store {} holds {} service record(s)", Store, Count);

		for Each in Keys.iter().take(20) {
			println!("  {Each}");
		}

		return Ok(());
	}

	let Ingest = Ingest.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Knowledge needs --Ingest <facts.json> or --Show",
		))
	})?;

	println!(
		"ingested {} service record(s) into {}",
		::KnowledgeCore::Ingest::Fn::Fn(
			std::path::Path::new(&Store),
			std::path::Path::new(&Ingest),
		)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?,
		Store
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
