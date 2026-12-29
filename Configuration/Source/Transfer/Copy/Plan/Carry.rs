//! # Transfer::Copy::Plan::Carry: Copy every file whose bytes differ, and report how many moved.

/// Copy every file whose bytes differ, and report how many moved.
pub(crate) fn Fn(Plan:&Struct) -> Type<usize> {
	let Differing:Vec<usize> = (0..Plan.Files.len())
		.filter(|Index| !Plan.Files[*Index].Same)
		.collect();

	let Done = Pool::Ordered::Fn::Fn(&Differing, |Index| -> Type<usize> {
		let Each = &Plan.Files[*Index];

		let At = Plan.Destination.join(&Each.Relative);

		match At.parent() {
			Some(Parent) => {
				fs::create_dir_all(Parent).map_err(Enum::IO)?;
			},

			None => {},
		}

		fs::copy(&Each.Path, &At).map_err(Enum::IO)?;

		Ok(1)
	})?;

	Ok(Done.iter().sum())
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
