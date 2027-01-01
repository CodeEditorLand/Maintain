//! # Knowledge::Round::Clock: write the clock record for this round

/// Write the clock record for this round.
pub(in crate::Round) fn Fn(
	Store:&Path,

	Clock:&Record::Clock::RecordClock,
) -> Result<(), String> {

	let Database = M!(Take_Ok_Or(
		Database::KnowledgeDatabase::Open(Store),

		Each,

		_,

		M!(Database::KnowledgeDatabase::Fn(Store) |> Text)?
	));

	let Bytes = M!(Store::Foundation::Family::Codec::Encode(ClockKey, Clock) |> Text)?;

	M!(Database.Write(ClockTable, ClockKey, Bytes.as_slice()) |> Text)
}

use std::path::Path;

use Tabular::Storage::Table::Foundation::Identity::{
	Clock::Const as ClockTable,
	ClockKey::Const as ClockKey,
};

use ::Knowledge::{Database, Record};
