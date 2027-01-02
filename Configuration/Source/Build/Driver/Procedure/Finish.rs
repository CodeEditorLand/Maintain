//! # Build::Driver::Procedure::Finish: persist the folded steps, settle a fully ran plan under one receipt and refresh the keys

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
	Knowledge: &Path,

	Steps: &[Store::Workflow::Step::Type],

	Outcome: Result<(), String>,

	Present: bool,

	Settle: &Settle<'_>,
) -> Result<String, RuntimeErrorEnum> {
	let Name = Settle.Name;

	let Scope = Settle.Scope;

	if Present {
		Store::Workflow::Step::Write(Knowledge, Steps).map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!(
				"{Name} steps for {Scope}: {Cause}"
			))
		})?;

		// A refused fold leaves the rows behind too, so the derived tables and
		// keys must be current before the run returns.
		crate::Build::Driver::Export::Store::Refresh_Derived::Fn(Knowledge)
			.map_err(|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"{Name} derived refresh for {Scope}: {Cause}"
				))
			})?;
	}

	match Outcome {
		Ok(()) => {
			let Receipt_ID = format!(
				"{}-{}",
				Settle.Receipt_Prefix,
				&Store::Workflow::Procedure::Plan_Digest::Fn(Steps)[..12]
			);

			let Settled =
				Store::Workflow::Procedure::Settle::Fn(Steps, &Receipt_ID)
					.map_err(|Cause| {
						RuntimeErrorEnum::Refused(format!(
							"{Name} settle for {Scope}: {Cause}"
						))
					})?;

			let Receipt = Store::Workflow::Procedure::Receipt::Fn(&Settled)
				.map_err(|Cause| {
					RuntimeErrorEnum::Refused(format!(
						"{Name} receipt for {Scope}: {Cause}"
					))
				})?;

			if Present {
				Store::Workflow::Step::Write(Knowledge, &Settled).map_err(
					|Cause| {
						RuntimeErrorEnum::Refused(format!(
							"{Name} settled steps for {Scope}: {Cause}"
						))
					},
				)?;

				Store::Workflow::Receipt::Write(Knowledge, &[Receipt.clone()])
					.map_err(|Cause| {
						RuntimeErrorEnum::Refused(format!(
							"{Name} receipt write for {Scope}: {Cause}"
						))
					})?;

				Store::Flow::Reduction::Append::Fn(
					Knowledge,
					Settle.Procedure,
					&Receipt.Output,
					&[],
				)
				.map_err(|Cause| {
					RuntimeErrorEnum::Refused(format!(
						"{Name} reduction for {Scope}: {Cause}"
					))
				})?;

				Store::Flow::Reducer::Run::Fn(Knowledge, "Key::Collect")
					.map_err(|Cause| {
						RuntimeErrorEnum::Refused(format!(
							"{Name} keys refresh for {Scope}: {Cause}"
						))
					})?;
			}

			println!("{Name} settled {Receipt_ID}");

			Ok(Receipt_ID)
		},

		Err(Cause) => {
			Err(RuntimeErrorEnum::Refused(format!(
				"{Name} {}: {Cause}",
				Settle.Subject
			)))
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use crate::Build::Driver::Procedure::{
	Outcome::ProcedureOutcomeRow as Outcome,
	Run::Fn as Run,
	Settle::ProcedureSettle as Settle,
};
use self::Fn as Finish;
