//! # Knowledge::Round: the automaton, one tick at a time
//!
//! ## What this is
//!
//! A fixed-point loop over the store. Each round hashes the state, runs the
//! transition if its input changed, and hashes again. It stops when the hash stops
//! moving - that is the finished calculation - and it stops early if a hash repeats
//! an earlier one, because that is oscillation, not convergence.
//!
//! ## Why it exists
//!
//! With a loop, the build needs no scheduler: every participant reads one state per
//! round, and order stops mattering. A cycle is no longer a build-order puzzle - it
//! either narrows to a fixed point or it oscillates, and both are observable.
//!
//! ## What it refuses
//!
//! - An unbounded loop: a `Cap` ends it, so a non-converging automaton reports
//!   rather than spins.
//! - Convergence claimed from a single round: the first round always changes the
//!   state, so "settled" requires a round that changed nothing.
//! - Oscillation reported as success: a repeated state hash is a circular
//!   dependency being surfaced, and it fails the verb.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::Identity::Digest;
use crate::Knowledge::{Database, Ingest, ReadOnly, Record, Table};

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
/// `Facts` is the transition: when the fact's digest differs from the one the clock
/// recorded, the round ingests it. When it is absent the loop still runs and settles
/// immediately, which is the correct behaviour for a store with nothing to feed.
pub fn Fn(Store:&Path, Facts:Option<&Path>) -> Result<Outcome, String> {
	let mut Seen:Vec<String> = Vec::new();

	let mut Round = 0u64;

	loop {
		Round += 1;

		if Round > Cap {
			return Ok(Outcome {
				Rounds:Round - 1,

				Converged:false,

				Oscillated:false,

				State:State(Store)?,
			});
		}

		let Before = State(Store)?;

		// A hash that repeats the previous round means nothing moved: settled.
		if Seen.last().is_some_and(|Each| *Each == Before) {
			let Settled = Record::Clock::Type {
				Schema:Record::Clock::SCHEMA.to_string(),

				Round,

				Input:Input(Facts)?,

				State:Before.clone(),

				Settled:Round,
			};

			Clock(Store, &Settled)?;

			return Ok(Outcome {
				Rounds:Round,

				Converged:true,

				Oscillated:false,

				State:Before,
			});
		}

		// A hash that repeats an older round means the loop went round in a circle.
		if Seen.contains(&Before) {
			return Ok(Outcome {
				Rounds:Round - 1,

				Converged:false,

				Oscillated:true,

				State:Before,
			});
		}

		Seen.push(Before.clone());

		// The transition: ingest when the input is new to this store.
		if let Some(Facts) = Facts {
			let Now = Input(Some(Facts))?;

			if Recorded(Store)?.as_deref() != Some(Now.as_str()) {
				Ingest::Fn(Store, Facts)?;
			}
		}

		Clock(
			Store,
			&Record::Clock::Type {
				Schema:Record::Clock::SCHEMA.to_string(),

				Round,

				Input:Input(Facts)?,

				State:Before,

				Settled:0,
			},
		)?;
	}
}

/// The hash of everything the store holds, sorted so it is order-independent.
pub fn State(Store:&Path) -> Result<String, String> {
	if !Store.is_file() {
		return Ok(String::from("empty"));
	}

	let Store_ = ReadOnly::Type::Open(Store).map_err(|Each| format!("{Each}"))?;

	let mut Rows:BTreeMap<String, Vec<u8>> = BTreeMap::new();

	for Each in Store_.Each(Table::Service).map_err(|Each| format!("{Each}"))? {
		Rows.insert(format!("service/{}", Each.0), Each.1);
	}

	for Each in Store_.Each(Table::Clock).map_err(|Each| format!("{Each}"))? {
		Rows.insert(format!("clock/{}", Each.0), Each.1);
	}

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
			let Bytes = std::fs::read(At).map_err(|Each| format!("{}: {Each}", At.display()))?;

			Ok(Digest::Type::Fn(&Bytes).Text().to_string())
		}
	}
}

/// The input digest the clock recorded, if any.
fn Recorded(Store:&Path) -> Result<Option<String>, String> {
	if !Store.is_file() {
		return Ok(None);
	}

	let Store_ = ReadOnly::Type::Open(Store).map_err(|Each| format!("{Each}"))?;

	match Store_
		.Read(Table::Clock, Table::ClockKey)
		.map_err(|Each| format!("{Each}"))?
	{
		None => Ok(None),

		Some(Bytes) => {
			let Clock:Record::Clock::Type =
				serde_json::from_slice(&Bytes).map_err(|Each| format!("{Each}"))?;

			Ok(Some(Clock.Input))
		}
	}
}

/// Write the clock record for this round.
fn Clock(Store:&Path, Clock:&Record::Clock::Type) -> Result<(), String> {
	let Database = match Database::Type::Open(Store) {
		Ok(Each) => Each,

		Err(_) => Database::Type::Fn(Store).map_err(|Each| format!("{Each}"))?,
	};

	let Bytes = serde_json::to_vec(Clock).map_err(|Each| format!("{Each}"))?;

	Database
		.Write(Table::Clock, Table::ClockKey, Bytes.as_slice())
		.map_err(|Each| format!("{Each}"))
}
