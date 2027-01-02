//! # Format::Model::Run::Native: Run every pass that writes in Rust, one file at a time.
//!
//! ## Contract
//!
//! - `Fn`: run the native rule declared by `Kind::Pass::Rows` for every target,
//!   phase by phase: phase `0` first over the whole list (the line-ending
//!   normaliser), then the other native phases; every phase runs through
//!   `Runtime::Pool`, so the work is spread over the machine and the outcomes
//!   still arrive in walk order.
//! - `MUST` run phase `0` over the whole target list before any later native
//!   phase (mechanism: the outer phase loop).
//! - `MUST NOT` run a pass whose row names no native rule (mechanism:
//!   `Native_Of`).
//!
//! ## Limits
//!
//! - Does not run an external program pass; `External` owns those.
//! - Does not append a pass of its own: every native pass is a row in
//!   `Kind::Pass::Rows` and a leaf under this module.
//!
//! Because: the line endings go first over the whole list, so a pass that
//! inserts a line never has to think about a carriage return the normaliser has
//! not seen yet.
//!
//! Implementation detail: `Native_Of` is the row lookup; `Dos2Unix`,
//! `Markdown`, `Prettier` and `Rust` are the native rule leaves.

pub(crate) mod Dos2Unix;

pub(crate) mod Markdown;

pub(crate) mod Prettier;

pub(crate) mod Rust;

/// Run every native pass declared by `Kind::Pass::Rows`, one file at a time.
///
/// # Errors
///
/// Returns `Err` when a native rule fails on a target.
pub fn Fn(
	Targets: &[Target::Struct],
) -> ErrorResultType<Vec<Outcome::FormatOutcomeRow>> {
	let Max_Phase = crate::Kind::Pass::Rows
		.iter()
		.filter(|Each| Each.Native.is_some())
		.map(|Each| Each.Native_Phase)
		.max()
		.unwrap_or(0);

	let mut Outcomes: Vec<Outcome::FormatOutcomeRow> = Vec::new();

	for Phase in 0..=Max_Phase {
		let Selected: Vec<usize> = (0..Targets.len())
			.filter(|Index| {
				Native_Of(Targets[*Index].Kind, Phase).is_some()
			})
			.collect();

		let Done = Pool::Ordered::Fn::Fn(&Selected, |Index| {
			let Each = &Targets[*Index];

			match Native_Of(Each.Kind, Phase) {
				Some(Rule) => Rule(Each),

				None => Ok(None),
			}
		})?;

		Outcomes.extend(Done.into_iter().flatten());
	}

	Ok(Outcomes)
}

fn Native_Of(
	Pass: Kind::FormatKindEnum,
	Phase: u8,
) -> Option<crate::Kind::Pass::Native> {
	match Pass.Row() {
		Some(Each) => match Each.Native_Phase == Phase {
			true => Each.Native,

			false => None,
		},

		None => None,
	}
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Pool;

use crate::{Kind, Outcome, Target};
