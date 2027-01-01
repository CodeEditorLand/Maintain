//! # Transfer::Copy::Plan::Same: Whether two paths hold the same bytes, with an absent side counting no.

/// Whether two paths hold the same bytes, with an absent side counting no.
pub(crate) fn Fn(Left:&Path, Right:&Path) -> ErrorResultType<bool> {

	let Source = fs::read(Left).map_err(RuntimeErrorEnum::IO)?;

	let Target = M!(Take_Ok(fs::read(Right), Each, Cause, {
		match Cause.kind() {
			io::ErrorKind::NotFound => return Ok(false),

			_ => return Err(RuntimeErrorEnum::IO(Cause)),
		}
	}));

	Ok(Source == Target)
}

use std::{
	fs,
	io,
	path::Path,
};

use prun::Crawl::Request::Respect;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
