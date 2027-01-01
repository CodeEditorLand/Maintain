//! # CLI::Run::Knowledge::Store::Publish: Declare one artefact: digest the address and write the record.
//!
//! ## Contract
//!
//! - `Fn(<Element>, <Kind>, <At>, <Variant>, <Store>) -> Type<()>`: the
//!   `Publish` verb: Declare one artefact: digest the address and write the
//!   record.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Declare one artefact: digest the address and write the record.
pub fn Fn(
	Element:Option<String>,

	Kind:String,

	At:Option<String>,

	Variant:String,

	Store:Option<String>,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Element = Element.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Publish needs --Element <name>",
		))
	})?;

	let At = At.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Publish needs --At <address>",
		))
	})?;

	let Artefact = ::KnowledgeCore::Publish::Fn(
		std::path::Path::new(&Store),

		&Element,

		&Kind,

		&At,

		&Variant,

		0,
	)
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?;

	println!(
		"published {} {} at {} digest {}",

		Artefact.Element, Artefact.Kind, Artefact.At, Artefact.Digest
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
