//! # Transfer::Copy::Plan::Same: Whether two paths hold the same bytes, with an absent side counting no.

/// Whether two paths hold the same bytes, with an absent side counting no.
pub(crate) fn Fn(Left:&Path, Right:&Path) -> Type<bool> {
	let Source = fs::read(Left).map_err(Enum::IO)?;

	let Target = M!(Take_Ok(fs::read(Right), Each, Cause, {
		match Cause.kind() {
			io::ErrorKind::NotFound => return Ok(false),

			_ => return Err(Enum::IO(Cause)),
		}
	}));

	Ok(Source == Target)
}

use std::{fs, io, path::Path};

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Transfer::{File, Struct},
};
use ::Runtime::Pool;
