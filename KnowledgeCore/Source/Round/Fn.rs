//! # Knowledge::Round::Fn: run the automaton until the state stops moving

/// Run the automaton until the state stops moving.
///
/// `Facts` is the transition: when the fact's digest differs from the one the
/// clock recorded, the round ingests it. When it is absent the loop still runs
/// and settles immediately, which is the correct behaviour for a store with
/// nothing to feed.
///
/// # Errors
///
/// Returns an error string when opening or reading the store fails, when
/// `Facts` cannot be read, or when ingesting or writing the clock fails.
pub fn Fn(
	Store: &Path,

	Facts: Option<&Path>,
) -> Result<super::Outcome::RoundOutcomeRow, String> {
	// The state before any round runs; each round is compared against the one
	// before it, so "settled" means a round that produced no change - not a
	// round that ran.
	let Initial = super::State::Fn(Store)?;

	let Result = Kernel::Fix::Run::Fn(
		Initial,
		super::Cap::Const as usize,
		|Previous, Pass| {
			let Round = Pass as u64;

			// The transition: ingest only when the input is new to this store.
			match Facts {
				Some(Facts) => {
					let Now = super::Input::Fn(Some(Facts))?;

					if super::Recorded::Fn(Store)?.as_deref()
						!= Some(Now.as_str())
					{
						Ingest::Fn::Fn(Store, Facts)?;
					}
				},

				None => {},
			}

			let Now = super::State::Fn(Store)?;

			// The clock records the settled round only once the state stops
			// moving.
			if Now == *Previous {
				super::Clock::Fn(
					Store,
					&Record::Clock::RecordClock {
						Input: super::Input::Fn(Facts)?,

						Round,

						Schema: Record::Clock::Schema::Const.to_string(),

						Settled: Round,

						State: Now.clone(),
					},
				)?;
			}

			Ok(Now)
		},
	);

	match Result {
		Ok((Settled, Pass)) => {
			Ok(super::Outcome::RoundOutcomeRow {
				Converged: true,

				Oscillated: false,

				Rounds: Pass as u64,

				State: Settled,
			})
		},

		Err(Kernel::Fix::Error::FixErrorEnum::Step(Why)) => Err(Why),

		// A state that repeats an earlier round is a circle, not a fixed point.
		Err(Kernel::Fix::Error::FixErrorEnum::Oscillates { Passes, State }) => {
			Ok(super::Outcome::RoundOutcomeRow {
				Converged: false,

				Oscillated: true,

				Rounds: Passes as u64,

				State,
			})
		},

		Err(Kernel::Fix::Error::FixErrorEnum::Unsettled { Passes, State }) => {
			Ok(super::Outcome::RoundOutcomeRow {
				Converged: false,

				Oscillated: false,

				Rounds: Passes as u64,

				State,
			})
		},
	}
}

use std::path::Path;

use ::Knowledge::Record;

use crate::Ingest;
