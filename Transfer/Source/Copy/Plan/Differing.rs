//! # Transfer::Copy::Plan::Differing: How many files the destination does not already hold.

/// How many files the destination does not already hold.
pub(crate) fn Fn(Plan:&TransferTransfer) -> usize {

	let mut Count = 0usize;

	for Each in &Plan.Files {
		match Each.Same {
			true => {},

			false => Count += 1,
		}
	}

	Count
}

use std::io;

use prun::Crawl::Request::Respect;

use crate::TransferTransfer;
