//! # Knowledge::Round: the automaton, one tick at a time
//!
//! ## Contract
//!
//! - `Fn(Store, Facts) -> Result<Outcome, String>`: express one round as a
//!   `Step(&State, Pass)` and drive it with `Kernel::Fix::Fix` (at most `Cap`
//!   passes) until the state hash stops moving, oscillates, or the cap is
//!   reached.
//! - `State(Store) -> Result<String, String>`: digest the sorted Service,
//!   Artefact and Claim rows; a non-file store hashes as `"empty"`.
//! - `MUST` ingest `Facts` only when its digest differs from the recorded clock
//!   input.
//! - `MUST NOT` include the Clock table in the state hash.
//! - `MUST` stop at `Cap` rounds and report `Converged: false`, `Oscillated:
//!   false` (mechanism: `Kernel::Fix::Fix_Error::Unsettled`).
//! - Refuses oscillation as success: a repeated state hash returns `Oscillated:
//!   true` (mechanism: `Kernel::Fix::Fix_Error::Oscillates`).
//! - `Converged` is set only when a round's state equals the previous state
//!   (mechanism: `Kernel::Fix::Fix` fixed point, `Now == Previous`).
//!
//! ## Limits
//!
//! - `Cap` bounds the `Kernel::Fix::Fix` driver at 16 passes; a run not settled
//!   by then is reported unsettled. Equality is `String` equality on the state
//!   hash.
//! - Does not validate that `Facts` exists before reading; read errors are
//!   returned as `String` messages.
//!
//! Because: with a fixed-point loop the build needs no scheduler and cycles
//! become observable.

use std::{fmt, path::Path};

use bbtree::unsync::BBTreeMap;

use Tabular::Table;

use Identity::Digest;

use crate::Knowledge::{Database, Ingest, ReadOnly, Record};

/// How many rounds a run may take before it is declared non-convergent.
pub const Cap:u64 = 16;

/// How one run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {

	/// Rounds that actually ran.
	pub Rounds:u64,

	/// True when a round left the state unchanged.
	pub Converged:bool,

	/// True when a state hash repeated an earlier round's, which is a cycle.
	pub Oscillated:bool,

	/// The state hash the run ended on.
	pub State:String,
}

impl fmt::Display for Outcome {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		let How = match (self.Converged, self.Oscillated) {
			(true, _) => "converged",

			(_, true) => "oscillated",

			_ => "unsettled",
		};

		write!(
			Form,

			"{How} after {} round(s), state {}",

			self.Rounds, self.State
		)
	}
}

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
pub fn Fn(Store:&Path, Facts:Option<&Path>) -> Result<Outcome, String> {

	// The state before any round runs; each round is compared against the one
	// before it, so "settled" means a round that produced no change - not a
	// round that ran.
	let Initial = State(Store)?;

	let Result = Kernel::Fix::Fix(Initial, Cap as usize, |Previous, Pass| {
		let Round = Pass as u64;

		// The transition: ingest only when the input is new to this store.
		match Facts {
			Some(Facts) => {
				let Now = Input(Some(Facts))?;

				if Recorded(Store)?.as_deref() != Some(Now.as_str()) {
					Ingest::Fn(Store, Facts)?;
				}
			},

			None => {},
		}

		let Now = State(Store)?;

		// The clock records the settled round only once the state stops moving.
		if Now == *Previous {
			Clock(
				Store,

				&Record::Clock::Type {
					Input:Input(Facts)?,

					Round,

					Schema:Record::Clock::Schema.to_string(),

					Settled:Round,

					State:Now.clone(),
				},
			)?;
		}

		Ok(Now)
	});

	match Result {
		Ok((Settled, Pass)) => {
			Ok(Outcome {
				Converged:true,

				Oscillated:false,

				Rounds:Pass as u64,

				State:Settled,
			})
		},

		Err(Kernel::Fix::Fix_Error::Step(Why)) => Err(Why),

		// A state that repeats an earlier round is a circle, not a fixed point.
		Err(Kernel::Fix::Fix_Error::Oscillates { Passes, State }) => {
			Ok(Outcome {
				Converged:false,

				Oscillated:true,

				Rounds:Passes as u64,

				State,
			})
		},

		Err(Kernel::Fix::Fix_Error::Unsettled { Passes, State }) => {
			Ok(Outcome {
				Converged:false,

				Oscillated:false,

				Rounds:Passes as u64,

				State,
			})
		},
	}
}

/// The hash of everything the store holds, sorted so it is order-independent.
///
/// # Errors
///
/// Returns an error string when opening or reading the store's tables fails.
pub fn State(Store:&Path) -> Result<String, String> {

	if !Store.is_file() {
		return Ok(String::from("empty"));
	}

	let Store_ = M!(ReadOnly::Type::Open(Store) |> Text)?;

	let mut Rows:BBTreeMap<String, Vec<u8>> = BBTreeMap::new();

	// An absent table and an empty table are the same answer: this store holds
	// no services. Treating absence as an error would make the first round of a
	// fresh store fail instead of settling.
	for Each in M!(Store_.Each(Table::Service) |> Default) {
		Rows.insert(format!("service/{}", Each.0), Each.1);
	}

	for Each in M!(Store_.Each(Table::Artefact) |> Default) {
		Rows.insert(format!("artefact/{}", Each.0), Each.1);
	}

	for Each in M!(Store_.Each(Table::Claim) |> Default) {
		Rows.insert(format!("claim/{}", Each.0), Each.1);
	}

	// The Clock table is deliberately excluded: it records *that* a round ran,
	// so hashing it would make the state differ every round and the loop never
	// settle.

	let mut Bytes:Vec<u8> = Vec::new();

	for (Key, Value) in &Rows {
		Bytes.extend_from_slice(Key.as_bytes());

		Bytes.push(0);

		Bytes.extend_from_slice(Value);

		Bytes.push(0);
	}

	Ok(Digest::Type::Fn(&Bytes).Text().to_string())
}

/// The digest of the input a round would consume.
fn Input(Facts:Option<&Path>) -> Result<String, String> {

	match Facts {
		None => Ok(String::new()),

		Some(At) => {
			let Bytes =
				M!(std::fs::read(At) |> Spanned("{}: {}", At.display()))?;

			Ok(Digest::Type::Fn(&Bytes).Text().to_string())
		},
	}
}

/// The input digest the clock recorded, if any.
fn Recorded(Store:&Path) -> Result<Option<String>, String> {

	if !Store.is_file() {
		return Ok(None);
	}

	let Store_ = M!(ReadOnly::Type::Open(Store) |> Text)?;

	// Likewise for the clock: no table means no round has been recorded.
	match Store_.Read(Table::Clock, Table::ClockKey).unwrap_or(None) {
		None => Ok(None),

		Some(Bytes) => {
			let Clock:Record::Clock::Type =
				M!(serde_json::from_slice(&Bytes) |> Text)?;

			Ok(Some(Clock.Input))
		},
	}
}

/// Write the clock record for this round.
fn Clock(Store:&Path, Clock:&Record::Clock::Type) -> Result<(), String> {

	let Database = M!(Take_Ok_Or(
		Database::Type::Open(Store),

		Each,

		_,

		M!(Database::Type::Fn(Store) |> Text)?
	));

	let Bytes = M!(serde_json::to_vec(Clock) |> Text)?;

	M!(Database.Write(Table::Clock, Table::ClockKey, Bytes.as_slice()) |> Text)
}
