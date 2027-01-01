//! # Query::Exchange::Request::Run: read one request from stdin and answer it on stdout

/// Read one request from stdin and answer it on stdout.
///
/// # Errors
///
/// Returns an error when stdin exceeds `Intake::Contract::Limit::Const`, the
/// JSON cannot be
/// parsed or written, or `Execute` refuses the request.
pub fn Fn(Editor: &Path, Pin: &str, Store: &Path) -> ErrorResultType<()> {
	let mut Bytes: Vec<u8> = Vec::new();

	std::io::stdin()
		.lock()
		.take((Limit + 1) as u64)
		.read_to_end(&mut Bytes)
		.map_err(Error)?;

	match Bytes.len() <= Limit {
		true => {},

		false => {
			return Err(Error("the exchange request exceeds its budget"));
		},
	}

	let Reply = Execute(Editor, Pin, Store, {
		let Eliminated: Request =
			serde_json::from_slice(&Bytes).map_err(Error)?;

		Eliminated
	})?;

	let mut Out = std::io::stdout().lock();

	serde_json::to_writer(&mut Out, &Reply).map_err(Error)?;

	writeln!(Out).map_err(Error)
}

use std::{
	io::{Read, Write},
	path::Path,
};

use Intake::{
	Contract::Limit::Const as Limit,
	Record::Request::RecordRequestEnum as Request,
};
use ::Generator::Runtime::Error::Result::ErrorResultType;

use super::{super::Contract::Error::Fn as Error, Execute::Fn as Execute};
