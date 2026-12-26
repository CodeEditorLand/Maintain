//! # Knowledge::Round::Clock: write the clock record for this round

/// Write the clock record for this round.
pub(in crate::Knowledge::Cycle::Round) fn Fn(
	Store:&Path,

	Clock:&Record::Clock::Type,
) -> Result<(), String> {

	let Database = M!(Take_Ok_Or(
		Database::Type::Open(Store),

		Each,

		_,

		M!(Database::Type::Fn(Store) |> Text)?
	));

	let Bytes = M!(serde_json::to_vec(Clock) |> Text)?;

	M!(Database.Write(ClockTable, ClockKey, Bytes.as_slice()) |> Text)
}

use std::path::Path;

use Tabular::Storage::Table::Foundation::Identity::{
	Clock::Const as ClockTable,
	ClockKey::Const as ClockKey,
};

use crate::Knowledge::{Database, Record};
