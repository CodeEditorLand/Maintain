//! # CLI::Run::Knowledge::Loop::Mine: Run one miner round over the assembly port (begin -> derive -> gate -> measure -> apply -> settle -> retire).
//!
//! ## Contract
//!
//! - `Fn(<Ledger>, <DryRun>, <Store>) -> Type<()>`: the `Mine` verb: Run one
//!   miner round over the assembly port (begin -> derive -> gate -> measure ->
//!   apply -> settle -> retire).
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run one miner round over the assembly port (begin -> derive -> gate ->
/// measure -> apply -> settle -> retire).
pub fn Fn(
	Ledger:Option<String>,

	DryRun:bool,

	Store:Option<String>,
) -> ErrorResultType<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let At = Ledger.map(std::path::PathBuf::from);

	match ::Mine::Round::Fn(
		std::path::Path::new(&Store),

		At.as_deref(),

		DryRun,
	) {
		Ok(Text) => {
			print!("{Text}");

			Ok(())
		},

		Err(Why) => Err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge(Why)),
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Runtime::Root;
