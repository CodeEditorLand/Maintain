//! # Transfer::Copy::Plan::Differing: How many files the destination does not already hold.

/// How many files the destination does not already hold.
pub(crate) fn Fn(Plan:&Struct) -> usize {
	let mut Count = 0usize;

	for Each in &Plan.Files {
		match Each.Same {
			true => {},

			false => Count += 1,
		}
	}

	Count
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
