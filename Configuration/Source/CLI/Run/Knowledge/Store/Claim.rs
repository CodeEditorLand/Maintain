//! # CLI::Run::Knowledge::Store::Claim: Declare what an Element needs before it can run.
//!
//! ## Contract
//!
//! - `Fn(<Element>, <From>, <Kind>, <Variant>, <All>, <Store>) -> Type<()>`:
//!   the `Claim` verb: Declare what an Element needs before it can run.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Declare what an Element needs before it can run.
pub fn Fn(
	Element:Option<String>,

	From:Option<String>,

	Kind:String,

	Variant:String,

	All:bool,

	Store:Option<String>,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	if All {
		let Count = ::KnowledgeCore::Claim::Declare_All::Declare_All(
			std::path::Path::new(&Store),
		)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?;

		println!("claims	{Count} declared");

		return Ok(());
	}

	let Element = Element.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Claim needs --Element <name>",
		))
	})?;

	let From = From.ok_or_else(|| {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(String::from(
			"Claim needs --From <producer>",
		))
	})?;

	let Claim = ::KnowledgeCore::Claim::Declare::Declare(
		std::path::Path::new(&Store),

		&Element,

		&From,

		&Kind,

		&Variant,
	)
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?;

	println!(
		"claimed {} needs {} from {}",

		Claim.Element, Claim.Kind, Claim.From
	);

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
