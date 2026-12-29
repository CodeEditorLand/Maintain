//! # Transfer::Copy::Plan::Show: Render one transfer plan as the lines the verb prints.

/// Render one transfer plan as the lines the verb prints.
pub(crate) fn Fn(Plan:&Struct) {
	println!(
		"transfer\t{}\t{}",
		Plan.Source.display(),
		Plan.Destination.display()
	);

	for Each in &Plan.Files {
		println!(
			"  {}\t{}",
			(match Each.Same {
				true => "same",

				false => "copy",
			}),
			Each.Relative.display()
		);
	}

	println!("total\t{}", Plan.Files.len());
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
