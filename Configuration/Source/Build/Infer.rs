//! # Build::Infer: the inference procedure's functional driver
//!
//! ## What this is
//!
//! `Context`, `Outcome`, `Handler`, `Handler_For` and `Run`: the handler table
//! mapping each inference hook (`Procedure/Infer`) to
//! `fn(&Context) -> Result<Outcome, String>` and the fold that walks the plan
//! through `Store::Procedure::Advance`; plus `Cli`, the `Maintain Infer`
//! entry point (`--DryRun` prints the plan and changes nothing).
//!
//! The hooks: `scan` checks the pinned upstream root exists and digests the
//! scan input; `parse` runs `Rest facts` (one OXC walk over the pinned source
//! writing the fact tables) and refuses a non-zero exit; `extract` digests the
//! refreshed key space; `project` runs `Rest model` (re-emits the Element's
//! projections from the store); `verify` refreshes the derived tables and runs
//! the store checks through `Build::Export::Refresh_Store`; `settle` digests
//! the settle over the profile and names its gate; `lower` reads the lowered
//! behavioural IR - the `Editor` plan row (`Land.BehaviouralIR/0`) in the
//! store - and digests it, refusing by name when the row is absent (the plan's
//! producer is not wired yet).
//!
//! ## Why it exists
//!
//! The inference procedure has a port (`Procedure/Infer`); its steps, plan,
//! transitions and receipt come from the same `Store::Procedure` machinery as
//! export. This driver is the other half: `Handler_For` resolves each hook to
//! its function, and `Run` folds the plan in order, recording one outcome per
//! step and stopping on the first refusal.
//!
//! ## What it refuses
//!
//! - A hook outside the seven non-retire hooks: `Handler_For` returns `None`
//!   and `Run` refuses it by name.
//! - `lower` when the `Editor` plan row is absent: refused by name, naming the
//!   missing plan.
//! - An absent upstream root on `scan`: refused, naming the path.
//! - A non-zero `Rest facts` or `Rest model` exit on `parse` or `project`:
//!   refused, naming the command and the exit code.
//! - An absent store on `extract`: refused, naming the path.
//! - A store with a diagnostic on `verify`: refused through `Refresh_Store`,
//!   naming the count and the first diagnostic.

use std::path::PathBuf;

/// One inference hook handler: a pure function of the run context.
pub type Handler = fn(&Context) -> Result<Outcome, String>;

/// What one inference hook is handed.
pub struct Context {
	/// The profile name the plan was derived for.
	pub Profile: String,

	/// The knowledge store path.
	pub Knowledge: PathBuf,

	/// The Land root.
	pub Root: PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest: String,

	/// The profile environment pairs passed to child processes.
	pub Environment: Vec<(String, String)>,
}

/// What one inference hook produced.
pub struct Outcome {
	/// The digest of what the hook produced.
	pub Digest: String,

	/// The command that produced it.
	pub Command: String,

	/// The gate that judged it.
	pub Gate: String,

	/// The receipt id, empty until settle.
	pub Receipt: String,
}

/// The `scan` hook: the pinned upstream root must exist; digest the scan
/// input over the profile and the upstream address.
fn Scan(Context:&Context) -> Result<Outcome, String> {
	let Upstream = Context.Root.join("Dependency/Microsoft/Dependency/Editor");

	if !Upstream.is_dir() {
		return Err(format!("upstream absent: {}", Upstream.display()));
	}

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!(
			"scan|{}|Dependency/Microsoft/Dependency/Editor",
			Context.Profile
		)),

		Command:String::from("Rest facts scan"),

		Gate:String::from("upstream present"),

		Receipt:String::new(),
	})
}

/// Run one child command in the Rest directory with the profile environment,
/// refusing a non-zero exit by name.
fn Run_Rest(Context:&Context, Args:&[&str]) -> Result<(), String> {
	let Directory = Context.Root.join("Element/Rest");

	let Pairs:Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Command = format!("Rest {}", Args.join(" "));

	let Code = crate::Runtime::Command::Stream::Fn(
		&Context.Rest,
		Args,
		&Directory,
		&Pairs,
	)
	.map_err(|Cause| format!("{Command} could not run: {Cause}"))?;

	match Code == 0 {
		true => Ok(()),

		false => Err(format!(
			"`{Command}` exited {Code}: the inference step did not complete"
		)),
	}
}

/// The `parse` hook: run `Rest facts` (one OXC walk over the pinned source
/// writing the fact tables), then digest the pass over the profile.
fn Parse(Context:&Context) -> Result<Outcome, String> {
	Run_Rest(Context, &["facts"])?;

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!(
			"parse|{}|Rest facts",
			Context.Profile
		)),

		Command:String::from("Rest facts"),

		Gate:String::from("Rest facts exited 0"),

		Receipt:String::new(),
	})
}

/// The `extract` hook: digest the refreshed key space of the fact tables.
fn Extract(Context:&Context) -> Result<Outcome, String> {
	if !Context.Knowledge.is_file() {
		return Err(format!("store absent: {}", Context.Knowledge.display()));
	}

	let Keys = Store::Keys::Collect(&Context.Knowledge)?;

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!(
			"extract|{}|{}",
			Context.Profile,
			Keys.len()
		)),

		Command:String::from("Store::Keys::Collect"),

		Gate:String::from("fact tables readable"),

		Receipt:String::new(),
	})
}

/// The `lower` hook: the lowered behavioural IR is the `Editor` plan row
/// (`Land.BehaviouralIR/0`) in the store; refuse when it is absent and digest
/// it when present.
fn Lower(Context:&Context) -> Result<Outcome, String> {
	if !Context.Knowledge.is_file() {
		return Err(format!("store absent: {}", Context.Knowledge.display()));
	}

	let Plans = Store::Plan::Read(&Context.Knowledge)?;

	let Some(Plan) = Plans.iter().find(|Each| Each.Id == "Editor") else {
		return Err(String::from(
			"plan `Editor` is absent from the store: no producer of the \
			 behavioural IR is wired",
		));
	};

	Ok(Outcome {
		Digest:Plan.Digest.clone(),

		Command:String::from("Store::Plan::Read"),

		Gate:String::from("plan Editor present"),

		Receipt:String::new(),
	})
}

/// The `project` hook: run `Rest model` (re-emit the Element's projections
/// from the store), then digest the pass over the profile.
fn Project(Context:&Context) -> Result<Outcome, String> {
	Run_Rest(Context, &["model"])?;

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!(
			"project|{}|Rest model",
			Context.Profile
		)),

		Command:String::from("Rest model"),

		Gate:String::from("Rest model exited 0"),

		Receipt:String::new(),
	})
}

/// The `verify` hook: refresh the derived tables and run the store checks.
fn Verify(Context:&Context) -> Result<Outcome, String> {
	crate::Build::Export::Refresh_Store(&Context.Knowledge)?;

	Ok(Outcome {
		Digest:Store::Model::Digest_Of("checks=0"),

		Command:String::from("Store::Check::Run"),

		Gate:String::from("0 diagnostics"),

		Receipt:String::new(),
	})
}

/// The `settle` hook: digest the settle over the profile and name its gate.
fn Settle(Context:&Context) -> Result<Outcome, String> {
	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!("settle|{}", Context.Profile)),

		Command:String::from("Infer::Settle"),

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

		Receipt:String::new(),
	})
}

/// Resolve one inference hook to its handler, or `None` when the hook is not
/// one of the seven non-retire hooks the runner wires.
pub fn Handler_For(Hook:&str) -> Option<Handler> {
	match Hook {
		"scan" => Some(Scan as Handler),

		"parse" => Some(Parse as Handler),

		"extract" => Some(Extract as Handler),

		"lower" => Some(Lower as Handler),

		"project" => Some(Project as Handler),

		"verify" => Some(Verify as Handler),

		"settle" => Some(Settle as Handler),

		_ => None,
	}
}

/// Fold the inference plan through `Store::Procedure::Advance`: one handler
/// call per step in order, `Ran` on `Ok`, `Refused` plus a stop on `Err`.
/// Returns the steps folded so far and the first refusal, or `Ok(())` when
/// every step ran.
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

				return (Steps, Err(format!("unknown infer hook: {Hook}")));
			},
		}
	}

	(Steps, Ok(()))
}

/// The `Maintain Infer [--DryRun]` entry point: derive the inference plan from
/// the `Procedure/Infer` port, print it on a dry run, or fold it through the
/// runner, persist the `Step` rows, settle, derive and write the receipt,
/// append the reduction and refresh the keys.
pub fn Cli(DryRun:bool) -> crate::Runtime::Error::Result::Type<()> {
	let Root = crate::Runtime::Root::Resolve::Fn()?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Profile = String::from("Infer");

	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Infer")
		.ok_or_else(|| {
			crate::Runtime::Error::Enum::Refused(String::from(
				"infer plan refused: port `Procedure/Infer` is not declared",
			))
		})?;

	let Input = String::from("working-tree");

	let Plan = Store::Procedure::Plan(&Port, &Profile, &Input)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	if DryRun {
		println!("infer plan {}", Store::Procedure::Plan_Digest(&Plan));

		for (Index, Step) in Plan.iter().enumerate() {
			println!(
				"infer step {}/{} {} digest={}",
				Index + 1,
				Plan.len(),
				Step.Id,
				&Step.Digest[..12]
			);
		}

		println!("Dry run complete. No changes made.");

		return Ok(());
	}

	let Context = Context {
		Profile:Profile.clone(),

		Knowledge:Knowledge.clone(),

		Root:Root.clone(),

		Rest: ::Build::Binary::Fn("Rest", &Root, false),

		Environment:Vec::new(),
	};

	let (Steps, Outcome) = Run(&Plan, &Context);

	if Knowledge.is_file() {
		Store::Step::Write(&Knowledge, &Steps).map_err(|Cause| {
			crate::Runtime::Error::Enum::Refused(format!(
				"infer steps for profile {Profile}: {Cause}"
			))
		})?;

		// A refused fold leaves the rows behind too, so the derived tables and
		// keys must be current before the run returns.
		crate::Build::Export::Refresh_Derived(&Knowledge).map_err(|Cause| {
			crate::Runtime::Error::Enum::Refused(format!(
				"infer derived refresh for profile {Profile}: {Cause}"
			))
		})?;
	}

	match Outcome {
		Ok(()) => {
			let Receipt_Id = format!(
				"infer-{}",
				&Store::Procedure::Plan_Digest(&Steps)[..12]
			);

			let Settled =
				Store::Procedure::Settle(&Steps, &Receipt_Id).map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"infer settle for profile {Profile}: {Cause}"
						))
					},
				)?;

			let Receipt = Store::Procedure::Receipt(&Settled).map_err(
				|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"infer receipt for profile {Profile}: {Cause}"
					))
				},
			)?;

			if Knowledge.is_file() {
				Store::Step::Write(&Knowledge, &Settled).map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"infer settled steps for profile {Profile}: \
							 {Cause}"
						))
					},
				)?;

				Store::Receipt::Write(&Knowledge, &[Receipt.clone()])
					.map_err(|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"infer receipt write for profile {Profile}: \
							 {Cause}"
						))
					})?;

				Store::Reduction::Append(
					&Knowledge,
					"Procedure/Infer",
					&Receipt.Output,
					&[],
				)
				.map_err(|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"infer reduction for profile {Profile}: {Cause}"
					))
				})?;

				Store::Reducer::Run(&Knowledge, "Keys::Collect").map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"infer keys refresh for profile {Profile}: \
							 {Cause}"
						))
					},
				)?;
			}

			println!("infer settled {Receipt_Id}");

			Ok(())
		},

		Err(Cause) => Err(crate::Runtime::Error::Enum::Refused(format!(
			"infer {Profile}: {Cause}"
		))),
	}
}
