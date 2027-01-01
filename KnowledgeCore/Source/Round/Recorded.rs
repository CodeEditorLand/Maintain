//! # Knowledge::Round::Recorded: the input digest the clock recorded, if any

/// The input digest the clock recorded, if any.
pub(in crate::Round) fn Fn(
	Store:&Path,
) -> Result<Option<String>, String> {

	if !Store.is_file() {
		return Ok(None);
	}

	let Store_ = M!(ReadOnly::KnowledgeReadOnly::Open(Store) |> Text)?;

	// Likewise for the clock: no table means no round has been recorded.
	match Store_.Read(ClockTable, ClockKey).unwrap_or(None) {
		None => Ok(None),

		Some(Bytes) => {
			let Clock:Record::Clock::RecordClock =
				M!(Store::Foundation::Family::Codec::Decode(&Bytes) |> Text)?;

			Ok(Some(Clock.Input))
		},
	}
}

use std::path::Path;

use Tabular::Storage::Table::Foundation::Identity::{
	Clock::Const as ClockTable,
	ClockKey::Const as ClockKey,
};

use ::Knowledge::{ReadOnly, Record};
