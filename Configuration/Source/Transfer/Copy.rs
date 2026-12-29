//! # Transfer::Copy: copy one tree into another, and only what differs
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Destination>, <DryRun>, <Apply>) -> Type<()>`: walks
//!   `Source` under its own ignore rules, compares both sides of every file,
//!   prints the plan and copies only the files whose bytes differ when `Apply`
//!   is true.
//! - `MUST` copy only when the two files' bytes differ; timestamps and sizes
//!   are never consulted (mechanism: `Plan::Same::Fn` compares full bytes).
//! - `MUST NOT` delete: the destination is written, never pruned.
//! - Refuses contradictory flags: `DryRun` and `Apply` together returns
//!   `Enum::Refused` (mechanism: `match` and `Result`).
//! - Refuses a missing source directory: `Guard` returns `Enum::Refused`
//!   (mechanism: `M!` guard).
//!
//! ## Limits
//!
//! - Does not delete files that exist only in the destination.
//! - Without `Apply`, prints the plan and a `refuse` line but returns `Ok(())`;
//!   writing is opt-in.
//! - Does not report a source path that cannot be made relative to `Source`; it
//!   is skipped.
//!
//! Implementation detail: `Plan::Build::Fn`, `Plan::Same::Fn`,
//! `Plan::Carry::Fn`, `Plan::Differing::Fn` and `Plan::Show::Fn` are the five
//! steps of that one operation.

pub mod Plan;

/// Print the plan, then copy the files that differ only on request.
///
/// # Errors
///
/// Returns `Err` when `DryRun` and `Apply` are both set, when `Source` is not
/// a directory, when the source cannot be read or walked, or when a
/// destination file cannot be read or written.
pub fn Fn(
	Source:&Path,

	Destination:&Path,

	DryRun:bool,

	Apply:bool,
) -> Type<()> {
	if DryRun && Apply {
		return Err(Enum::Refused(
			"--dry-run and --apply contradict each other".to_string(),
		));
	}

	M!(Guard(
		Source.is_dir(),
		Enum::Refused(format!(
			"source is not a directory: {}",
			Source.display()
		))
	));

	let Plan = crate::Transfer::Copy::Plan::Build::Fn(Source, Destination)?;

	crate::Transfer::Copy::Plan::Show::Fn(&Plan);

	match Apply {
		true => {
			println!(
				"  written\t{}",
				crate::Transfer::Copy::Plan::Carry::Fn(&Plan)?
			);

			Ok(())
		},

		false => {
			println!("  refuse\twriting requires --apply");

			println!(
				"  note\t{} files differ",
				crate::Transfer::Copy::Plan::Differing::Fn(&Plan)
			);

			Ok(())
		},
	}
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
