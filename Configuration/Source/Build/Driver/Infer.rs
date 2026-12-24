//! # Build::Driver::Infer: the inference procedure's functional driver
//!
//! ## Contract
//!
//! - `Context`, `Outcome` and `Handler`: the hook input, hook output and
//!   `fn(&Context) -> Result<Outcome, String>` handler type.
//! - `Handler_For(&str) -> Option<Handler>`: resolves the seven non-retire
//!   hooks `scan`, `parse`, `extract`, `lower`, `project`, `verify` and
//!   `settle`, or returns `None`.
//! - `Run(&[Store::Workflow::Step::Type], &Context) -> (Vec<Store::Workflow::Step::Type>,
//!   Result<(), String>)`: folds the plan through `Store::Workflow::Procedure::Advance::Fn`
//!   in order, marking `Ran` on `Ok` and `Refused` plus a stop on `Err`.
//! - `CLI(bool) -> Result<(), crate::Runtime::Error::Enum>`: the `Maintain
//!   Infer [--DryRun]` entry point.
//! - `MUST` a dry run print the plan and change nothing.
//! - `MUST` stop on the first refusal so later steps never claim to have run.
//! - Refuses an unknown hook by name (mechanism: `match` returns `None`, then
//!   `Run` returns `Err`).
//! - Refuses an absent upstream root on `scan` (mechanism: `Guard` macro
//!   returns `Err`).
//! - Refuses a non-zero `Rest facts` or `Rest model` exit (mechanism: `match`
//!   returns `Err`).
//! - Refuses an absent store on `extract` or `lower` (mechanism: `Guard` macro
//!   returns `Err`) and a diagnostic on `verify` (mechanism: `Result` through
//!   `Build::Driver::Export::Store::Refresh_Store::Fn`).
//!
//! ## Limits
//!
//! - Does not own the inference plan, transitions or receipts;
//!   `Store::Workflow::Procedure` owns them.
//! - Does not create the knowledge store; steps refuse when it is absent.
//!
//! Cohesive mechanism: the handler table, fold and CLI entry point share the
//! `Procedure/Infer` plan and refusal format.

/// The `Maintain Infer [--DryRun]` entry point: derive the inference plan from
/// the `Procedure/Infer` port, print it on a dry run, or fold it through the
/// runner, persist the `Step` rows, settle, derive and write the receipt,
/// append the reduction and refresh the keys.
///
/// # Errors
///
/// Returns `Runtime::Error::Enum::Refused` when the port is absent, the plan
/// cannot be derived, the fold refuses, or a store write, settle, receipt,
/// reduction or key refresh fails.
pub fn Fn(DryRun:bool) -> crate::Runtime::Error::Result::Type<()> {
	let Root = crate::Runtime::Root::Fn::Fn()?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Profile = String::from("Infer");

	let Port = Store::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Infer")
		.ok_or_else(|| {
			crate::Runtime::Error::Enum::Refused(String::from(
				"infer plan refused: port `Procedure/Infer` is not declared",
			))
		})?;

	let Input = String::from("working-tree");

	let Plan = Store::Workflow::Procedure::Plan::Fn(&Port, &Profile, &Input)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	if DryRun {
		println!("infer plan {}", Store::Workflow::Procedure::Plan_Digest::Fn(&Plan));

		for (Index, Step) in Plan.iter().enumerate() {
			println!(
				"infer step {}/{} {} digest={}",
				Index + 1,
				Plan.len(),
				Step.ID,
				&Step.Digest[..12]
			);
		}

		println!("Dry run complete. No changes made.");

		return Ok(());
	}

	let Context = Context {
		Environment:Vec::new(),

		Knowledge:Knowledge.clone(),

		Profile:Profile.clone(),

		Rest:Constructive::Requirement::Binary::Fn("Rest", &Root, false),

		Root:Root.clone(),
	};

	let (Steps, Outcome) = Run(&Plan, &Context);

	crate::Build::Driver::Procedure::Finish::Fn(
		&Knowledge,
		&Steps,
		Outcome,
		Knowledge.is_file(),
		&crate::Build::Driver::Procedure::Settle::Struct {
			Name:"infer",

			Procedure:"Procedure/Infer",

			Receipt_Prefix:"infer",

			Subject:&Profile,

			Scope:&format!("profile {Profile}"),
		},
	)?;

	Ok(())
}

pub mod Contract;
pub mod Hook;
pub mod Support;
pub mod Pipeline;

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as CLI;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Support::Run_Rest::Fn as Run_Rest;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Extract::Fn as Extract;
use crate::Build::Driver::Infer::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Infer::Support::Upstream_Revision::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Hook::Project::Fn as Project;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
