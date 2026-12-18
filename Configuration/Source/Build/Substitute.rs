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
//! consumer mix; `contract` renders the pilot contract (the lowered `Editor`
//! plan types as Rust structs + operation comments) into
//! `Target/Substitute/Contract.rs`; `lower` renders the provider skeleton
//! (`impl` per struct with a `todo!()` method per operation, and a
//! `<Trait>Provider` struct with `impl <Trait> for <Trait>Provider` per trait
//! contract) into `Target/Substitute/Provider.rs`; `wire` finds the channels
//! that reach the service through `Channel::Reach` and renders the wiring note
//! into `Target/Substitute/Wire.rs`, or - when no channel reaches a
//! node-declared service that has node consumers - renders the in-process
//! wiring note (refusing when neither holds); `verify` refreshes the derived
//! tables and runs the store checks through `Build::Export::Refresh_Store`;
//! `settle` digests the settle over the service key.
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
//! - A hook outside the six non-retire hooks: `Handler_For` returns `None` and
//!   `Run` refuses it by name.
//! - A service key that is not declared in the store: refused, naming the key.
//! - `contract`, `lower`, `wire` before their effects are wired: refused by
//!   name, naming the effect.
//! - A store with a diagnostic on `verify`: refused through `Refresh_Store`,
//!   naming the count and the first diagnostic.

use std::{collections::BTreeMap, path::PathBuf};

/// One substitution hook handler: a pure function of the run context.
pub type Handler = fn(&Context) -> Result<Outcome, String>;

/// What one substitution hook is handed.
pub struct Context {
	/// The service row key (`Id@Module`).
	pub Service:String,

	/// The service symbol the referrers name.
	pub Symbol:String,

	/// The declaring module.
	pub Module:String,

	/// Where the service runs: node, browser, both or unknown.
	pub Side:String,

	/// How many modules reference the symbol.
	pub Dependents:usize,

	/// The boundary holes of the service.
	pub Holes:usize,

	/// Consumer counts by context (node, browser/common, ...).
	pub Consumers:BTreeMap<String, usize>,

	/// The knowledge store path.
	pub Knowledge:PathBuf,

	/// The Land root.
	pub Root:PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest:String,

	/// The profile environment pairs passed to child processes.
	pub Environment:Vec<(String, String)>,
}

/// What one substitution hook produced.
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

/// Map a lowered field type name to its Rust type.
fn Rust_Type(Name:&str) -> String {
	match Name {
		"U32" => String::from("u32"),

		"U64" => String::from("u64"),

		"I32" => String::from("i32"),

		"Bool" => String::from("bool"),

		"String" => String::from("String"),

		Other => Other.to_string(),
	}
}

/// Make a member name usable as a Rust identifier: drop a leading `*`, keep
/// ASCII alphanumerics and `_`, map anything else to `_`.
fn Ident(Name:&str) -> String {
	let Trimmed = Name.trim_start_matches('*');

	let Clean:String = Trimmed
		.chars()
		.map(|Each| {
			match Each.is_ascii_alphanumeric() || Each == '_' {
				true => Each,

				false => '_',
			}
		})
		.collect();

	match Clean.is_empty() {
		true => String::from("member"),

		false => Clean,
	}
}

/// Write the contract text to `Target/Substitute/Contract.rs`.
fn Write_Contract(Context:&Context, Text:&str) -> Result<(), String> {
	let At = Context.Root.join("Target/Substitute/Contract.rs");

	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"contract refused: cannot create `{}`: {Cause}",
					Parent.display()
				)
			})?;
		},

		None => {},
	}

	std::fs::write(&At, Text).map_err(|Cause| {
		format!("contract refused: cannot write `{}`: {Cause}", At.display())
	})
}

/// Modifier words that the member extractor may record as a member's name.
const Modifiers:&[&str] = &[
	"async",
	"static",
	"get",
	"set",
	"public",
	"private",
	"protected",
	"readonly",
	"declare",
	"abstract",
	"override",
];

/// The member's real name: when the extractor recorded a modifier word
/// (`async`, `get`, ...) as the name, the name is the next identifier in the
/// signature.
fn Member_Name(Member:&Store::Schema::Member) -> String {
	let Name = Member.Name.trim();

	if !Modifiers.contains(&Name) {
		return Name.to_string();
	}

	let mut Rest = Member.Signature.trim();

	loop {
		let mut Changed = false;

		for Word in Modifiers {
			match Rest.strip_prefix(Word) {
				Some(Tail) => {
					if Tail.starts_with(' ') || Tail.starts_with('\t') {
						Rest = Tail.trim_start();

						Changed = true;
					}
				},

				None => {},
			}
		}

		if !Changed {
			break;
		}
	}

	let End = Rest
		.find(|Each:char| {
			!(Each.is_ascii_alphanumeric() || Each == '_' || Each == '$')
		})
		.unwrap_or(Rest.len());

	let Found = &Rest[..End];

	match Found.is_empty() {
		true => Name.to_string(),

		false => Found.to_string(),
	}
}

/// Whether a schema member belongs on the public service contract: private,
/// protected and `declare` members and constructors are left out.
fn Visible(Member:&Store::Schema::Member) -> bool {
	let Signature = Member.Signature.trim_start();

	if Signature.starts_with("private ")
		|| Signature.starts_with("protected ")
		|| Signature.starts_with("declare ")
	{
		return false;
	}

	!matches!(
		Member.Name.as_str(),
		"private" | "protected" | "declare" | "constructor"
	)
}

/// The `contract` hook: render the contract into
/// `Target/Substitute/Contract.rs` - from the service's boundary schemas
/// (each schema as a `pub trait` with one `fn` per unique method and comments
/// for properties and other members), or, when the boundary carries no schema
/// rows, the `Editor` plan pilot (lowered types as Rust structs plus
/// operation comments).
fn Contract(Context:&Context) -> Result<Outcome, String> {
	let Boundaries = M!(Store::Boundary::Read(&Context.Knowledge) |> Default);

	let Schema_Ids:Vec<String> = M!(Boundaries
		.iter()
		.find(|Each| Each.Service == Context.Service)
		.map(|Each| Each.Schemas.clone())
		|> Default);

	let All_Schemas = M!(Store::Schema::Read(&Context.Knowledge) |> Default);

	let Own:Vec<&Store::Schema::Type> = All_Schemas
		.iter()
		.filter(|Each| Schema_Ids.iter().any(|Id| Id == &Each.Id))
		.collect();

	if !Own.is_empty() {
		let Members_Count:usize =
			Own.iter().map(|Each| Each.Members.len()).sum();

		let mut Out = format!(
			"// generated by Maintain Substitute contract for {}\n// from \
			 boundary schemas: {} schema(s), {Members_Count} member(s)\n\n",
			Context.Service,
			Own.len()
		);

		for Each in &Own {
			Out.push_str(&format!("pub trait {} {{\n", Each.Name));

			let mut Seen:Vec<String> = Vec::new();

			for Member in &Each.Members {
				if !Visible(Member) {
					continue;
				}

				let Name = Member_Name(Member);

				match Member.Kind.as_str() {
					"method" | "construct" | "call" | "index" => {
						if Seen.contains(&Name) {
							continue;
						}

						Seen.push(Name.clone());

						Out.push_str(&format!(
							"	fn {}(&self); // {}\n",
							Ident(&Name),
							Member
								.Signature
								.chars()
								.take(80)
								.collect::<String>()
						));
					},

					"property" => {
						if Seen.contains(&Name) {
							continue;
						}

						Seen.push(Name.clone());

						Out.push_str(&format!(
							"	// property {}: {}\n",
							Name,
							Member
								.Signature
								.chars()
								.take(80)
								.collect::<String>()
						));
					},

					Other => {
						Out.push_str(&format!("	// {Other} {}\n", Member.Name));
					},
				}
			}

			Out.push_str("}\n\n");
		}

		Write_Contract(Context, &Out)?;

		return Ok(Outcome {
			Digest:Store::Model::Digest_Of(&Out),

			Command:String::from("Schema::Members"),

			Gate:String::from("boundary schemas present"),

			Receipt:String::new(),
		});
	}

	let Plans = Store::Plan::Read(&Context.Knowledge)
		.map_err(|Cause| format!("contract refused: {Cause}"))?;

	let Plan =
		M!(Let_Some(Plans.iter().find(|Each| Each.Id == "Editor"), Plan, {
			return Err(String::from(
				"contract refused: plan `Editor` is absent from the store",
			));
		}));

	let Value:serde_json::Value = serde_json::from_str(&Plan.Text)
		.map_err(|Cause| format!("contract refused: plan text: {Cause}"))?;

	let Types = M!(Value
		.pointer("/Module/Type")
		.and_then(|Each| Each.as_array())
		.cloned()
		|> Default);

	if Types.is_empty() {
		return Err(String::from(
			"contract refused: plan `Editor` carries no Module.Type",
		));
	}

	let Schemas = Schema_Ids.len();

	let mut Out = format!(
		"// generated by Maintain Substitute contract for {}\n// from plan \
		 Editor\n// boundary schemas: {Schemas}\n\n",
		Context.Service
	);

	for One in &Types {
		let Name = One.get("Name").and_then(|Each| Each.as_str()).unwrap_or("");

		Out.push_str(&format!("pub struct {Name} {{\n"));

		for Field in M!(One
			.get("Field")
			.and_then(|Each| Each.as_array())
			.cloned()
			|> Default)
		{
			let Field_Name =
				Field.get("Name").and_then(|Each| Each.as_str()).unwrap_or("");

			let Field_Type = Field
				.get("Type")
				.and_then(|Each| Each.as_str())
				.unwrap_or("String");

			Out.push_str(&format!(
				"	pub {Field_Name}: {},\n",
				Rust_Type(Field_Type)
			));
		}

		Out.push_str("}\n");

		for Operation in M!(One
			.get("Operation")
			.and_then(|Each| Each.as_array())
			.cloned()
			|> Default)
		{
			let Operation_Name = Operation
				.get("Name")
				.and_then(|Each| Each.as_str())
				.unwrap_or("");

			Out.push_str(&format!("// operation {Name}::{Operation_Name}\n"));
		}

		Out.push('\n');
	}

	Write_Contract(Context, &Out)?;

	Ok(Outcome {
		Digest:Store::Model::Digest_Of(&Out),

		Command:String::from("Contract::Derive"),

		Gate:String::from("plan Editor present"),

		Receipt:String::new(),
	})
}

/// The `lower` hook: render the provider skeleton from the contract file
/// (`Target/Substitute/Contract.rs`) into `Target/Substitute/Provider.rs` -
/// one `impl` per contract struct with a `todo!()` method per operation - and
/// digest it.
fn Lower(Context:&Context) -> Result<Outcome, String> {
	let Contract = Context.Root.join("Target/Substitute/Contract.rs");

	let Text = std::fs::read_to_string(&Contract).map_err(|Cause| {
		format!(
			"lower refused: contract file is absent: {}: {Cause}",
			Contract.display()
		)
	})?;

	let mut Types:Vec<String> = Vec::new();

	let mut Traits:Vec<(String, Vec<String>)> = Vec::new();

	let mut Operations:Vec<(String, String)> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.strip_prefix("pub struct ") {
			Some(Rest) => {
				let Name = Rest
					.split(|Each:char| Each == ' ' || Each == '{')
					.next()
					.unwrap_or("")
					.trim();

				if !Name.is_empty() && !Types.iter().any(|Each| Each == Name) {
					Types.push(Name.to_string());
				}
			},

			None => {},
		}

		match Trimmed.strip_prefix("pub trait ") {
			Some(Rest) => {
				let Name = Rest
					.split(|Each:char| Each == ' ' || Each == '{')
					.next()
					.unwrap_or("")
					.trim();

				if !Name.is_empty() {
					Traits.push((Name.to_string(), Vec::new()));
				}
			},

			None => {},
		}

		match Trimmed.strip_prefix("fn ") {
			Some(Rest) => {
				match Rest.split_once('(') {
					Some((Method, _)) => {
						let Method = Method.trim();

						match Traits.last_mut() {
							Some(Last) => {
								if !Method.is_empty()
									&& !Last.1.iter().any(|Each| Each == Method)
								{
									Last.1.push(Method.to_string());
								}
							},

							None => {},
						}
					},

					None => {},
				}
			},

			None => {},
		}

		match Trimmed.strip_prefix("// operation ") {
			Some(Rest) => {
				match Rest.split_once("::") {
					Some((Type_Name, Operation)) => {
						let Pair =
							(Type_Name.to_string(), Operation.to_string());

						if !Operations.contains(&Pair) {
							Operations.push(Pair);
						}
					},

					None => {},
				}
			},

			None => {},
		}
	}

	if Types.is_empty() && Traits.is_empty() {
		return Err(String::from(
			"lower refused: contract carries no pub struct or pub trait",
		));
	}

	let mut Out = String::from(
		"// generated by Maintain Substitute lower from contract\n\n",
	);

	for Name in &Types {
		Out.push_str(&format!("impl {Name} {{\n"));

		for (Type_Name, Operation) in &Operations {
			if Type_Name != Name {
				continue;
			}

			Out.push_str(&format!(
				"	pub fn {Operation}(&self) {{ todo!(\"{Name}::{Operation}\") \
				 }}\n"
			));
		}

		Out.push_str("}\n\n");
	}

	for (Name, Methods) in &Traits {
		Out.push_str(&format!("pub struct {Name}Provider;\n\n"));

		Out.push_str(&format!("impl {Name} for {Name}Provider {{\n"));

		for Method in Methods {
			Out.push_str(&format!(
				"	fn {Method}(&self) {{ todo!(\"{Name}::{Method}\") }}\n"
			));
		}

		Out.push_str("}\n\n");
	}

	let At = Context.Root.join("Target/Substitute/Provider.rs");

	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"lower refused: cannot create `{}`: {Cause}",
					Parent.display()
				)
			})?;
		},

		None => {},
	}

	std::fs::write(&At, &Out).map_err(|Cause| {
		format!("lower refused: cannot write `{}`: {Cause}", At.display())
	})?;

	let Digest = Store::Model::Digest_Of(&Out);

	Ok(Outcome {
		Digest,

		Command:String::from("Lower::Provider"),

		Gate:String::from("contract present"),

		Receipt:String::new(),
	})
}

/// The `wire` hook: find the channels that reach the service through
/// `Channel::Reach`; refuse when none does, else render the wiring note into
/// `Target/Substitute/Wire.rs` and digest it.
fn Wire(Context:&Context) -> Result<Outcome, String> {
	let Channels =
		Store::Channel::Read(&Context.Knowledge).map_err(|Cause| {
			format!("wire refused: channels unreadable: {Cause}")
		})?;

	let Services =
		Store::Service::Read(&Context.Knowledge).map_err(|Cause| {
			format!("wire refused: services unreadable: {Cause}")
		})?;

	let Reached:Vec<String> = Store::Channel::Reach(&Channels, &Services)
		.into_iter()
		.filter(|(_, Service)| Service == &Context.Service)
		.map(|(Channel, _)| Channel)
		.collect();

	let Out = match Reached.is_empty() {
		false => {
			let mut Text = format!(
				"// generated by Maintain Substitute wire for {}\n\npub const \
				 CHANNELS:&[&str] = &[\n",
				Context.Service
			);

			for One in &Reached {
				Text.push_str(&format!("	\"{One}\",\n"));
			}

			Text.push_str("];\n");

			(Text, "Channel::Reach", "channel reach present")
		},

		true => {
			let Node = Services
				.iter()
				.find(|Each| {
					format!("{}@{}", Each.Id, Each.Module) == Context.Service
				})
				.map(|Each| Each.Side == "node")
				.unwrap_or(false);

			let Consumers =
				Store::Consumer::Read(&Context.Knowledge).map_err(|Cause| {
					format!("wire refused: consumers unreadable: {Cause}")
				})?;

			let Node_Consumers = Consumers
				.iter()
				.filter(|Each| {
					Each.Service == Context.Service && Each.Context == "node"
				})
				.count();

			if Node && Node_Consumers > 0 {
				(
					format!(
						"// generated by Maintain Substitute wire for {} \
						 (in-process)\n\npub const MODE:&str = \
						 \"in-process\";\n\npub const CONSUMERS:usize = \
						 {Node_Consumers};\n",
						Context.Service
					),
					"Consumer::Node",
					"node consumers present",
				)
			} else {
				return Err(format!(
					"wire refused: no channel reaches service `{}`",
					Context.Service
				));
			}
		},
	};

	let (Text, Command, Gate) = Out;

	let At = Context.Root.join("Target/Substitute/Wire.rs");

	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"wire refused: cannot create `{}`: {Cause}",
					Parent.display()
				)
			})?;
		},

		None => {},
	}

	std::fs::write(&At, &Text).map_err(|Cause| {
		format!("wire refused: cannot write `{}`: {Cause}", At.display())
	})?;

	let Digest = Store::Model::Digest_Of(&Text);

	Ok(Outcome {
		Digest,

		Command:String::from(Command),

		Gate:String::from(Gate),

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

				return (
					Steps,
					Err(format!("unknown substitute hook: {Hook}")),
				);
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
pub fn CLI(
	Service:&str,

	DryRun:bool,
) -> crate::Runtime::Error::Result::Type<()> {
	let Root = crate::Runtime::Root::Fn()?;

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

	let Row = M!(Let_Some(
		Services
			.into_iter()
			.find(|Each| format!("{}@{}", Each.Id, Each.Module) == Service),
		Row,
		{
			return Err(crate::Runtime::Error::Enum::Refused(format!(
				"substitute {Service}: service is not declared in the store"
			)));
		}
	));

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

		Rest:Constructive::Binary::Fn("Rest", &Root, false),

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

			let Settled = Store::Procedure::Settle(&Steps, &Receipt_Id)
				.map_err(|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"substitute settle for {Service}: {Cause}"
					))
				})?;

			let Receipt =
				Store::Procedure::Receipt(&Settled).map_err(|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"substitute receipt for {Service}: {Cause}"
					))
				})?;

			if Knowledge.is_file() {
				Store::Step::Write(&Knowledge, &Settled).map_err(|Cause| {
					crate::Runtime::Error::Enum::Refused(format!(
						"substitute settled steps for {Service}: {Cause}"
					))
				})?;

				Store::Receipt::Write(&Knowledge, &[Receipt.clone()]).map_err(
					|Cause| {
						crate::Runtime::Error::Enum::Refused(format!(
							"substitute receipt write for {Service}: {Cause}"
						))
					},
				)?;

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

		Err(Cause) => {
			Err(crate::Runtime::Error::Enum::Refused(format!(
				"substitute {Service}: {Cause}"
			)))
		},
	}
}
