//! # Build::Export: the export runner's functional driver
//!
//! ## What this is
//!
//! `Context`, `Outcome`, `Handler`, `Handler_For` and `Run`: the handler table
//! mapping each export hook to `fn(&Context) -> Result<Outcome, String>` and
//! the fold that walks the export plan through `Store::Procedure::Advance`.
//! `Context` carries the profile, the knowledge store, the two pure rows, the
//! Land root, the Rest program, the profile environment, the loaded
//! configuration and the build arguments. `compile` runs `Rest server` and
//! resolves the `Rest/Tree` junction; `stage` resolves the same junction;
//! `build` runs the legacy build through `Build::CLI::Run::Execute` for a
//! desktop profile and resolves the `Rest/Tree` junction for the web
//! dispersion (`web-browser`), whose product is the server tree;
//! `package` digests the produced bundle or server tree; `verify` refreshes
//! the derived tables (`Cascade::Run`, `Keys::Collect`, `Boundary::Derive` and
//! write) and runs `Store::Check::Run` over an existing store; `settle` names
//! the settle digest and gate.
//!
//! ## Why it exists
//!
//! `Store::Procedure` owns the plan and the pure transition, and
//! `Export_Handlers` names
//! the hooks the runner wires. The driver is the other half: `Handler_For`
//! resolves each hook to its function, and `Run` folds the plan in order,
//! recording one outcome per step and stopping on the first refusal so a
//! failed hook never lets later steps claim to have run.
//!
//! ## What it refuses
//!
//! - A hook outside the eight non-retire hooks: `Handler_For` returns `None`
//!   and `Run` refuses it by name.
//! - A `Build::CLI::Run::Execute` failure: refused, naming the cause.
//! - An absent bundle or server tree on `package`: refused, naming the path.
//! - A non-zero `Rest server` exit or a `Rest/Tree` junction that is not closed
//!   after `compile`, `stage` or the web dispersion's `build`: refused, naming
//!   the cause.
//! - A store with diagnostics on `verify`: refused, naming the count and the
//!   first diagnostic's check and subject.
//! - A failed derived-table refresh on `verify`: refused, naming the step.
//! - An `Advance` fault: propagated with the steps folded so far.
//!
//! Schema index: `Export` declares the export runner's handler table and fold.

use std::{collections::HashMap, path::PathBuf};

/// The inputs one export handler reads: the profile, the knowledge store path,
/// the two pure rows the first two hooks digest, the Land root, the Rest
/// program, the profile environment, the loaded configuration and the build
/// arguments.
pub struct Context {
	pub Profile:String,

	pub Knowledge:PathBuf,

	pub Constraint:Store::Constraint::Type,

	pub Selection:Store::Selection::Type,

	pub Root:PathBuf,

	pub Rest:String,

	pub Environment:HashMap<String, String>,

	pub Config:crate::Configuration::Struct,

	pub BuildArgs:Vec<String>,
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

/// The `compile` hook: run `Rest server` with the profile environment, then
/// resolve the `Rest/Tree` junction against the store.
fn Compile(Context:&Context) -> Result<Outcome, String> {
	let Pairs:Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Code = crate::Runtime::Command::Stream::Fn(
		&Context.Rest,
		&["server"],
		&Context.Root.join("Element/Rest"),
		&Pairs,
	)
	.map_err(|Cause| format!("Rest server could not run: {Cause}"))?;

	if Code != 0 {
		return Err(format!("Rest server exited {Code}"));
	}

	let Variant = Context
		.Environment
		.get("Product")
		.map(|Value| Value.as_str())
		.unwrap_or("");

	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant };

	let One = Store::Junction::Fn(&Context.Knowledge, &Need)?;

	if One.State != Store::Junction::State::Closed {
		return Err(format!(
			"Rest/Tree not closed after compile: {}",
			One.Sentence()
		));
	}

	Ok(Outcome {
		Digest:One.Digest.unwrap_or_default(),

		Command:format!("{} server", Context.Rest),

		Gate:String::from("junction Rest/Tree closed"),

		Receipt:String::new(),
	})
}

/// The `stage` hook: resolve the `Rest/Tree` junction against the store.
fn Stage(Context:&Context) -> Result<Outcome, String> {
	let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant:"" };

	let One = Store::Junction::Fn(&Context.Knowledge, &Need)?;

	if One.State != Store::Junction::State::Closed {
		return Err(format!(
			"Rest/Tree not closed after stage: {}",
			One.Sentence()
		));
	}

	Ok(Outcome {
		Digest:One.Digest.unwrap_or_default(),

		Command:String::from("junction Rest/Tree"),

		Gate:String::from("Rest/Tree closed"),

		Receipt:String::new(),
	})
}

/// The `build` hook: run the legacy build through `Build::CLI::Run::Execute`
/// with the profile environment and the build arguments, and digest the build
/// over the profile and `NODE_ENV`.
///
/// The web dispersion (`web-browser`) has no Tauri build: its product is the
/// server tree `compile`/`stage` already produced, so the hook resolves the
/// `Rest/Tree` junction instead of calling `Execute`.
fn Build(Context:&Context) -> Result<Outcome, String> {
	if Context.Profile == "web-browser" {
		let Variant = Context
			.Environment
			.get("Product")
			.map(|Value| Value.as_str())
			.unwrap_or("");

		let Need = Store::Poll::Need { From:"Rest", Kind:"Tree", Variant };

		let One = Store::Junction::Fn(&Context.Knowledge, &Need)?;

		if One.State != Store::Junction::State::Closed {
			return Err(format!(
				"Rest/Tree not closed after compile: {}",
				One.Sentence()
			));
		}

		return Ok(Outcome {
			Digest:One.Digest.unwrap_or_default(),

			Command:String::from("Rest server (web dispersion)"),

			Gate:String::from("Rest/Tree closed"),

			Receipt:String::new(),
		});
	}

	crate::Build::CLI::Run::Execute(
		&Context.Profile,
		&Context.Config,
		&Context.Environment,
		&Context.BuildArgs,
	)
	.map_err(|Cause| Cause.to_string())?;

	let NodeEnv = Context
		.Environment
		.get("NODE_ENV")
		.map(|Value| Value.as_str())
		.unwrap_or("");

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!(
			"build|{}|{}",
			Context.Profile, NodeEnv
		)),

		Command:String::from("Execute"),

		Gate:String::from("build exit 0"),

		Receipt:String::new(),
	})
}

/// The `package` hook: digest the produced bundle - the server tree for the
/// `web-browser` profile, the Mountain app bundle otherwise - and refuse an
/// absent artefact by path.
fn Package(Context:&Context) -> Result<Outcome, String> {
	let Release = Context
		.Environment
		.get("NODE_ENV")
		.is_some_and(|Value| Value.as_str() == "production");

	let Path = match Context.Profile == "web-browser" {
		true => Context.Root.join("Element/Rest/Target/Microsoft/VSCode"),

		false => {
			let Tier = match Release {
				true => "release",

				false => "debug",
			};

			Context.Root.join(format!(
				"Element/Mountain/Target/{Tier}/bundle/macos/Mountain.app"
			))
		},
	};

	if !Path.exists() {
		return Err(format!("bundle absent: {}", Path.display()));
	}

	let Digest = Store::Publish::Digest(&Path)?;

	Ok(Outcome {
		Digest,

		Command:String::from("Publish::Digest"),

		Gate:String::from("bundle present"),

		Receipt:String::new(),
	})
}

/// Refresh the derived tables (`Cascade::Run`, `Keys::Collect`,
/// `Boundary::Derive` and write) when the knowledge store exists; `Ok(())`
/// when the store is current.
pub(crate) fn Refresh_Derived(Knowledge:&std::path::Path) -> Result<(), String> {
	match Knowledge.is_file() {
		true => {
			Store::Reducer::Run(Knowledge, "Cascade::Run")
				.map_err(|Cause| format!("verify cascade refresh: {Cause}"))?;

			Store::Reducer::Run(Knowledge, "Keys::Collect")
				.map_err(|Cause| format!("verify keys refresh: {Cause}"))?;

			let Boundaries = Store::Boundary::Derive(Knowledge)
				.map_err(|Cause| format!("verify boundary derive: {Cause}"))?;

			Store::Boundary::Write(Knowledge, &Boundaries)
				.map_err(|Cause| format!("verify boundary write: {Cause}"))?;

			Ok(())
		},

		false => Ok(()),
	}
}

/// Refresh the derived tables through `Refresh_Derived` and run the store
/// checks; `Ok(())` on no diagnostic, else the refusal naming the count and
/// the first diagnostic's check and subject.
pub(crate) fn Refresh_Store(Knowledge:&std::path::Path) -> Result<(), String> {
	Refresh_Derived(Knowledge)?;

	let Diagnostics = match Knowledge.is_file() {
		true => Store::Check::Run(Knowledge)?,

		false => Vec::new(),
	};

	match Diagnostics.first() {
		Some(First) => {
			return Err(format!(
				"{} diagnostic(s) on the store: {} at {}",
				Diagnostics.len(),
				First.Check,
				First.Subject
			));
		},

		None => {},
	}

	Ok(())
}

/// The `verify` hook: refresh the derived tables and run the store checks
/// through `Refresh_Store`, reporting the zero-diagnostic outcome.
fn Verify(Context:&Context) -> Result<Outcome, String> {
	Refresh_Store(&Context.Knowledge)?;

	Ok(Outcome {
		Digest:Store::Model::Digest_Of("checks=0"),

		Command:String::from("Store::Check::Run"),

		Gate:String::from("0 diagnostics"),

		Receipt:String::new(),
	})
}

/// The `settle` hook: digest the settle over the profile and name its command
/// and gate.
fn Settle(Context:&Context) -> Result<Outcome, String> {
	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!("settle|{}", Context.Profile)),

		Command:String::from("Export::Settle"),

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

		Receipt:String::new(),
	})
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

/// Fold the export plan through `Store::Procedure::Advance`: one handler call per
/// step in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`. Returns the
/// steps folded so far and the first refusal, or `Ok(())` when every step ran.
pub fn Run(
	Plan:&[Store::Step::Type],

	Context:&Context,
) -> (Vec<Store::Step::Type>, Result<(), String>) {
	let mut Steps:Vec<Store::Step::Type> = Plan.to_vec();

	for Step in Plan {
		let Hook = Step.Id.rsplit('/').next().unwrap_or("");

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

				return (Steps, Err(format!("unknown export hook: {Hook}")));
			},
		}
	}

	(Steps, Ok(()))
}
