//! # CLI::Run::Knowledge::Loop::Tick: Run the automaton until the state stops moving.
//!
//! ## Contract
//!
//! - `Fn(<Facts>, <Store>) -> Type<()>`: the `Tick` verb: Run the automaton
//!   until the state stops moving.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the dispatcher is
//!   `CLI::Run::Contract::Dispatch::Fn`.

/// Run the automaton until the state stops moving.
pub fn Fn(Facts: Option<String>, Store: Option<String>) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Store = Store.unwrap_or_else(|| {
		LandRoot
			.join(Common::Profile::Layout::Build::StoreFile::Const)
			.display()
			.to_string()
	});

	let Outcome = ::KnowledgeCore::Round::Fn::Fn(
		std::path::Path::new(&Store),
		Facts.as_ref().map(|Each| std::path::Path::new(Each)),
	)
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge)?;

	println!("{Outcome}");

	let (Ready, Waiting) =
		::KnowledgeCore::Claim::Ready::Ready(std::path::Path::new(&Store))
			.map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Knowledge,
			)?;

	println!("{} claim(s) ready, {} waiting", Ready.len(), Waiting.len());

	for Each in &Ready {
		println!("  ready    {Each}");
	}

	for Each in &Waiting {
		println!("  waiting  {Each}");
	}

	// An unsettled or oscillating automaton is a failure, not a report.
	M!(Guard(
		Outcome.Converged,
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"the loop did not settle: {Outcome}"
		))
	));

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
