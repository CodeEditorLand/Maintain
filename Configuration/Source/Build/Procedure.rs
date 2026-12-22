//! # Build::Procedure: the hook fold and settle pipeline every Build procedure shares
//!
//! ## Contract
//!
//! - `Outcome`: what one hook produced: `Digest`, `Command`, `Gate` and
//!   `Receipt`.
//! - `Handler<Context>`: `fn(&Context) -> Result<Outcome, String>`.
//! - `Run(&[Store::Step::Type], &Context, Handler_For, Name) ->
//!   (Vec<Store::Step::Type>, Result<(), String>)`: folds the plan through
//!   `Store::Procedure::Advance` in order, marking `Ran` on `Ok` and `Refused`
//!   plus a stop on `Err`; an unknown hook is refused as `unknown <Name> hook:
//!   <Hook>`.
//! - `Finish(&Path, &[Store::Step::Type], Result<(), String>, bool, &Settle)`:
//!   persists the folded steps and refreshes derived tables when the store is
//!   present, settles a fully ran plan under `<Receipt_Prefix>-<digest12>`,
//!   writes the receipt, appends the reduction and refreshes keys, returning
//!   the receipt id.
//! - `MUST` stop on the first refusal so later steps never claim to have run.
//! - `MUST` write no step row, receipt or reduction when the store is absent.
//!
//! ## Limits
//!
//! - Does not own the plan, transitions or receipts; `Store::Procedure` owns
//!   them.
//! - Does not own the hook table: each procedure keeps its own `Handler_For`.
//!
//! Because: the export, infer and substitute runners repeated the same fold
//! and settle body; one owner keeps their refusal format and store writes from
//! drifting apart.

use std::path::Path;

use crate::Runtime::Error::Enum;

/// What one hook produced: the step's digest, command, gate and receipt id.
pub struct Outcome {

	/// The digest of what the hook produced.
	pub Digest:String,

	/// The command that produced it.
	pub Command:String,

	/// The gate that judged it.
	pub Gate:String,

	/// The receipt id, empty until settle.
	pub Receipt:String,
}

/// One hook handler: a pure function of the run context.
pub type Handler<Context> = fn(&Context) -> Result<Outcome, String>;

/// The `verify` hook every procedure shares: refresh the derived tables and
/// run the store checks, reporting the zero-diagnostic outcome.
pub fn Verify(Knowledge:&Path) -> Result<Outcome, String> {

	crate::Build::Export::Refresh_Store(Knowledge)?;

	Ok(Outcome {
		Command:String::from("Store::Check::Run::Fn"),

		Digest:Projective::File::Digest_Of("checks=0"),

		Gate:String::from("0 diagnostics"),

		Receipt:String::new(),
	})
}

/// The `settle` hook every procedure shares: digest the settle over `Key` and
/// name `Command` and its gate.
pub fn Settle_Outcome(Command:&str, Key:&str) -> Outcome {

	Outcome {
		Command:String::from(Command),

		Digest:Projective::File::Digest_Of(&format!("settle|{Key}")),

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

		Receipt:String::new(),
	}
}

/// The names one procedure settles under: its label, port id, receipt prefix,
/// short subject and scope phrase.
pub struct Settle<'a> {

	/// The procedure label used in output and refusals (`export`, `infer`,
	/// `substitute`).
	pub Name:&'a str,

	/// The procedure port id (`Procedure/Export`, `Procedure/Infer`,
	/// `Procedure/Substitute`).
	pub Procedure:&'a str,

	/// The receipt id prefix (the profile name, `infer` or `substitute`).
	pub Receipt_Prefix:&'a str,

	/// The short subject named in the final refusal (profile name or service
	/// key).
	pub Subject:&'a str,

	/// The scope phrase named in each store failure (`profile <Name>` or the
	/// service key).
	pub Scope:&'a str,
}

/// Fold `Plan` through `Store::Procedure::Advance`: one handler call per step
/// in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns the steps
/// folded so far and the first refusal, or `Ok(())` when every step ran.
pub fn Run<Context>(
	Plan:&[Store::Step::Type],

	Context:&Context,

	Handler_For:fn(&str) -> Option<Handler<Context>>,

	Name:&str,
) -> (Vec<Store::Step::Type>, Result<(), String>) {

	let mut Steps:Vec<Store::Step::Type> = Plan.to_vec();

	for Step in Plan {
		let Hook = Step.ID.rsplit('/').next().unwrap_or("");

		match Handler_For(Hook) {
			Some(Handler) => {
				match Handler(Context) {
					Ok(One) => {
						match Store::Procedure::Advance(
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
						match Store::Procedure::Advance(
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
				match Store::Procedure::Advance(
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

/// Persist the folded steps, refresh derived tables, settle a fully ran plan
/// under one receipt, append the reduction and refresh keys; returns the
/// receipt id.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the procedure and scope when a step write,
/// derived refresh, settle, receipt, reduction or key refresh fails, or when
/// the fold refused.
pub fn Finish(
	Knowledge:&Path,

	Steps:&[Store::Step::Type],

	Outcome:Result<(), String>,

	Present:bool,

	Settle:&Settle<'_>,
) -> Result<String, Enum> {

	let Name = Settle.Name;

	let Scope = Settle.Scope;

	if Present {
		Store::Step::Write(Knowledge, Steps).map_err(|Cause| {
			Enum::Refused(format!("{Name} steps for {Scope}: {Cause}"))
		})?;

		// A refused fold leaves the rows behind too, so the derived tables and
		// keys must be current before the run returns.
		crate::Build::Export::Refresh_Derived(Knowledge).map_err(|Cause| {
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

				&Store::Procedure::Plan_Digest(Steps)[..12]
			);

			let Settled = Store::Procedure::Settle(Steps, &Receipt_Id)
				.map_err(|Cause| {
					Enum::Refused(format!("{Name} settle for {Scope}: {Cause}"))
				})?;

			let Receipt =
				Store::Procedure::Receipt(&Settled).map_err(|Cause| {
					Enum::Refused(format!(
						"{Name} receipt for {Scope}: {Cause}"
					))
				})?;

			if Present {
				Store::Step::Write(Knowledge, &Settled).map_err(|Cause| {
					Enum::Refused(format!(
						"{Name} settled steps for {Scope}: {Cause}"
					))
				})?;

				Store::Receipt::Write(Knowledge, &[Receipt.clone()]).map_err(
					|Cause| {
						Enum::Refused(format!(
							"{Name} receipt write for {Scope}: {Cause}"
						))
					},
				)?;

				Store::Reduction::Append(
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

				Store::Reducer::Run(Knowledge, "Key::Collect").map_err(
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
