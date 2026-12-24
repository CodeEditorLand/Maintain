//! # Build::Driver::Procedure::Run: Fold `Plan` through `Store::Workflow::Procedure::Advance::Fn`: one handler call per step

use std::path::Path;
use crate::Runtime::Error::Enum;

use self::Fn as Run;
use crate::Build::Driver::Procedure::Outcome::Struct as Outcome;
use crate::Build::Driver::Procedure::Handler::Type as Handler;
use crate::Build::Driver::Procedure::Verify::Fn as Verify;
use crate::Build::Driver::Procedure::Settle_Outcome::Fn as Settle_Outcome;
use crate::Build::Driver::Procedure::Settle::Struct as Settle;
use crate::Build::Driver::Procedure::Finish::Fn as Finish;

/// Fold `Plan` through `Store::Workflow::Procedure::Advance::Fn`: one handler call per step
/// in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns the steps
/// folded so far and the first refusal, or `Ok(())` when every step ran.
pub fn Fn<Context>(
	Plan:&[Store::Workflow::Step::Type],

	Context:&Context,

	Handler_For:fn(&str) -> Option<Handler<Context>>,

	Name:&str,
) -> (Vec<Store::Workflow::Step::Type>, Result<(), String>) {
	let mut Steps:Vec<Store::Workflow::Step::Type> = Plan.to_vec();

	for Step in Plan {
		let Hook = Step.ID.rsplit('/').next().unwrap_or("");

		match Handler_For(Hook) {
			Some(Handler) => {
				match Handler(Context) {
					Ok(One) => {
						match Store::Workflow::Procedure::Advance::Fn(
							&Steps,
							Hook,
							"Ran",
							&One.Digest,
							&One.Command,
							&One.Gate,
							&One.Receipt,
						) {
							Ok(Next) => Steps = Next,

							Err(Cause) => return (Steps, Err(Cause)),
						}
					},

					Err(Cause) => {
						match Store::Workflow::Procedure::Advance::Fn(
							&Steps, Hook, "Refused", "", "", "", "",
						) {
							Ok(Next) => Steps = Next,

							Err(Advance_Cause) => {
								return (Steps, Err(Advance_Cause));
							},
						}

						return (Steps, Err(Cause));
					},
				}
			},

			None => {
				match Store::Workflow::Procedure::Advance::Fn(
					&Steps, Hook, "Refused", "", "", "", "",
				) {
					Ok(Next) => Steps = Next,

					Err(Cause) => return (Steps, Err(Cause)),
				}

				return (Steps, Err(format!("unknown {Name} hook: {Hook}")));
			},
		}
	}

	(Steps, Ok(()))
}
