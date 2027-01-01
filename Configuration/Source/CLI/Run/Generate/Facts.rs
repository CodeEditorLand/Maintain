//! # CLI::Run::Generate::Facts: verify or refresh the Rest fact tree
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `Facts` verb.
//!   - `Maintain Facts`: ensure freshness (`Facts::Ensure::Auto`); when stale
//!     it runs the existing Rest generator and re-verifies, printing whether
//!     facts were regenerated or already current.
//!   - `Maintain Facts --Check`: read-only verification
//!     (`Facts::Ensure::Check`); refuses stale facts with the exact
//!     regeneration instruction and writes nothing.
//!   - Opt-in proactor: with the `Reactor` Cargo feature and
//!     `LAND_REACTOR_FACTS` truthy, both modes run through one
//!     `Facts::Proactor` handle (`Ensure` with the caller's effective policy,
//!     `Check` read-only) on a current-thread runtime; the printed line and
//!     refusal text are unchanged. Without the feature or env the synchronous
//!     `Ensure::Auto`/`Ensure::Check` path below is exactly the default.
//! - Refuses a missing Rest binary, a failed generator run or facts that stay
//!   stale as `Generator::Runtime::Error::Enum::Refused`.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the freshness logic lives in `Facts`.
//! - Never runs cargo; the Rest binary must already be built.

/// Verify or refresh the Rest fact tree.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	#[cfg(feature = "Reactor")]
	{
		if ::Facts::Proactor::Requested() {
			return Proactor_Fn(&LandRoot, Check);
		}
	}

	if Check {
		::Facts::Ensure::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		println!("facts: fresh");

		return Ok(());
	}

	let Outcome = ::Facts::Ensure::Auto(&LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	println!(
		"facts: {}",
		match Outcome.Regenerated {
			true => "regenerated",

			false => "current",
		}
	);

	Ok(())
}

/// `Maintain Facts` / `Maintain Facts --Check` through one `Facts::Proactor`
/// handle on a current-thread runtime.
#[cfg(feature = "Reactor")]
fn Proactor_Fn(LandRoot: &std::path::Path, Check: bool) -> ErrorResultType<()> {
	let Runtime = match Hosted::Execution::Runtime::Current_Thread() {
		Ok(Runtime) => Runtime,

		Err(Why) => {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!("facts proactor runtime: {Why}"),
				),
			);
		},
	};

	Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async {
		let Handle = ::Facts::Proactor::Start(
			::Facts::Proactor::Options::default(),
			|_| {},
		);

		if Check {
			Handle.Check(LandRoot).await.map_err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
			)?;

			println!("facts: fresh");

			return Ok(());
		}

		let Outcome = Handle
			.Ensure(LandRoot)
			.await
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		println!(
			"facts: {}",
			match Outcome.Regenerated {
				true => "regenerated",

				false => "current",
			}
		);

		Ok(())
	})
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
