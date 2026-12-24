//! # Build::Driver::Procedure::Finish: Persist the folded steps, refresh derived tables, settle a fully ran plan

/// Persist the folded steps, refresh derived tables, settle a fully ran plan
/// under one receipt, append the reduction and refresh keys; returns the
/// receipt id.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the procedure and scope when a step write,
/// derived refresh, settle, receipt, reduction or key refresh fails, or when
/// the fold refused.
pub fn Fn(
	Knowledge:&Path,

	Steps:&[Store::Workflow::Step::Type],

	Outcome:Result<(), String>,

	Present:bool,

	Settle:&Settle<'_>,
) -> Result<String, Enum> {
	let Name = Settle.Name;

	let Scope = Settle.Scope;

	if Present {
		Store::Workflow::Step::Write(Knowledge, Steps).map_err(|Cause| {
			Enum::Refused(format!("{Name} steps for {Scope}: {Cause}"))
		})?;

		// A refused fold leaves the rows behind too, so the derived tables and
		// keys must be current before the run returns.
		crate::Build::Driver::Export::Store::Refresh_Derived::Fn(Knowledge).map_err(|Cause| {
			Enum::Refused(format!(
				"{Name} derived refresh for {Scope}: {Cause}"
			))
		})?;
	}

	match Outcome {
		Ok(()) => {
			let Receipt_Id = format!(
				"{}-{}",
				Settle.Receipt_Prefix,
				&Store::Workflow::Procedure::Plan_Digest::Fn(Steps)[..12]
			);

			let Settled = Store::Workflow::Procedure::Settle::Fn(Steps, &Receipt_Id)
				.map_err(|Cause| {
					Enum::Refused(format!("{Name} settle for {Scope}: {Cause}"))
				})?;

			let Receipt =
				Store::Workflow::Procedure::Receipt::Fn(&Settled).map_err(|Cause| {
					Enum::Refused(format!(
						"{Name} receipt for {Scope}: {Cause}"
					))
				})?;

			if Present {
				Store::Workflow::Step::Write(Knowledge, &Settled).map_err(|Cause| {
					Enum::Refused(format!(
						"{Name} settled steps for {Scope}: {Cause}"
					))
				})?;

				Store::Workflow::Receipt::Write(Knowledge, &[Receipt.clone()]).map_err(
					|Cause| {
						Enum::Refused(format!(
							"{Name} receipt write for {Scope}: {Cause}"
						))
					},
				)?;

				Store::Flow::Reduction::Append::Fn(
					Knowledge,
					Settle.Procedure,
					&Receipt.Output,
					&[],
				)
				.map_err(|Cause| {
					Enum::Refused(format!(
						"{Name} reduction for {Scope}: {Cause}"
					))
				})?;

				Store::Flow::Reducer::Run::Fn(Knowledge, "Key::Collect").map_err(
					|Cause| {
						Enum::Refused(format!(
							"{Name} keys refresh for {Scope}: {Cause}"
						))
					},
				)?;
			}

			println!("{Name} settled {Receipt_Id}");

			Ok(Receipt_Id)
		},

		Err(Cause) => {
			Err(Enum::Refused(format!("{Name} {}: {Cause}", Settle.Subject)))
		},
	}
}

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Fn as Finish;
use crate::Build::Driver::Procedure::Outcome::Struct as Outcome;
use crate::Build::Driver::Procedure::Handler::Type as Handler;
use crate::Build::Driver::Procedure::Verify::Fn as Verify;
use crate::Build::Driver::Procedure::Settle_Outcome::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Settle::Struct as Settle;
use crate::Build::Driver::Procedure::Run::Fn as Run;
