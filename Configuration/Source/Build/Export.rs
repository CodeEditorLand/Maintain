//! # Build::Export: the export runner's functional driver
//!
//! ## What this is
//!
//! `Context`, `Outcome`, `Handler`, `Handler_For` and `Run`: the handler table
//! mapping each export hook to `fn(&Context) -> Result<Outcome, String>` and
//! the fold that walks the export plan through `Store::Export::Advance`.
//!
//! ## Why it exists
//!
//! `Store::Export` owns the plan and the pure transition, and `Handlers` names
//! the hooks the runner wires. The driver is the other half: `Handler_For`
//! resolves each hook to its function, and `Run` folds the plan in order,
//! recording one outcome per step and stopping on the first refusal so a
//! failed hook never lets later steps claim to have run.
//!
//! ## What it refuses
//!
//! - A hook outside the eight non-retire hooks: `Handler_For` returns `None`
//!   and `Run` refuses it by name.
//! - An unwired effect hook: refused by name (`handler not wired: <hook>`),
//!   and the fold stops on the first refusal.
//! - An `Advance` fault: propagated with the steps folded so far.
//!
//! Schema index: `Export` declares the export runner's handler table and fold.

use std::path::PathBuf;

/// The inputs one export handler reads: the profile, the knowledge store path
/// and the two pure rows the first two hooks digest.
pub struct Context {
	pub Profile:String,

	pub Knowledge:PathBuf,

	pub Constraint:Store::Constraint::Type,

	pub Selection:Store::Selection::Type,
}

/// What one handler produces: the step's digest, command, gate and receipt.
pub struct Outcome {
	pub Digest:String,

	pub Command:String,

	pub Gate:String,

	pub Receipt:String,
}

/// One export hook handler: a pure function of the run context.
pub type Handler = fn(&Context) -> Result<Outcome, String>;

/// The `resolve` hook: digest the constraint row and name its command and
/// gate.
fn Resolve(Context:&Context) -> Result<Outcome, String> {
	let Digest = Store::Model::Digest_Of(&format!(
		"{}|{}|{}",
		Context.Constraint.Host,
		Context.Constraint.Required.join(","),
		Context.Constraint.Forbidden.join(","),
	));

	Ok(Outcome {
		Digest,

		Command:String::from("Constraint::From"),

		Gate:String::from("cargo test -p Store --test Constraint"),

		Receipt:String::new(),
	})
}

/// The `derive` hook: digest the selection row and name its command and gate.
fn Derive(Context:&Context) -> Result<Outcome, String> {
	let Digest = Store::Model::Digest_Of(&format!(
		"{}|{}",
		Context.Selection.Composition, Context.Selection.Host,
	));

	Ok(Outcome {
		Digest,

		Command:String::from("Selection::Derive"),

		Gate:String::from("cargo test -p Store --test Selection"),

		Receipt:String::new(),
	})
}

/// The `compile` hook, not yet wired.
fn Compile(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from("handler not wired: compile"))
}

/// The `stage` hook, not yet wired.
fn Stage(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from("handler not wired: stage"))
}

/// The `build` hook, not yet wired.
fn Build(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from("handler not wired: build"))
}

/// The `package` hook, not yet wired.
fn Package(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from("handler not wired: package"))
}

/// The `verify` hook, not yet wired.
fn Verify(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from("handler not wired: verify"))
}

/// The `settle` hook, not yet wired.
fn Settle(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from("handler not wired: settle"))
}

/// Resolve one export hook to its handler, or `None` when the hook is not one
/// of the eight non-retire hooks the runner wires.
pub fn Handler_For(Hook:&str) -> Option<Handler> {
	match Hook {
		"resolve" => Some(Resolve as Handler),

		"derive" => Some(Derive as Handler),

		"compile" => Some(Compile as Handler),

		"stage" => Some(Stage as Handler),

		"build" => Some(Build as Handler),

		"package" => Some(Package as Handler),

		"verify" => Some(Verify as Handler),

		"settle" => Some(Settle as Handler),

		_ => None,
	}
}

/// Fold the export plan through `Store::Export::Advance`: one handler call per
/// step in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns the
/// steps folded so far and the first refusal, or `Ok(())` when every step ran.
pub fn Run(
	Plan:&[Store::Export::Type],
	Context:&Context,
) -> (Vec<Store::Export::Type>, Result<(), String>) {
	let mut Steps:Vec<Store::Export::Type> = Plan.to_vec();

	for Step in Plan {
		let Hook = Step.Id.trim_start_matches("export/");

		match Handler_For(Hook) {
			Some(Handler) => match Handler(Context) {
				Ok(One) => {
					match Store::Export::Advance(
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
					match Store::Export::Advance(
						&Steps, Hook, "Refused", "", "", "", "",
					) {
						Ok(Next) => Steps = Next,

						Err(Advance_Cause) => {
							return (Steps, Err(Advance_Cause));
						},
					}

					return (Steps, Err(Cause));
				},
			},

			None => {
				match Store::Export::Advance(
					&Steps, Hook, "Refused", "", "", "", "",
				) {
					Ok(Next) => Steps = Next,

					Err(Cause) => return (Steps, Err(Cause)),
				}

				return (Steps, Err(format!("unknown export hook: {Hook}")));
			},
		}
	}

	(Steps, Ok(()))
}
