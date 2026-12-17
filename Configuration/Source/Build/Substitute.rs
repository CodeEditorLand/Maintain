//! # Build::Substitute: the substitution procedure's functional driver
//!
//! ## What this is
//!
//! `Context`, `Outcome`, `Handler`, `Handler_For` and `Run`: the handler table
//! mapping each substitution hook (`Procedure/Substitute`) to
//! `fn(&Context) -> Result<Outcome, String>` and the fold that walks the plan
//! through `Store::Procedure::Advance`; plus `Cli`, the `Maintain Substitute
//! --Service <Id@Module> [--DryRun]` entry point.
//!
//! The hooks: `resolve` digests the service row with its boundary holes and
//! consumer mix; `verify` refreshes the derived tables and runs the store
//! checks through `Build::Export::Refresh_Store`; `settle` digests the settle
//! over the service key; `contract`, `lower` and `wire` are refused by name
//! until their effects (derive the trait + wire types from the boundary
//! schemas, generate the provider, register it on the channel/proxy) are
//! wired.
//!
//! ## Why it exists
//!
//! The substitution procedure has a port (`Procedure/Substitute`); its steps,
//! plan, transitions and receipt come from the same `Store::Procedure`
//! machinery as export and infer. This driver is the other half: one fold
//! per service, recording what resolved, what is still refused and why.
//!
//! ## What it refuses
//!
//! - A hook outside the six non-retire hooks: `Handler_For` returns `None`
//!   and `Run` refuses it by name.
//! - A service key that is not declared in the store: refused, naming the
//!   key.
//! - `contract`, `lower`, `wire` before their effects are wired: refused by
//!   name, naming the effect.
//! - A store with a diagnostic on `verify`: refused through `Refresh_Store`,
//!   naming the count and the first diagnostic.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// One substitution hook handler: a pure function of the run context.
pub type Handler = fn(&Context) -> Result<Outcome, String>;

/// What one substitution hook is handed.
pub struct Context {
	/// The service row key (`Id@Module`).
	pub Service: String,

	/// The service symbol the referrers name.
	pub Symbol: String,

	/// The declaring module.
	pub Module: String,

	/// Where the service runs: node, browser, both or unknown.
	pub Side: String,

	/// How many modules reference the symbol.
	pub Dependents: usize,

	/// The boundary holes of the service.
	pub Holes: usize,

	/// Consumer counts by context (node, browser/common, ...).
	pub Consumers: BTreeMap<String, usize>,

	/// The knowledge store path.
	pub Knowledge: PathBuf,

	/// The Land root.
	pub Root: PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest: String,

	/// The profile environment pairs passed to child processes.
	pub Environment: Vec<(String, String)>,
}

/// What one substitution hook produced.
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

/// The `resolve` hook: digest the service row with its boundary holes and
/// consumer mix.
fn Resolve(Context:&Context) -> Result<Outcome, String> {
	let Total:usize = Context.Consumers.values().sum();

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!(
			"resolve|{}|{}|{}|{}",
			Context.Service, Context.Side, Context.Holes, Total
		)),

		Command:String::from("Store::Service::Read"),

		Gate:String::from("service declared"),

		Receipt:String::new(),
	})
}

/// The `contract` hook: refused until the trait + wire types are derived from
/// the boundary schemas.
fn Contract(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from(
		"contract effect is not wired yet: derive the trait and wire types \
		 from the boundary schemas",
	))
}

/// The `lower` hook: refused until the provider is generated from the
/// contract.
fn Lower(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from(
		"lower effect is not wired yet: generate the provider from the contract",
	))
}

/// The `wire` hook: refused until the provider is registered on the channel
/// or proxy the workbench calls.
fn Wire(_Context:&Context) -> Result<Outcome, String> {
	Err(String::from(
		"wire effect is not wired yet: register the provider on the \
		 channel/proxy",
	))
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

/// The `settle` hook: digest the settle over the service key.
fn Settle(Context:&Context) -> Result<Outcome, String> {
	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&format!("settle|{}", Context.Service)),

		Command:String::from("Substitute::Settle"),

		Gate:String::from("Every_Settled_Step_Has_A_Receipt"),

		Receipt:String::new(),
	})
}

/// Resolve one substitution hook to its handler, or `None` when the hook is
/// not one of the six non-retire hooks the runner wires.
pub fn Handler_For(Hook:&str) -> Option<Handler> {
	match Hook {
		"resolve" => Some(Resolve as Handler),

		"contract" => Some(Contract as Handler),

		"lower" => Some(Lower as Handler),

		"wire" => Some(Wire as Handler),

		"verify" => Some(Verify as Handler),

		"settle" => Some(Settle as Handler),

		_ => None,
	}
}

/// Fold the substitution plan through `Store::Procedure::Advance`: one
/// handler call per step in order, `Ran` on `Ok`, `Refused` plus a stop on
/// `Err`. Returns the steps folded so far and the first refusal, or `Ok(())`
/// when every step ran.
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

				return (Steps, Err(format!("unknown substitute hook: {Hook}")));
			},
		}
	}

	(Steps, Ok(()))
}

/// The `Maintain Substitute --Service <Id@Module> [--DryRun]` entry point:
/// derive the substitution plan from the `Procedure/Substitute` port, print
/// it on a dry run, or resolve the service from the store, fold the plan,
/// persist the `Step` rows, settle, derive and write the receipt, append the
/// reduction and refresh the keys.
pub fn Cli(
	Service:&str,

	DryRun:bool,
) -> crate::Runtime::Error::Result::Type<()> {
	let Root = crate::Runtime::Root::Resolve::Fn()?;

	let Knowledge = Root.join("Target/Knowledge.redb");

	let Profile = String::from("Substitute");

	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Substitute")
		.ok_or_else(|| {
			crate::Runtime::Error::Enum::Refused(String::from(
				"substitute plan refused: port `Procedure/Substitute` is not \
				 declared",
			))
		})?;

	let Plan = Store::Procedure::Plan(&Port, &Profile, Service)
		.map_err(crate::Runtime::Error::Enum::Refused)?;

	if DryRun {
		println!("substitute plan {}", Store::Procedure::Plan_Digest(&Plan));

		for (Index, Step) in Plan.iter().enumerate() {
			println!(
				"substitute step {}/{} {} digest={}",
				Index + 1,
				Plan.len(),
				Step.Id,
				&Step.Digest[..12]
			);
		}

		println!("Dry run complete. No changes made.");

		return Ok(());
	}

	let Services = Store::Service::Read(&Knowledge).map_err(|Cause| {
		crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: services unreadable: {Cause}"
		))
	})?;

	let Some(Row) = Services
		.into_iter()
		.find(|Each| format!("{}@{}", Each.Id, Each.Module) == Service)
	else {
		return Err(crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: service is not declared in the store"
		)));
	};

	let Boundaries = Store::Boundary::Read(&Knowledge).map_err(|Cause| {
		crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: boundaries unreadable: {Cause}"
		))
	})?;

	let Holes = Boundaries
		.iter()
		.find(|Each| Each.Service == Service)
		.map(|Each| Each.Holes)
		.unwrap_or(0);

	let Consumers = Store::Consumer::Read(&Knowledge).map_err(|Cause| {
		crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: consumers unreadable: {Cause}"
		))
	})?;

	let mut Mix:BTreeMap<String, usize> = BTreeMap::new();

	for One in Consumers.iter().filter(|Each| Each.Service == Service) {
		*Mix.entry(One.Context.clone()).or_default() += 1;
	}

	let Context = Context {
		Service:String::from(Service),

		Symbol:Row.Symbol,

		Module:Row.Module,

		Side:Row.Side,

		Dependents:Row.Dependents,

		Holes,

		Consumers:Mix,

		Knowledge:Knowledge.clone(),

		Root:Root.clone(),

		Rest: ::Build::Binary::Fn("Rest", &Root, false),

		Environment:Vec::new(),
	};

	let (Steps, Outcome) = Run(&Plan, &Context);

	if Knowledge.is_file() {
		Store::Step::Write(&Knowledge, &Steps).map_err(|Cause| {
			crate::Runtime::Error::Enum::Refused(format!(
				"substitute steps for {Service}: {Cause}"
			))
		})?;

		crate::Build::Export::Refresh_Derived(&Knowledge).map_err(|Cause| {
			crate::Runtime::Error::Enum::Refused(format!(
				"substitute derived refresh for {Service}: {Cause}"
			))
		})?;
	}

	match Outcome {
		Ok(()) => {
			let Receipt_Id = format!(
				"substitute-{}",
				&Store::Procedure::Plan_Digest(&Steps)[..12]
			);

			let Settled =
				Store::Procedure::Settle(&Steps, &Receipt_Id).map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"substitute settle for {Service}: {Cause}"
						))
					},
				)?;

			let Receipt = Store::Procedure::Receipt(&Settled).map_err(
				|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"substitute receipt for {Service}: {Cause}"
					))
				},
			)?;

			if Knowledge.is_file() {
				Store::Step::Write(&Knowledge, &Settled).map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"substitute settled steps for {Service}: {Cause}"
						))
					},
				)?;

				Store::Receipt::Write(&Knowledge, &[Receipt.clone()])
					.map_err(|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"substitute receipt write for {Service}: {Cause}"
						))
					})?;

				Store::Reduction::Append(
					&Knowledge,
					"Procedure/Substitute",
					&Receipt.Output,
					&[],
				)
				.map_err(|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"substitute reduction for {Service}: {Cause}"
					))
				})?;

				Store::Reducer::Run(&Knowledge, "Keys::Collect").map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"substitute keys refresh for {Service}: {Cause}"
						))
					},
				)?;
			}

			println!("substitute settled {Receipt_Id}");

			Ok(())
		},

		Err(Cause) => Err(crate::Runtime::Error::Enum::Refused(format!(
			"substitute {Service}: {Cause}"
		))),
	}
}
