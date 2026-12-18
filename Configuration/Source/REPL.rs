//! # REPL: the live REPL over the Knowledge store
//!
//! ## What this is
//!
//! A line-oriented REPL over `Target/Knowledge.redb`: query the facts and model
//! the build derives (capabilities, compositions, routes, manifests, commands,
//! services, channels, conditions, proxies, schemas, machines, plans, changes),
//! inspect and insert state-machine transitions, and advance a machine. It is
//! the development surface for the rail/reducer/subscription model while the
//! build runs.
//!
//! ## Why it exists
//!
//! The store is the live state of the build; a REPL lets a developer (human or
//! agent) ask "what is the current capability of the system?" and change the
//! machine table without editing source. Rest provisions the facts (OXC); the
//! REPL reads them.
//!
//! ## What it refuses
//!
//! - An unknown command: named, with a hint to `help`.
//! - A malformed `machine add`: refused with the expected shape.
//! - The outside world: no docker, no processes, no network, no arbitrary file
//!   or folder access. `publish`/`run publish`, `telemetry`, `digest`,
//!   `verify`, `condense`, `project` and `land` are not REPL commands; their
//!   functionality stays internal to the store/kernel and its tick triggers.

use std::{
	io::{BufRead, Write},
	path::PathBuf,
};

use bbtree::unsync::BBTreeMap;

pub mod Condense {
	//! # REPL::Condense: one deliberate pass - regenerate and record (internal)
	//!
	//! ## What this is
	//!
	//! The internal finalize step: run the projection (`Store::Projector::Fn`)
	//! and append a `Store::Change` row for every projection file whose bytes
	//! changed. It is not a REPL command: the REPL exposes store and kernel
	//! internals only, and condensing is an internal tick/trigger, not an
	//! operator capability.
	//!
	//! ## Why it exists
	//!
	//! A development session is exploratory: it reads the store, reduces and
	//! projects and writes nothing to git. Nothing becomes commit-able by
	//! accident - an internal trigger turns the current derivation into stored
	//! rows.
	//!
	//! ## What it refuses
	//!
	//! - An unchanged projection: a file whose rendered bytes equal what was on
	//!   disk before the run gets no `Change` row.
	//! - A whole-tree sweep: only projection files (`Model/*.md` under the
	//!   target) that the run changed get a row; nothing else in the work tree
	//!   is touched.

	use std::path::{Path, PathBuf};

	use bbtree::unsync::BBTreeMap;

	/// Regenerate `Element`'s projections, record the changed ones.
	pub fn Fn(Store:&Path, Element:&str, Predicate:&str) -> Result<(), String> {
		let Root = M!(crate::Runtime::Root::Fn() |> Text)?;

		let Dir = match Element {
			"Store" => Root.join("Shared").join("Store"),

			"all" | "All" => Root.clone(),

			Other => Root.join("Element").join(Other),
		};

		let Root = Root.canonicalize().unwrap_or(Root);

		let Before = Snapshot(&Dir, Element, &Root);

		let Files = Store::Projector::Fn(Store, Element, &Dir)?;

		let mut Changed:Vec<(PathBuf, String)> = Vec::new();

		for At in &Files {
			let Key = At.canonicalize().unwrap_or_else(|_| At.clone());

			let Text = match std::fs::read_to_string(&Key) {
				Ok(Each) => Each,

				Err(_) => continue,
			};

			let After = Store::Model::Digest_Of(&Text);

			match Before.get(&Key) {
				Some(Was) => {
					if *Was == After {
						continue;
					}
				},

				None => {},
			}

			let Was = Before
				.get(&Key)
				.cloned()
				.unwrap_or_else(|| String::from("absent"));

			Changed.push((Key, Was));
		}

		if Changed.is_empty() {
			println!("condense {Element}: nothing changed");

			return Ok(());
		}

		let At_Date = chrono::Utc::now().format("%Y-%m-%d").to_string();

		let mut Rows = 0usize;

		for (Key, Was) in &Changed {
			let Relative = match Key.strip_prefix(&Root) {
				Ok(Each) => Each.to_string_lossy().replace('\\', "/"),

				Err(_) => continue,
			};

			Store::Change::Landed(
				Store,
				&Root,
				&Relative,
				Was,
				Predicate,
				"Store::Model::Gate",
				"landed",
				&At_Date,
			)?;

			Rows += 1;
		}

		println!("condense {Element}: {Rows} change row(s)");

		Ok(())
	}

	/// Digest every `Model/*.md` file that can exist before the run.
	fn Snapshot(
		Dir:&Path,

		Element:&str,

		Root:&Path,
	) -> BBTreeMap<PathBuf, String> {
		let mut Out:BBTreeMap<PathBuf, String> = BBTreeMap::new();

		match Element {
			"all" | "All" => {
				match std::fs::read_dir(Root.join("Element")) {
					Ok(Entries) => {
						for Each in Entries.flatten() {
							Snapshot_Dir(&Each.path().join("Model"), &mut Out);
						}
					},

					Err(_) => {},
				}

				Snapshot_Dir(
					&Root.join("Shared").join("Store").join("Model"),
					&mut Out,
				);
			},

			_ => {
				Snapshot_Dir(&Dir.join("Model"), &mut Out);
			},
		}

		Out
	}

	/// Digest every Markdown file in one Model directory.
	fn Snapshot_Dir(Model:&Path, Out:&mut BBTreeMap<PathBuf, String>) {
		let Ok(Entries) = std::fs::read_dir(Model) else {
			return;
		};

		for Each in Entries.flatten() {
			let At = Each.path();

			if (At).extension().and_then(|Each| Each.to_str()) != Some("md") {
				continue;
			}

			match std::fs::read_to_string(&At) {
				Ok(Text) => {
					let Key = At.canonicalize().unwrap_or_else(|_| At.clone());

					Out.insert(Key, Store::Model::Digest_Of(&Text));
				},

				Err(_) => {},
			}
		}
	}
}

fn Store_Path(Store:Option<String>) -> Result<PathBuf, String> {
	match Store {
		Some(Each) => Ok(PathBuf::from(Each)),

		None => {
			let LandRoot = crate::Runtime::Root::Fn()
				.map_err(|_| String::from("resolve the Land root"))?;

			Ok(LandRoot.join("Target").join("Knowledge.redb"))
		},
	}
}

/// Run the REPL until `quit`/`exit` or EOF.
pub fn Fn(Store:Option<String>) -> Result<(), String> {
	let Path = Store_Path(Store)?;

	println!("Land REPL - store {}", Path.display());

	println!("type `help` for commands; `quit` to leave");

	let Stdin = std::io::stdin();

	let mut Input = Stdin.lock();

	let mut Line = String::new();

	let mut Code_Mode = false;

	let mut Watched =
		Store::Change::Read(&Path).map(|Each| Each.len()).unwrap_or(0);

	let Session = format!(
		"session-{}",
		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_secs())
			.unwrap_or(0)
	);

	let Selection = M!(Store::Selection::Active(&Path).map(|Each| Each.Composition) |> Default);

	let _ = Store::Session::Ensure(&Path, &Session, &Session, "", &Selection);

	loop {
		print!("{}", if Code_Mode { "code> " } else { "land> " });

		let _ = std::io::stdout().flush();

		Line.clear();

		let Read = match Input.read_line(&mut Line) {
			Ok(Value) => Value,

			Err(_) => break,
		};

		if Read == 0 {
			break;
		}

		let Trimmed = Line.trim().to_string();

		if Trimmed.is_empty() {
			continue;
		}

		if Code_Mode {
			if Trimmed == "exit" || Trimmed == ".." {
				Code_Mode = false;

				continue;
			}

			if Trimmed == "quit" {
				break;
			}

			let Outcome = crate::Code::Eval(&Path, &Trimmed, &mut Watched);

			match Outcome {
				Err(Why) => {
					println!("code: {Why}");
				},

				Ok(_) => {},
			}

			continue;
		}

		match Trimmed.strip_prefix(':') {
			Some(Rest) => {
				let Outcome = crate::Code::Eval(&Path, Rest, &mut Watched);

				match Outcome {
					Err(Why) => {
						println!("code: {Why}");
					},

					Ok(_) => {},
				}

				continue;
			},

			None => {},
		}

		let Words:Vec<&str> = Trimmed.split_whitespace().collect();

		if Words.is_empty() {
			continue;
		}

		match Words[0] {
			"quit" | "exit" => break,

			"code" => {
				Code_Mode = true;

				crate::Code::Abilities();
			},

			_ => {},
		}

		if Words[0] == "code" {
			continue;
		}

		if Words[0] == "quit" || Words[0] == "exit" {
			break;
		}

		let Before =
			M!(Store::Replay::Fn(&Path).map(|Each| Each.Digest) |> Default);

		let Outcome = Dispatch(&Path, &Words, &mut Watched);

		let After =
			M!(Store::Replay::Fn(&Path).map(|Each| Each.Digest) |> Default);

		let Args:Vec<String> =
			Words.iter().skip(1).map(|Each| Each.to_string()).collect();

		let Verdict = match &Outcome {
			Ok(()) => "ok",

			Err(_) => "error",
		};

		let _ = Store::Turn::Record(
			&Path,
			&Session,
			"Model",
			Words[0],
			&Args,
			&Before,
			&After,
			&[],
			Verdict,
		);

		match Outcome {
			Err(Why) => {
				return Err(Why);
			},

			Ok(_) => {},
		}
	}

	let _ = Store::Session::Finish(&Path, &Session, &Session);

	Ok(())
}

pub(crate) fn Dispatch(
	Path:&std::path::Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {
	let Form =
		M!(Take_Some_Or(crate::REPL::Commands::Classify(Words[0]), Each, {
			println!("unknown command `{}`; type `help`", Words[0]);

			return Ok(());
		}));

	match Form {
		crate::REPL::Commands::Form::Quit
		| crate::REPL::Commands::Form::Exit => return Ok(()),

		crate::REPL::Commands::Form::Help => Help(),

		crate::REPL::Commands::Form::Watch => {
			let Rows = Store::Change::Read(&Path)?;

			if Rows.len() <= *Watched {
				println!("watch: no new changes ({} total)", Rows.len());
			} else {
				for Each in &Rows[*Watched..] {
					println!(
						"  {}  {}  {}  {}",
						Each.At, Each.Path, Each.Predicate, Each.Verdict
					);
				}

				println!("watch: {} new change(s)", Rows.len() - *Watched);
			}

			*Watched = Rows.len();
		},

		crate::REPL::Commands::Form::Exits => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows = M!(Store::Terminal::Read(&Path) |> Default);

			println!("{} terminal(s)", Rows.len());

			for Each in &Rows {
				if !Filter.is_empty()
					&& !Each.Id.to_lowercase().contains(&Filter)
					&& !Each.Owner.to_lowercase().contains(&Filter)
					&& !Each.Kind.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"  {:<24} {:<9} {:<9} {}  code={}",
					Each.Id, Each.Owner, Each.Kind, Each.Trigger, Each.Code
				);
			}
		},

		crate::REPL::Commands::Form::Terminal => {
			if Words.len() < 2 {
				println!("usage: terminal <id>");

				return Ok(());
			}

			let Rows = M!(Store::Terminal::Read(&Path) |> Default);

			match Rows.iter().find(|Each| Each.Id == Words[1]) {
				Some(One) => {
					println!(
						"{} owner={} kind={} trigger={} code={} cleanup={} \
						 gate={}",
						One.Id,
						One.Owner,
						One.Kind,
						One.Trigger,
						One.Code,
						One.Cleanup.join(" -> "),
						One.Gate
					)
				},

				None => println!("exit `{}` is absent", Words[1]),
			}
		},

		crate::REPL::Commands::Form::Errors => {
			let Filter = Words.get(1).cloned();

			let Rows:Vec<_> = M!(Store::Error::Read(&Path) |> Default)
				.into_iter()
				.filter(|Each| {
					match Filter {
						Some(Id) => Each.Id == Id,

						None => true,
					}
				})
				.collect();

			println!("{} error contract(s)", Rows.len());

			for Each in &Rows {
				println!(
					"  {:<28} {:<14} {:<8} {}  when={} recovery={}",
					Each.Id,
					Each.Boundary,
					Each.Kind,
					Each.Code,
					Each.When,
					Each.Recovery
				);
			}
		},

		crate::REPL::Commands::Form::Ipc => {
			let Channels = M!(Store::Channel::Read(&Path) |> Default);

			let Proxies = M!(Store::Proxy::Read(&Path) |> Default);

			let Services = M!(Store::Service::Read(&Path) |> Default);

			let Routes = M!(Store::Route::Read(&Path) |> Default);

			let Routed =
				Routes.iter().filter(|Each| Each.State == "Routed").count();

			println!(
				"ipc: channels {} proxies {} services {} routes {} ({} routed)",
				Channels.len(),
				Proxies.len(),
				Services.len(),
				Routes.len(),
				Routed
			);

			for Each in Proxies.iter().take(12) {
				println!(
					"  proxy {:<32} interface={} side={}",
					Each.Id, Each.Interface, Each.Side
				);
			}
		},

		crate::REPL::Commands::Form::Position => {
			// The stored Position table (derived by Position::Derive) answers
			// first; the live computation below is the fallback before it has
			// been written.
			let Rows = M!(Store::Position::Read(&Path) |> Default);

			if !Rows.is_empty() {
				println!("position: derived -> modelled -> implemented");

				for One in &Rows {
					let Pct = if One.Discovered > 0 {
						One.Implemented as f64 * 100.0 / One.Discovered as f64
					} else {
						0.0
					};

					println!(
						"  {:<12} derived {:<6} implemented {:<4} ({:.2}%)",
						One.Family, One.Discovered, One.Implemented, Pct
					);
				}

				return Ok(());
			}

			let Commands = M!(Store::Command::Read(&Path) |> Default).len();

			let Services = M!(Store::Service::Read(&Path) |> Default).len();

			let Channels = M!(Store::Channel::Read(&Path) |> Default).len();

			let Proxies = M!(Store::Proxy::Read(&Path) |> Default).len();

			let Schemas = M!(Store::Schema::Read(&Path) |> Default).len();

			let Routes = M!(Store::Route::Read(&Path) |> Default).len();

			let Routed = M!(Store::Route::Read(&Path) |> Default)
				.iter()
				.filter(|Each| Each.State == "Routed")
				.count();

			let Capabilities = M!(Store::Capability::Read(&Path) |> Default);

			let Compiled =
				Capabilities.iter().filter(|Each| Each.Compiled).count();

			let Machines = M!(Store::Machine::Read(&Path) |> Default).len();

			println!("position: derived -> modelled -> implemented");

			for (Family, Derived, Implemented) in [
				("commands", Commands, Routes),
				("services", Services, Capabilities.len()),
				("channels", Channels, 0),
				("proxies", Proxies, 0),
				("schemas", Schemas, 0),
				("machines", 0, Machines),
			] {
				let Pct = if Derived > 0 {
					Implemented as f64 * 100.0 / Derived as f64
				} else {
					0.0
				};

				println!(
					"  {:<10} derived {:<6} implemented {:<4} ({:.2}%)",
					Family, Derived, Implemented, Pct
				);
			}

			println!(
				"  routes {} routed {} compiled capabilities {}",
				Routes, Routed, Compiled
			);
		},

		crate::REPL::Commands::Form::Inventory => {
			let Commands = M!(Store::Command::Read(&Path) |> Default).len();

			let Services = M!(Store::Service::Read(&Path) |> Default).len();

			let Channels = M!(Store::Channel::Read(&Path) |> Default).len();

			let Schemas = M!(Store::Schema::Read(&Path) |> Default).len();

			let Proxies = M!(Store::Proxy::Read(&Path) |> Default).len();

			let Conditions = M!(Store::Condition::Read(&Path) |> Default).len();

			let Routes = M!(Store::Route::Read(&Path) |> Default);

			let Routed =
				Routes.iter().filter(|Each| Each.State == "Routed").count();

			let Stub =
				Routes.iter().filter(|Each| Each.State == "Stub").count();

			let Capabilities = M!(Store::Capability::Read(&Path) |> Default);

			let Compiled =
				Capabilities.iter().filter(|Each| Each.Compiled).count();

			let Features = M!(Store::Feature::Read(&Path) |> Default);

			let Typed =
				Features.iter().filter(|Each| !Each.Type.is_empty()).count();

			println!("inventory: what VSCode exposes -> what Land has");

			println!(
				"  derived   commands {}  services {}  channels {}  schemas \
				 {}  proxies {}  conditions {}",
				Commands, Services, Channels, Schemas, Proxies, Conditions
			);

			println!(
				"  authored  routes {} ({} routed, {} stub)  capabilities {} \
				 ({} compiled)  features {} ({} typed)",
				Routes.len(),
				Routed,
				Stub,
				Capabilities.len(),
				Compiled,
				Features.len(),
				Typed
			);

			let Route_Pct = if Commands > 0 {
				Routes.len() as f64 * 100.0 / Commands as f64
			} else {
				0.0
			};

			println!(
				"  coverage  routes {:.2}% of commands, capabilities {} of {} \
				 services",
				Route_Pct,
				Capabilities.len(),
				Services
			);
		},

		crate::REPL::Commands::Form::State => State(&Path)?,

		crate::REPL::Commands::Form::Capabilities => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			for Each in Store::Capability::Read(&Path)? {
				if !Filter.is_empty()
					&& !Each.Id.to_lowercase().contains(&Filter)
					&& !Each.Feature.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"{:<16} compiled={} feature={} tokens={}",
					Each.Id,
					Each.Compiled,
					Each.Feature,
					Each.Tokens.len()
				);
			}
		},

		crate::REPL::Commands::Form::Propose => {
			if Words.len() < 5 {
				println!("usage: propose <id> <subject> <kind> <gate>");

				return Ok(());
			}

			let Evidence = vec![String::from("review")];

			match Store::Candidate::Propose(
				&Path,
				Words[1],
				Words[2],
				Words[3],
				"proposed during review",
				&Evidence,
				Words[4],
			) {
				Ok(One) => {
					let Keys = Store::Reducer::Run(&Path, "Keys::Collect")
						.unwrap_or_else(|Why| Why);

					println!(
						"candidate {} status={} {Keys}",
						One.Id, One.Status
					);
				},

				Err(Why) => println!("{Why}"),
			}
		},

		crate::REPL::Commands::Form::Claim => {
			if Words.len() < 2 {
				println!("usage: claim <motif>");

				return Ok(());
			}

			match Store::Mined::Claim(&Path, Words[1]) {
				Ok(One) => {
					println!("mined {} claimed={}", One.Motif, One.Claimed)
				},

				Err(Why) => println!("{Why}"),
			}
		},

		crate::REPL::Commands::Form::Ports => {
			let Rows = M!(Store::Port::Read(&Path) |> Default);

			println!("{} port(s)", Rows.len());

			for Each in Rows {
				println!(
					"{} hooks={} machine={} contract={}",
					Each.Id,
					Each.Hooks.join(","),
					Each.Lifecycle,
					Each.Contract
				);
			}
		},

		crate::REPL::Commands::Form::Port => {
			if Words.len() < 2 {
				println!("usage: port <id>");

				return Ok(());
			}

			let Rows = M!(Store::Port::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("port `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} hooks={} machine={} contract={}",
				One.Id,
				One.Hooks.join(","),
				One.Lifecycle,
				One.Contract
			);

			for Each in Store::Port::Lifecycle(One) {
				println!(
					"  {} --{}--> {} [{}]",
					Each.From, Each.Event, Each.To, Each.Guard
				);
			}
		},

		crate::REPL::Commands::Form::Review => {
			let Candidates = M!(Store::Candidate::Read(&Path) |> Default);

			let Proposed:Vec<_> = Candidates
				.iter()
				.filter(|Each| Each.Status == "Proposed")
				.collect();

			let Admitted = Candidates
				.iter()
				.filter(|Each| Each.Status == "Admitted")
				.count();

			println!(
				"review: {} proposed, {} admitted candidate(s)",
				Proposed.len(),
				Admitted
			);

			for Each in &Proposed {
				println!(
					"  {:<28} kind={:<8} score={} subject={} gate={}",
					Each.Id, Each.Kind, Each.Score, Each.Subject, Each.Gate
				);
			}

			let Mined = M!(Store::Mined::Read(&Path) |> Default);

			let mut Open = crate::Mine::Unclaimed(&Mined);

			Open.truncate(10);

			println!("review: {} unclaimed mined motif(s), top:", Open.len());

			for Each in &Open {
				println!(
					"  {:<32} count={} modules={} sample={}",
					Each.Motif, Each.Count, Each.Modules, Each.Sample
				);
			}
		},

		crate::REPL::Commands::Form::Admit
		| crate::REPL::Commands::Form::Refuse
		| crate::REPL::Commands::Form::Retire => {
			let Form = Words[0];

			let Status = match Form {
				"admit" => "Admitted",

				"refuse" => "Refused",

				_ => "Retired",
			};

			if Words.len() < 2 {
				println!("usage: {Form} <candidate>");

				return Ok(());
			}

			let Outcome = match Status {
				"Admitted" => {
					let Digest = M!(Store::Replay::Fn(&Path).map(|One| One.Digest) |> Default);

					Store::Candidate::Admit(
						&Path, Words[1], "review", &Digest, &Digest,
					)
				},

				_ => Store::Candidate::Transition(&Path, Words[1], Status),
			};

			match Outcome {
				Ok(One) => {
					println!(
						"candidate {} -> {} tool={} input={}",
						One.Id, One.Status, One.Tool, One.Input
					)
				},

				Err(Why) => println!("{Why}"),
			}
		},

		crate::REPL::Commands::Form::Corpus => {
			if Words.len() < 2 {
				println!("usage: corpus <session>");

				return Ok(());
			}

			match Store::Turn::Export(&Path, Words[1]) {
				Ok(Text) => print!("{Text}"),

				Err(Why) => println!("{Why}"),
			}
		},

		crate::REPL::Commands::Form::Replayturns => {
			if Words.len() < 2 {
				println!("usage: replayturns <session>");

				return Ok(());
			}

			let Session = Words[1].to_string();

			let Turns = M!(Store::Turn::Read(&Path) |> Default);

			let mut Watched = 0usize;

			let mut Match = 0usize;

			let mut Diff = 0usize;

			for Each in Turns
				.iter()
				.filter(|Each| Each.Session == Session && Each.Side == "Model")
			{
				let mut Line:Vec<&str> = Vec::new();

				Line.push(Each.Form.as_str());

				for Arg in &Each.Args {
					Line.push(Arg.as_str());
				}

				let Outcome = Dispatch(&Path, &Line, &mut Watched);

				let After = M!(Store::Replay::Fn(&Path).map(|One| One.Digest) |> Default);

				if After == Each.Output_Digest {
					Match += 1;
				} else {
					Diff += 1;

					println!(
						"  mismatch {}#{} {} after={} recorded={}",
						Each.Session,
						Each.Seq,
						Each.Form,
						After,
						Each.Output_Digest
					);
				}

				match Outcome {
					Err(Why) => {
						println!("  error {}: {}", Each.Form, Why);
					},

					Ok(_) => {},
				}
			}

			println!(
				"replay {}: {} match(es), {} mismatch(es)",
				Session, Match, Diff
			);
		},

		crate::REPL::Commands::Form::Candidates => {
			let Filter = Words.get(1).cloned();

			let Rows = M!(Store::Candidate::Read(&Path) |> Default);

			println!("{} candidate(s)", Rows.len());

			for Each in Rows.iter().filter(|Each| {
				match &Filter {
					Some(Needle) => {
						Each.Subject.contains(&Needle[..])
							|| Each.Id.contains(&Needle[..])
					},

					None => true,
				}
			}) {
				println!(
					"{:<28} status={:<8} kind={:<8} subject={} gate={}",
					Each.Id, Each.Status, Each.Kind, Each.Subject, Each.Gate
				);
			}
		},

		crate::REPL::Commands::Form::Candidate => {
			if Words.len() < 2 {
				println!("usage: candidate <id>");

				return Ok(());
			}

			let Rows = M!(Store::Candidate::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("candidate `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} status={} kind={} subject={} score={} why={} evidence={} \
				 gate={} tool={} input={} output={}",
				One.Id,
				One.Status,
				One.Kind,
				One.Subject,
				One.Score,
				One.Why,
				One.Evidence.join(","),
				One.Gate,
				One.Tool,
				One.Input,
				One.Output
			);
		},

		crate::REPL::Commands::Form::Tools => {
			let Rows = M!(Store::Tool::Read(&Path) |> Default);

			println!("{} tool(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<24} digest={} reads={} writes={} gate={}",
					Each.Id,
					Each.Digest,
					Each.Reads.join(","),
					Each.Writes.join(","),
					Each.Gate
				);
			}
		},

		crate::REPL::Commands::Form::Tool => {
			if Words.len() < 2 {
				println!("usage: tool <id>");

				return Ok(());
			}

			let Rows = M!(Store::Tool::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("tool `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} digest={} reads={} writes={} gate={}",
				One.Id,
				One.Digest,
				One.Reads.join(","),
				One.Writes.join(","),
				One.Gate
			);
		},

		crate::REPL::Commands::Form::Sessions => {
			let Rows = M!(Store::Session::Read(&Path) |> Default);

			println!("{} session(s)", Rows.len());

			for Each in Rows {
				println!(
					"{} started={} ended={} revision={} selection={}",
					Each.Id,
					Each.Started,
					Each.Ended,
					Each.Revision,
					Each.Selection
				);
			}
		},

		crate::REPL::Commands::Form::Session => {
			if Words.len() < 2 {
				println!("usage: session <id>");

				return Ok(());
			}

			let Rows = M!(Store::Session::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("session `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} started={} ended={} revision={} selection={}",
				One.Id, One.Started, One.Ended, One.Revision, One.Selection
			);
		},

		crate::REPL::Commands::Form::Turns => {
			let Filter = Words.get(1).cloned();

			let Rows = M!(Store::Turn::Read(&Path) |> Default);

			for Each in Rows.iter().filter(|Each| {
				match &Filter {
					Some(Session) => &Each.Session == Session,

					None => true,
				}
			}) {
				println!(
					"{}#{} side={} form={} args={} input={} output={} \
					 verdict={}",
					Each.Session,
					Each.Seq,
					Each.Side,
					Each.Form,
					Each.Args.join(" "),
					Each.Input_Digest,
					Each.Output_Digest,
					Each.Verdict
				);
			}
		},

		crate::REPL::Commands::Form::Factkinds => {
			let Rows = M!(Store::FactKind::Read(&Path) |> Default);

			println!("{} fact kind(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<24} node={} callee={} arg={} fields={} claimed={}",
					Each.Id,
					Each.Node,
					Each.Callee,
					Each.Arg,
					Each.Fields.join(","),
					Each.Claimed
				);
			}
		},

		crate::REPL::Commands::Form::Mined => {
			let Filter = Words.get(1).cloned();

			let Rows = M!(Store::Mined::Read(&Path) |> Default);

			println!("{} motif(s)", Rows.len());

			for Each in Rows.iter().filter(|Each| {
				match &Filter {
					Some(Needle) => Each.Motif.contains(&Needle[..]),

					None => true,
				}
			}) {
				println!(
					"{:<32} count={} modules={} claimed={} sample={}",
					Each.Motif,
					Each.Count,
					Each.Modules,
					Each.Claimed,
					Each.Sample
				);
			}
		},

		crate::REPL::Commands::Form::Trees => {
			let Filter = Words.get(1).cloned();

			let Rows = M!(Store::Tree::Read(&Path) |> Default);

			println!("{} tree(s)", Rows.len());

			for Each in Rows.iter().filter(|Each| {
				match &Filter {
					Some(Needle) => Each.Id.contains(&Needle[..]),

					None => true,
				}
			}) {
				println!(
					"{:<24} element={:<8} services={} schemas={} commands={} \
					 prefixes={}",
					Each.Id,
					Each.Element,
					Each.Services,
					Each.Schemas,
					Each.Commands,
					Each.Prefixes.join(",")
				);
			}
		},

		crate::REPL::Commands::Form::Tree => {
			if Words.len() < 2 {
				println!("usage: tree <id>");

				return Ok(());
			}

			let Rows = M!(Store::Tree::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("tree `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} element={} prefixes={} services={} channels={} proxies={} \
				 schemas={} commands={} conditions={} events={} \
				 statefamilies={} keybindings={} extensionpoints={} menus={}",
				One.Id,
				One.Element,
				One.Prefixes.join(","),
				One.Services,
				One.Channels,
				One.Proxies,
				One.Schemas,
				One.Commands,
				One.Conditions,
				One.Events,
				One.StateFamilies,
				One.Keybindings,
				One.ExtensionPoints,
				One.Menus
			);
		},

		crate::REPL::Commands::Form::Adapters => {
			let Rows = M!(Store::Adapter::Read(&Path) |> Default);

			println!("{} adapter(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<24} element={:<8} root={} gate={}",
					Each.Id, Each.Element, Each.Root, Each.Gate
				);
			}
		},

		crate::REPL::Commands::Form::Adapter => {
			if Words.len() < 2 {
				println!("usage: adapter <id>");

				return Ok(());
			}

			let Rows = M!(Store::Adapter::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("adapter `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} element={} root={} phases={} derive={} gate={} metric={} \
				 apply={}",
				One.Id,
				One.Element,
				One.Root,
				One.Phases.join(","),
				One.Derive,
				One.Gate,
				One.Metric,
				One.Apply
			);
		},

		crate::REPL::Commands::Form::Capability => {
			if Words.len() < 2 {
				println!("usage: capability <id>");

				return Ok(());
			}

			let Rows = Store::Capability::Read(&Path)?;

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("capability `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			let Rail = M!(Store::Rail::Read(&Path) |> Default);

			let State = Rail
				.iter()
				.find(|Each| Each.Id == format!("Capability/{}", One.Id))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			let Flag = Backplane::Cfg::Capability_Name(&One.Feature);

			let Subscribed = M!(Store::Subscription::Read(&Path) |> Default)
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag);

			println!(
				"{} provided_by={} compiled={} feature={} rail={} flag={} \
				 subscribed={} tokens={}",
				One.Id,
				One.Provided_By,
				One.Compiled,
				One.Feature,
				State,
				Flag,
				Subscribed,
				One.Tokens.join(",")
			);
		},

		crate::REPL::Commands::Form::Compositions => {
			for Each in Store::Composition::Read(&Path)? {
				println!("{:<16} {}", Each.Id, Each.Capabilities.join(", "));
			}
		},

		crate::REPL::Commands::Form::Route => {
			if Words.len() < 2 {
				println!("usage: route <command>");

				return Ok(());
			}

			let Rows = Store::Route::Read(&Path)?;

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Command == Words[1]),
				One,
				{
					println!("route `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			let Rails = M!(Store::Rail::Read(&Path) |> Default);

			let Rail = Rails
				.iter()
				.find(|Each| Each.Id == format!("Route/{}", One.Command))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			println!(
				"{} handler={} owner={} capability={} state={} rail={}",
				One.Command,
				One.Handler,
				One.Owner,
				One.Capability,
				One.State,
				Rail
			);
		},

		crate::REPL::Commands::Form::Routes => {
			for Each in Store::Route::Read(&Path)? {
				println!(
					"{:<44} {:<18} {:<10} {:<14} {}",
					Each.Command,
					Each.Handler,
					Each.Owner,
					Each.Capability,
					Each.State
				);
			}
		},

		crate::REPL::Commands::Form::Manifests => {
			for Each in Store::Manifest::Read(&Path)? {
				println!(
					"{:<16} included {} forbidden {}",
					Each.Composition,
					Each.Included.len(),
					Each.Forbidden.len()
				);
			}
		},

		crate::REPL::Commands::Form::Commands => {
			List_Commands(&Path, Words.get(1).copied())?
		},

		crate::REPL::Commands::Form::Service => {
			if Words.len() < 2 {
				println!("usage: service <id>");

				return Ok(());
			}

			let Rows = Store::Service::Read(&Path)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

			if Found.is_empty() {
				println!("service `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} symbol={} side={} dependents={} at {}:{}",
					Each.Id,
					Each.Symbol,
					Each.Side,
					Each.Dependents,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Services => {
			List_Services(&Path, Words.get(1).copied())?
		},

		crate::REPL::Commands::Form::Channel => {
			if Words.len() < 2 {
				println!("usage: channel <id>");

				return Ok(());
			}

			let Rows = Store::Channel::Read(&Path)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

			if Found.is_empty() {
				println!("channel `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} service={} side={} at {}:{}",
					Each.Id,
					Each.Service,
					Each.Side,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Channels => {
			for Each in Store::Channel::Read(&Path)? {
				println!(
					"{:<32} {:<24} {:<8} {}",
					Each.Id, Each.Service, Each.Side, Each.Module
				);
			}
		},

		crate::REPL::Commands::Form::Conditions => {
			let Rows = Store::Condition::Read(&Path)?;

			println!("{} condition(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<18} {}:{}",
					Each.Kind,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Proxy => {
			if Words.len() < 2 {
				println!("usage: proxy <id>");

				return Ok(());
			}

			let Rows = Store::Proxy::Read(&Path)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.Id == Words[1]).collect();

			if Found.is_empty() {
				println!("proxy `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} interface={} side={} at {}:{}",
					Each.Id,
					Each.Interface,
					Each.Side,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Proxies => {
			let Rows = Store::Proxy::Read(&Path)?;

			println!("{} proxy(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<36} {}", Each.Id, Each.Interface);
			}
		},

		crate::REPL::Commands::Form::Schemas => {
			let Rows = Store::Schema::Read(&Path)?;

			println!("{} schema record(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<12} {:<48} {}", Each.Kind, Each.Id, Each.Module);
			}
		},

		crate::REPL::Commands::Form::Rails => {
			let Active = Store::Selection::Active(&Path)?;

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Existing = M!(Store::Rail::Read(&Path) |> Default);

			let (Rails, Touches) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active.Composition,
				&Existing,
			)?;

			Store::Rail::Write(&Path, &Rails)?;

			Store::Rail::Write_Touches(&Path, &Touches)?;

			let Digest = Store::Model::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.Id, Each.State))
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Touch_Keys:Vec<String> = Touches
				.iter()
				.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
				.collect();

			let _ = Store::Reduction::Append(
				&Path,
				"Rail::Reduce",
				&Digest,
				&Touch_Keys,
			);

			println!(
				"{} rail(s), {} touch(es) for {}",
				Rails.len(),
				Touches.len(),
				Active.Composition
			);

			for Each in Rails.iter().filter(|Each| Each.State == "On").take(16)
			{
				println!("  {} = {} #{}", Each.Id, Each.State, Each.Seq);
			}
		},

		crate::REPL::Commands::Form::Subscriptions => {
			for Each in Store::Subscription::Read(&Path)? {
				println!(
					"{:<24} {:<32} {:<12} {}",
					Each.Id, Each.Rail, Each.Consumer, Each.Detail
				);
			}
		},

		crate::REPL::Commands::Form::Touches => {
			let Rows = Store::Rail::Read_Touches(&Path)?;

			println!("{} touch(es)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				println!(
					"  {:<44} {} {} #{}",
					Each.Rail, Each.Event, Each.State, Each.Seq
				);
			}
		},

		crate::REPL::Commands::Form::Select => {
			if Words.len() < 2 {
				println!("usage: select <composition>");

				return Ok(());
			}

			let Compositions = Store::Composition::Read(&Path)?;

			if !Compositions.iter().any(|Each| Each.Id == Words[1]) {
				println!("composition `{}` is absent", Words[1]);

				return Ok(());
			}

			let mut Rows = M!(Store::Selection::Read(&Path) |> Default);

			if Rows.is_empty() {
				Rows = Store::Selection::Defaults();
			}

			for Each in Rows.iter_mut() {
				if Each.Id == "Active" {
					Each.Composition = Words[1].to_string();
				}
			}

			Store::Selection::Write(&Path, &Rows)?;

			let Capabilities = Store::Capability::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Existing = M!(Store::Rail::Read(&Path) |> Default);

			let (Rails, Touches) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				Words[1],
				&Existing,
			)?;

			Store::Rail::Write(&Path, &Rails)?;

			Store::Rail::Write_Touches(&Path, &Touches)?;

			let Digest = Store::Model::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.Id, Each.State))
					.collect::<Vec<_>>()
					.join(";"),
			);

			let Touch_Keys:Vec<String> = Touches
				.iter()
				.map(|Each| format!("{}#{}", Each.Rail, Each.Seq))
				.collect();

			let _ = Store::Reduction::Append(
				&Path,
				"Rail::Reduce",
				&Digest,
				&Touch_Keys,
			);

			println!(
				"selected {} · {} rail(s), {} touch(es)",
				Words[1],
				Rails.len(),
				Touches.len()
			);
		},

		crate::REPL::Commands::Form::Emulate => {
			let Rails = M!(Store::Rail::Read(&Path) |> Default);

			let Subscriptions = M!(Store::Subscription::Read(&Path) |> Default);

			println!("cfg flags:");

			print!("{}", Store::Emit::Cfg_Flags_From(&Rails, &Subscriptions));

			for Each in
				Rails.iter().filter(|Each| Each.Id.starts_with("Route/"))
			{
				println!(
					"route {:<44} {}",
					Each.Id.trim_start_matches("Route/"),
					Each.State
				);
			}
		},

		crate::REPL::Commands::Form::Derived => {
			for Family in Store::Derived::Families {
				println!(
					"{Family}/<id>  by={}",
					match *Family {
						"Rail" => "Rail::Reduce",

						"Position" => "Position::Derive",

						"Manifest" => "Manifest::Derive_From_Rails",

						_ => "Feature::Derive",
					}
				);
			}
		},

		crate::REPL::Commands::Form::Decisions => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Decision::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if !Each.Subject.contains(&Filter[..])
							&& !Each.Id.contains(&Filter[..])
						{
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} kind={} subject={} gate={} why={}",
					Each.Id, Each.Kind, Each.Subject, Each.Gate, Each.Why
				);
			}
		},

		crate::REPL::Commands::Form::Substitutions => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Substitution::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if !Each.Boundary.contains(&Filter[..])
							&& !Each.Id.contains(&Filter[..])
						{
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} boundary={} contract={} impl={} verification={} \
					 retired={}",
					Each.Id,
					Each.Boundary,
					Each.Contract,
					Each.Impl,
					Each.Verification,
					Each.Retired
				);
			}
		},

		crate::REPL::Commands::Form::Replay => {
			let State = Store::Replay::Fn(&Path)?;

			for (Name, Digest) in &State.Inputs {
				println!("{Name} {Digest}");
			}

			println!("state {}", State.Digest);
		},

		crate::REPL::Commands::Form::Boundary => {
			let Name = M!(Let_Some(Words.get(1), Name, {
				println!("usage: boundary <Service>");

				return Ok(());
			}));

			match Store::Boundary::Read(&Path)?
				.into_iter()
				.find(|Each| Each.Service == *Name)
			{
				Some(One) => {
					println!(
						"{} channels={} proxies={} schemas={} holes={}",
						One.Service,
						One.Channels.join(","),
						One.Proxies.join(","),
						One.Schemas.join(","),
						One.Holes
					);
				},

				None => println!("boundary: '{Name}' is absent"),
			}
		},

		crate::REPL::Commands::Form::Machines => {
			let Name = M!(Let_Some(Words.get(1), Name, {
				println!("usage: machines <StateFamily>");

				return Ok(());
			}));

			match Store::Transitions::Derive(&Path, Name) {
				Ok(Rows) if Rows.is_empty() => {
					println!("machines: {Name} has no events in its module");
				},

				Ok(Rows) => {
					for Each in Rows {
						println!(
							"{Name} {} --{}--> {} guard={}",
							Each.From, Each.Event, Each.To, Each.Guard
						);
					}
				},

				Err(Why) => println!("machines: {Why}"),
			}
		},

		crate::REPL::Commands::Form::Advance => {
			if Words.len() < 4 {
				println!("usage: advance <StateFamily> <state> <event>");

				return Ok(());
			}

			let Rows = Store::Transitions::Derive(&Path, Words[1])?;

			match Rows
				.into_iter()
				.find(|Each| Each.From == Words[2] && Each.Event == Words[3])
			{
				Some(One) => {
					println!(
						"{} {} --{}--> {} guard={}",
						Words[1], One.From, One.Event, One.To, One.Guard
					)
				},

				None => {
					println!(
						"advance: {} has no transition `{}` from `{}`",
						Words[1], Words[3], Words[2]
					)
				},
			}
		},

		crate::REPL::Commands::Form::Extensions => {
			for Each in Store::ExtensionPoint::Read(&Path)? {
				println!(
					"{} owner={} module={}:{}",
					Each.Id,
					Each.Owner,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Keybindings => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Keybinding::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if !Each.Command.contains(&Filter[..]) {
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} key={} when={} platform={} module={}:{}",
					Each.Command,
					Each.Key,
					Each.When,
					Each.Platform,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Menus => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Menu::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if !Each.Command.contains(&Filter[..]) {
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} group={} when={} module={}:{}",
					Each.Command,
					Each.Group,
					Each.When,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Query => {
			match Words.get(1).copied() {
				Some("digests") => {
					for One in Store::Family::All() {
						let Rows = (One.Count)(&Path).unwrap_or(0);

						if Rows == 0 {
							continue;
						}

						let Digest =
							Store::Family::Table_Digest(&Path, One.Name)?;

						println!("{} rows={Rows} digest={Digest}", One.Name);
					}
				},

				_ => println!("usage: query digests"),
			}
		},

		crate::REPL::Commands::Form::Eval => {
			if Words.len() < 2 {
				println!("usage: eval <key>  (Element name, or Family/Id)");

				return Ok(());
			}

			println!("{}", Store::Eval::Fn(&Path, &Words[1..].join("/"))?);
		},

		crate::REPL::Commands::Form::Keys => {
			let Rows = M!(Store::Keys::Read(&Path) |> Default);

			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			if Filter.is_empty() {
				let mut Families:BBTreeMap<String, usize> = BBTreeMap::new();

				for Each in &Rows {
					*Families.entry(Each.Family.clone()).or_insert(0) += 1;
				}

				println!(
					"{} key(s) in {} families",
					Rows.len(),
					Families.len()
				);

				for (Family, Count) in Families {
					println!("  {:<14} {}", Family, Count);
				}
			} else {
				let Hits:Vec<_> = Rows
					.iter()
					.filter(|Each| Each.Family.to_lowercase().contains(&Filter))
					.collect();

				println!("{} key(s) in family `{}`", Hits.len(), Words[1]);

				for Each in Hits.iter().take(40) {
					println!(
						"  {:<14} {:<44} {}",
						Each.Family, Each.Id, Each.Source
					);
				}
			}
		},

		crate::REPL::Commands::Form::Key => {
			if Words.len() < 2 {
				println!("usage: key <needle>");

				return Ok(());
			}

			let Needle = Words[1].to_lowercase();

			let Rows = M!(Store::Keys::Read(&Path) |> Default);

			let Hits:Vec<_> = Rows
				.iter()
				.filter(|Each| Each.Id.to_lowercase().contains(&Needle))
				.collect();

			println!("{} key(s) matching `{}`", Hits.len(), Words[1]);

			for Each in Hits.iter().take(40) {
				println!(
					"  {:<14} {:<44} {}",
					Each.Family, Each.Id, Each.Source
				);
			}
		},

		crate::REPL::Commands::Form::Holes => {
			let Features:Vec<_> = Store::Feature::Read(&Path)?
				.into_iter()
				.filter(|Each| Each.Type.is_empty())
				.collect();

			let Stubs:Vec<_> = Store::Route::Read(&Path)?
				.into_iter()
				.filter(|Each| Each.State == "Stub")
				.collect();

			let Uncompiled:Vec<_> = Store::Capability::Read(&Path)?
				.into_iter()
				.filter(|Each| !Each.Compiled)
				.collect();

			println!(
				"holes: {} feature type hole(s), {} stub route(s), {} \
				 uncompiled capability(ies)",
				Features.len(),
				Stubs.len(),
				Uncompiled.len()
			);

			for Each in &Features {
				println!(
					"  feature      {} type=hole (no VSCode declaration named \
					 it)",
					Each.Id
				);
			}

			for Each in &Stubs {
				println!(
					"  route        {} state=Stub (no handler)",
					Each.Command
				);
			}

			for Each in &Uncompiled {
				println!(
					"  capability   {} compiled=false (no feature flag)",
					Each.Id
				);
			}
		},

		crate::REPL::Commands::Form::Checks => {
			let Rows = M!(Store::Check::Read(&Path) |> Default);

			println!("{} check(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<28} {:<10} {:<36} {}",
					Each.Id, Each.Severity, Each.Subject, Each.Message
				);
			}
		},

		crate::REPL::Commands::Form::Cascade => {
			let Order = Store::Cascade::Order(&Path)?;

			println!("order: {}", Order.join(" -> "));

			let Steps = Store::Cascade::Run(&Path)?;

			if Steps.is_empty() {
				println!("cascade: at fixed point (no new reductions)");
			} else {
				println!("cascade: {} step(s)", Steps.len());

				for Each in Steps {
					println!("  {}", Each);
				}
			}
		},

		crate::REPL::Commands::Form::Check => {
			let Filter = Words.get(1).cloned();

			let Diagnostics:Vec<_> = Store::Check::Run(&Path)?
				.into_iter()
				.filter(|Each| {
					match Filter {
						Some(Id) => Each.Check == Id,

						None => true,
					}
				})
				.collect();

			if Diagnostics.is_empty() {
				println!("ok: checks passed");
			} else {
				for Each in &Diagnostics {
					println!(
						"{}[{}]: {} at {}",
						Each.Severity.to_lowercase(),
						Each.Check,
						Each.Message,
						Each.Subject
					);
				}

				println!("{} diagnostic(s)", Diagnostics.len());
			}
		},

		crate::REPL::Commands::Form::Diagnostics => {
			let Rows = Store::Check::Read_Diagnostics(&Path)?;

			println!("{} diagnostic(s)", Rows.len());

			for Each in &Rows {
				println!(
					"{}[{}]: {} at {}",
					Each.Severity.to_lowercase(),
					Each.Check,
					Each.Message,
					Each.Subject
				);
			}
		},

		crate::REPL::Commands::Form::Reduction => {
			if Words.len() < 2 {
				println!("usage: reduction <reducer>");

				return Ok(());
			}

			let Rows:Vec<_> = Store::Reduction::Read(&Path)?
				.into_iter()
				.filter(|Each| Each.Reducer == Words[1])
				.collect();

			if Rows.is_empty() {
				println!(
					"reducer `{}` has no reduction yet (reducers)",
					Words[1]
				);
			}

			for Each in Rows.iter().rev().take(8) {
				let Short:String =
					Each.Output_Digest.chars().take(12).collect();

				println!(
					"{} #{} digest={} touches={} [{}]",
					Each.Reducer,
					Each.Seq,
					Short,
					Each.Touches.len(),
					Each.Touches
						.iter()
						.take(4)
						.cloned()
						.collect::<Vec<_>>()
						.join(", ")
				);
			}
		},

		crate::REPL::Commands::Form::Reductions => {
			let Rows = Store::Reduction::Read(&Path)?;

			println!("{} reduction(s)", Rows.len());

			for Each in Rows.iter().rev().take(12) {
				println!(
					"  {:<20} #{} {} touch(es) {}",
					Each.Reducer,
					Each.Seq,
					Each.Touches.len(),
					Each.Output_Digest.chars().take(12).collect::<String>()
				);
			}
		},

		crate::REPL::Commands::Form::Reducers => {
			let Rows = M!(Store::Reducer::Read(&Path) |> Default);

			for Each in Rows {
				println!(
					"{:<30} {:<10} {:<8} reads {:<64} writes {}",
					Each.Id,
					Each.Element,
					Each.Kind,
					Each.Reads.join(","),
					Each.Writes.join(",")
				);
			}
		},

		crate::REPL::Commands::Form::Feature => {
			if Words.len() < 2 {
				println!("usage: feature <id>");

				return Ok(());
			}

			let Rows = M!(Store::Feature::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.Id == Words[1]),
				One,
				{
					println!("feature `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			let Rails = M!(Store::Rail::Read(&Path) |> Default);

			let States:Vec<String> = One
				.Rails
				.iter()
				.map(|Rail| {
					let State = Rails
						.iter()
						.find(|Each| Each.Id == *Rail)
						.map(|Each| Each.State.clone())
						.unwrap_or_else(|| String::from("absent"));

					format!("{}={State}", Rail)
				})
				.collect();

			println!(
				"{} element={} capability={} reducer={} macro={} checks={} \
				 type={} rails=[{}]",
				One.Id,
				One.Element,
				One.Capability,
				One.Reducer,
				One.Macro,
				One.Checks.join(","),
				if One.Type.is_empty() { "hole" } else { &One.Type },
				States.join(", ")
			);
		},

		crate::REPL::Commands::Form::Features => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows = M!(Store::Feature::Read(&Path) |> Default);

			for Each in Rows {
				if !Filter.is_empty()
					&& !Each.Id.to_lowercase().contains(&Filter)
					&& !Each.Element.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"{:<16} {:<10} capability={} reducer={} macro={} \
					 checks={} type={} rails={}",
					Each.Id,
					Each.Element,
					Each.Capability,
					Each.Reducer,
					Each.Macro,
					Each.Checks.join(","),
					if Each.Type.is_empty() { "hole" } else { &Each.Type },
					Each.Rails.join(",")
				);
			}
		},

		crate::REPL::Commands::Form::Reduce => {
			if Words.len() < 2 {
				println!("usage: reduce <reducer> (reducers)");

				return Ok(());
			}

			match Store::Reducer::Run(&Path, Words[1]) {
				Ok(Message) => println!("{Message}"),

				Err(Why) => println!("refused: {Why}"),
			}
		},

		crate::REPL::Commands::Form::Manifest => {
			if Words.len() < 2 {
				println!("usage: manifest <composition>");

				return Ok(());
			}

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Composition = M!(Let_Some(
				Compositions.iter().find(|Each| Each.Id == Words[1]),
				Composition,
				{
					println!("composition `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			let (Rails, _) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Composition.Id,
				&[],
			)?;

			let Manifest = Store::Manifest::Derive_From_Rails(
				Composition,
				&Rails,
				&Capabilities,
				&Routes,
			);

			println!(
				"manifest {} · included {} forbidden {}",
				Manifest.Composition,
				Manifest.Included.len(),
				Manifest.Forbidden.len()
			);

			for Each in Manifest.Included.iter().take(8) {
				println!("  included  {Each}");
			}

			for Each in Manifest.Forbidden.iter().take(12) {
				println!("  forbidden {Each}");
			}
		},

		crate::REPL::Commands::Form::Diff => {
			let Active = Store::Selection::Active(&Path)?;

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Rails = M!(Store::Rail::Read(&Path) |> Default);

			let (Expected, _) = Store::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active.Composition,
				&Rails,
			)?;

			let mut Drift = 0;

			for One in &Expected {
				match Rails.iter().find(|Each| Each.Id == One.Id) {
					Some(Found) if Found.State == One.State => {},

					Some(Found) => {
						println!(
							"~ {} {} -> {}",
							One.Id, Found.State, One.State
						);

						Drift += 1;
					},

					None => {
						println!("+ {} {}", One.Id, One.State);

						Drift += 1;
					},
				}
			}

			let Manifests = M!(Store::Manifest::Read(&Path) |> Default);

			match Compositions.iter().find(|Each| Each.Id == Active.Composition)
			{
				Some(Composition) => {
					let (Fresh, _) = Store::Rail::Reduce(
						&Capabilities,
						&Compositions,
						&Routes,
						&Composition.Id,
						&[],
					)?;

					let Expected_Manifest = Store::Manifest::Derive_From_Rails(
						Composition,
						&Fresh,
						&Capabilities,
						&Routes,
					);

					match Manifests
						.iter()
						.find(|Each| Each.Composition == Composition.Id)
					{
						Some(Found) if *Found == Expected_Manifest => {},

						_ => {
							println!("~ manifest {} stale", Composition.Id);

							Drift += 1;
						},
					}
				},

				None => {},
			}

			let Stored = M!(Store::Keys::Read(&Path) |> Default);

			let Derived = M!(Store::Keys::Collect(&Path) |> Default);

			let Stored_Keys:std::collections::BTreeSet<String> =
				Stored.iter().map(|Each| Each.Key()).collect();

			let Derived_Keys:std::collections::BTreeSet<String> =
				Derived.iter().map(|Each| Each.Key()).collect();

			let Key_Drift =
				Stored_Keys.symmetric_difference(&Derived_Keys).count();

			if Key_Drift > 0 {
				println!("~ keys drift {} (missing or stale keys)", Key_Drift);

				Drift += Key_Drift;
			}

			println!("diff {}: {} drift(s)", Active.Composition, Drift);
		},

		crate::REPL::Commands::Form::Requirements => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows:Vec<_> = Store::Requirement::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty()
						|| Each.Element.to_lowercase().contains(&Filter)
						|| Each.Id.to_lowercase().contains(&Filter)
						|| Each.Status.to_lowercase().contains(&Filter)
				})
				.collect();

			println!("{} requirement(s)", Rows.len());

			for Each in &Rows {
				println!(
					"{:<32} {:<8} {:<24} {:<48} {}",
					Each.Id,
					Each.Status,
					Each.Predicate,
					Each.Subject,
					Each.Gate
				);
			}
		},

		crate::REPL::Commands::Form::Receipts => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows:Vec<_> = Store::Receipt::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty()
						|| Each.Element.to_lowercase().contains(&Filter)
						|| Each.Rule.to_lowercase().contains(&Filter)
						|| Each.Verdict.to_lowercase().contains(&Filter)
				})
				.collect();

			println!("{} receipt(s)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				let Short:String = Each.Output.chars().take(12).collect();

				println!(
					"{:<10} {:<32} {:<22} {:<12} {:<10} {}",
					Each.Element,
					Each.Id,
					Each.Rule,
					Short,
					Each.Verdict,
					Each.Gate
				);
			}
		},

		crate::REPL::Commands::Form::Selection => {
			let Rows = M!(Store::Selection::Read(&Path) |> Default);

			for Each in Rows {
				println!(
					"{} composition={} host={}",
					Each.Id, Each.Composition, Each.Host
				);
			}
		},

		crate::REPL::Commands::Form::Uses => {
			println!("{} use door(s)", 1);

			println!(
				"  {} → module Use_ast_grep crate={} tool={}",
				crate::Uses::Use_ast_grep::TOOL,
				crate::Uses::Use_ast_grep::CRATE,
				crate::Uses::Use_ast_grep::TOOL
			);
		},

		crate::REPL::Commands::Form::Needs => {
			let Rows = M!(Store::Need::Read(&Path) |> Default);

			println!("{} need(s)", Rows.len());

			for Each in &Rows {
				println!(
					"  {:<14} use={} reason={} gate={}",
					Each.Tool, Each.Use, Each.Reason, Each.Gate
				);
			}
		},

		crate::REPL::Commands::Form::Aliases => {
			for (Capability, Types) in Store::Feature::Type_Aliases {
				println!("{:<16} → {}", Capability, Types.join(", "));
			}
		},

		crate::REPL::Commands::Form::Type => {
			if Words.len() < 2 {
				println!("usage: type <Name>");

				return Ok(());
			}

			crate::Code::Eval(
				&Path,
				&format!("type {}", Words[1..].join(" ")),
				Watched,
			)?;
		},

		crate::REPL::Commands::Form::Walk => {
			if Words.len() < 2 {
				println!("usage: walk <Name>");

				return Ok(());
			}

			crate::Code::Eval(
				&Path,
				&format!("walk {}", Words[1..].join(" ")),
				Watched,
			)?;
		},

		crate::REPL::Commands::Form::Statefamilies => {
			let Filter =
				M!(Words.get(1).map(|Each| Each.to_lowercase()) |> Default);

			let mut Count = 0usize;

			for Each in Store::StateFamily::Read(&Path)? {
				let Haystack =
					format!("{} {}", Each.Name, Each.Module).to_lowercase();

				if Filter.is_empty() || Haystack.contains(&Filter) {
					Count += 1;

					println!(
						"{} {}:{} [{}]",
						Each.Name,
						Each.Module,
						Each.Line,
						Each.Members.join(",")
					);
				}
			}

			println!("{Count} state family(ies)");
		},

		crate::REPL::Commands::Form::Events => {
			let Filter =
				M!(Words.get(1).map(|Each| Each.to_lowercase()) |> Default);

			let mut Count = 0usize;

			for Each in Store::Event::Read(&Path)? {
				if Filter.is_empty()
					|| Each.Service.to_lowercase().contains(&Filter)
				{
					Count += 1;

					println!(
						"{} {}:{} {}",
						Each.Service, Each.Name, Each.Module, Each.Line
					);
				}
			}

			println!("{Count} event(s)");
		},

		crate::REPL::Commands::Form::Notice => {
			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			let Root = M!(Let_Some(Root, Root, {
				println!("notice: store path has no Land root");

				return Ok(());
			}));

			let Filter = Words.get(1).map(|Each| Each.to_lowercase());

			for (Element, Need) in Notices(&Root) {
				match &Filter {
					Some(Want) => {
						if !Element.to_lowercase().contains(Want) {
							continue;
						}
					},

					None => {},
				}

				let Borrowed:Vec<Store::Poll::Need> = Need
					.iter()
					.map(|(From, Kind)| {
						Store::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:"",
						}
					})
					.collect();

				let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
					Ok(One) if One.Ready => String::from("Ready"),

					Ok(One) => format!("Waiting: {}", One.Waiting.join(", ")),

					Err(Why) => format!("refused: {Why}"),
				};

				let List = Need
					.iter()
					.map(|(From, Kind)| format!("{From}/{Kind}"))
					.collect::<Vec<_>>()
					.join(", ");

				println!("{Element} needs=[{List}] {Verdict}");
			}
		},

		crate::REPL::Commands::Form::Chain => {
			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			match Root {
				Some(Root) => {
					for (Element, Need) in Notices(&Root) {
						let Borrowed:Vec<Store::Poll::Need> = Need
							.iter()
							.map(|(From, Kind)| {
								Store::Poll::Need {
									From:From.as_str(),

									Kind:Kind.as_str(),

									Variant:"",
								}
							})
							.collect();

						let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
							Ok(One) if One.Ready => String::from("Ready"),

							Ok(One) => {
								format!("Waiting: {}", One.Waiting.join(", "))
							},

							Err(Why) => format!("refused: {Why}"),
						};

						let List = Need
							.iter()
							.map(|(From, Kind)| format!("{From}/{Kind}"))
							.collect::<Vec<_>>()
							.join(", ");

						println!("{Element} -> [{List}] : {Verdict}");
					}
				},

				None => {},
			}
		},

		crate::REPL::Commands::Form::Env => {
			let Filter =
				M!(Words.get(1).map(|Each| Each.to_lowercase()) |> Default);

			let mut Count = 0usize;

			for Each in Store::Env::Read(&Path)? {
				if Filter.is_empty()
					|| Each.Key.to_lowercase().contains(&Filter)
				{
					Count += 1;

					println!(
						"{} [{}] = {} {} {}",
						Each.Key,
						Each.Profiles.join(","),
						Each.Value,
						Each.Verdict,
						Each.Reader
					);
				}
			}

			println!("{Count} env key(s)");
		},

		crate::REPL::Commands::Form::Rounds => {
			for Each in Store::Round::Read(&Path)? {
				let Input:String = Each.Input.chars().take(12).collect();

				let State:String = Each.State.chars().take(12).collect();

				println!(
					"round {} input={Input} state={State} settled={}",
					Each.Round, Each.Settled
				);
			}
		},

		crate::REPL::Commands::Form::Explore => {
			let Root = Path
				.parent()
				.and_then(|Each| Each.parent())
				.map(|Each| Each.to_path_buf());

			match Root {
				Some(Root) => {
					for (Element, Need) in Notices(&Root) {
						let Borrowed:Vec<Store::Poll::Need> = Need
							.iter()
							.map(|(From, Kind)| {
								Store::Poll::Need {
									From:From.as_str(),

									Kind:Kind.as_str(),

									Variant:"",
								}
							})
							.collect();

						let Verdict = match Store::Poll::Fn(&Path, &Borrowed) {
							Ok(One) if One.Ready => String::from("Ready"),

							Ok(One) => {
								format!("Waiting: {}", One.Waiting.join(", "))
							},

							Err(Why) => format!("refused: {Why}"),
						};

						let List = Need
							.iter()
							.map(|(From, Kind)| format!("{From}/{Kind}"))
							.collect::<Vec<_>>()
							.join(", ");

						println!("{Element} -> [{List}] : {Verdict}");
					}
				},

				None => {},
			}

			let Row = Store::Round::Advance(&Path)?;

			let Input:String = Row.Input.chars().take(12).collect();

			let State:String = Row.State.chars().take(12).collect();

			println!(
				"round {} input={Input} state={State} settled={}",
				Row.Round, Row.Settled
			);
		},

		crate::REPL::Commands::Form::References => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Reference::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if &Each.Family != Filter {
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} {} [{}] family={}",
					Each.Id,
					Each.Source,
					Each.Concepts.join(","),
					Each.Family
				);
			}
		},

		crate::REPL::Commands::Form::Reference => {
			let Id = M!(Let_Some(Words.get(1), Id, {
				println!("usage: reference <id>");

				return Ok(());
			}));

			match Store::Reference::Read(&Path)?
				.into_iter()
				.find(|Each| Each.Id == *Id)
			{
				Some(Each) => {
					println!(
						"{} source={} concepts={} family={}",
						Each.Id,
						Each.Source,
						Each.Concepts.join(", "),
						Each.Family
					)
				},

				None => println!("reference: '{Id}' is absent"),
			}
		},

		crate::REPL::Commands::Form::Families => {
			for One in Store::Family::All() {
				let Mode = match One.Keys {
					Store::Family::Keys_Mode::Full => "Full",

					Store::Family::Keys_Mode::Summary => "Summary",

					Store::Family::Keys_Mode::None => "None",
				};

				println!(
					"{} title={} rows={} keys={Mode}",
					One.Name,
					One.Title,
					(One.Count)(&Path).unwrap_or(0)
				);
			}
		},

		crate::REPL::Commands::Form::Family => {
			let Name = M!(Let_Some(Words.get(1), Name, {
				println!("usage: family <Name>");

				return Ok(());
			}));

			match Store::Family::All()
				.iter()
				.find(|Each| Each.Name == &Name[..])
			{
				Some(One) => {
					let Mode = match One.Keys {
						Store::Family::Keys_Mode::Full => "Full",

						Store::Family::Keys_Mode::Summary => "Summary",

						Store::Family::Keys_Mode::None => "None",
					};

					println!(
						"family {} schema={} title={} check={} keys={Mode} \
						 rows={}",
						One.Name,
						One.Schema,
						One.Title,
						One.Check,
						(One.Count)(&Path).unwrap_or(0)
					);

					println!("  subject: {}", One.Subject);

					println!("  fields: {}", One.Fields.join(", "));

					println!("  reads: {}", One.Reads.join(", "));

					println!("  message: {}", One.Message);
				},

				None => println!("family: '{Name}' is unknown"),
			}
		},

		crate::REPL::Commands::Form::Machine => Machine(&Path, &Words)?,

		crate::REPL::Commands::Form::Plans => {
			for Each in Store::Plan::Read(&Path)? {
				println!(
					"{:<16} {:<24} {} {}",
					Each.Id, Each.Schema, Each.Digest, Each.Revision
				);
			}
		},

		crate::REPL::Commands::Form::Changes => {
			let Filter = M!(Words.get(1).copied() |> Default);

			let Rows:Vec<Store::Change::Type> = Store::Change::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty() || Each.Path.starts_with(Filter)
				})
				.collect();

			println!("{} change(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<48} {} {}",
					Each.Path, Each.Predicate, Each.Verdict
				);
			}
		},

		crate::REPL::Commands::Form::Code => {
			println!("code mode: enter `code` or use `: <command>`");
		},

		crate::REPL::Commands::Form::Abilities
		| crate::REPL::Commands::Form::Hole
		| crate::REPL::Commands::Form::Land
		| crate::REPL::Commands::Form::Meaning
		| crate::REPL::Commands::Form::Member
		| crate::REPL::Commands::Form::Schema
		| crate::REPL::Commands::Form::When => {
			println!("unknown command `{}`; type `help`", Words[0]);
		},
	}

	Ok(())
}

pub(crate) mod Commands {
	StoreNotice::Emergent! {
		Closed_Forms {
			Observe(
				"state" => "counts for every family",

				"inventory" => "what VSCode exposes (derived facts) vs what Land implements (routes/capabilities/features)",

				"ipc" => "IPC surface: channels, proxies, services, routes",

				"errors" => "tailored error contracts per boundary (id, kind, code, when, recovery), optional exact id",

				"position" => "derived position: derived vs modelled vs implemented per family",

				"exits" => "terminal states: every exit boundary with owner, kind, trigger, code",

				"terminal" => "one terminal state: terminal <id>",

				"capabilities" => "Capability rows (compiled/feature/tokens), optional filter",

				"capability" => "one capability with its rail state, flag and subscription",

				"trees" => "derived source trees: id, element, counts, prefixes (optional filter)",

				"tree" => "one source tree: tree <id>",

				"adapters" => "Adapter rows: id, element, root, gate",

				"adapter" => "one adapter: adapter <id>",

				"candidates" => "Candidate rows: id, subject, kind, status, gate (optional filter)",

				"candidate" => "one candidate: candidate <id>",

				"tools" => "Tool rows: id, digest, reads, writes, gate",

				"tool" => "one tool: tool <id>",

				"sessions" => "Session rows: id, started, ended, revision, selection",

				"session" => "one session: session <id>",

				"turns" => "Turn rows: session, seq, side, form, digests (optional session filter)",

				"factkinds" => "FactKind rows: id, node, callee, arg, fields, claimed",

				"mined" => "Mined motif rows: motif, count, modules, sample, claimed",

				"ports" => "Port rows: lifecycle port hooks, contract and attached machine",

				"port" => "one port with its derived machine transitions: port <id>",

				"propose" => "append a Proposed candidate: propose <id> <subject> <kind> <gate>",

				"claim" => "mark a mined motif claimed: claim <motif>",

				"review" => "review worklist: proposed candidates and unclaimed mined motifs",

				"admit" => "admit a candidate: admit <id>",

				"refuse" => "refuse a candidate: refuse <id>",

				"retire" => "retire a candidate: retire <id>",

				"corpus" => "one session's turns as JSONL (redacted corpus export): corpus <session>",

				"replayturns" => "re-execute a recorded session's model turns and compare digests: replayturns <session>",

				"compositions" => "Composition rows",

				"routes" => "Route rows",

				"route" => "one route with its rail state",

				"manifests" => "Manifest rows",

				"manifest" => "expected manifest from rails (included/forbidden)",

				"commands" => "derived VSCode commands (optional substring)",

				"services" => "derived VSCode services",

				"service" => "one service (symbol, side, dependents, module:line)",

				"channels" => "derived VSCode channels",

				"channel" => "one channel (service, side, module:line)",

				"conditions" => "derived VSCode conditions",

				"proxies" => "derived VSCode proxies",

				"proxy" => "one proxy (interface, side, module:line)",

				"schemas" => "derived VSCode declarations",

				"machines" => "Machine transitions",

				"statefamilies" => "StateFamily rows: name, module:line, members (optional filter)",

				"events" => "Event rows: service, name, module:line (optional service filter)",

				"notice" => "Notice! declarations: element, needs, readiness (optional element filter)",

				"chain" => "the Rest -> Sky -> Mountain notice chain with readiness",

				"env" => "Env rows: key, profiles, value (optional key filter)",

				"rounds" => "Round rows: round, input digest, state hash, settled",

				"explore" => "poll every Notice, then run one round (Round::Advance)",

				"references" => "Reference rows: id, source, concepts, family (optional family filter)",

				"families" => "every family descriptor: name, title, rows, keys mode",

				"family" => "one family descriptor: family <Name>",

				"reference" => "one Reference row: reference <id>",

				"subscriptions" => "Subscription rows",

				"touches" => "rail touch journal",

				"emulate" => "cfg flags + route rails the build would use",

				"reducers" => "Reducer rows (id, element, kind, reads, writes)",

				"features" => "Feature rows, optional filter",

				"feature" => "one feature with its rails resolved to states",

				"code" => "code mode: chain REPL commands with `;`; `abilities` reads the registry dynamically",

				"type" => "one VSCode declaration (members, extends, holes)",

				"aliases" => "capability -> VSCode type aliases used by feature derivation",

				"needs" => "Need rows: tool -> single Use door, reason, gate",

				"uses" => "sealed Use! wrapper modules (the only door to a tool)",

				"walk" => "meaning walk over Schema (type -> members/extends -> types)",

				"selection" => "Selection rows (active composition, destination)",

				"diff" => "rails + manifest + keys drift against the reducer",

				"checks" => "Check rows (id, severity, subject, message)",

				"diagnostics" => "last diagnostics",

				"reductions" => "reducer event journal",

				"reduction" => "reductions for one reducer (seq, digest, touches)",

				"requirements" => "Requirement rows, optional filter",

				"receipts" => "Receipt rows, optional filter",

				"keys" => "Keys rows (derived key space: families + counts)",

				"key" => "keys whose id contains the needle (any family)",

				"eval" => "the value behind a key: Element[/family] or Family/Id",

				"holes" => "unresolved model items: type holes, stub routes, uncompiled capabilities",

				"plans" => "Plan rows",

				"changes" => "Change journal (optional path prefix)",

				"boundary" => "one service boundary: channels, proxies, schemas, holes",

				"decisions" => "decision records (id, kind, subject, gate, why), optional filter",

				"derived" => "derived families and the derivation that owns each",

				"extensions" => "extension points (id, owner, module:line)",

				"keybindings" => "keybindings (command, key, when, platform, module:line), optional command filter",

				"menus" => "menu items (command, group, when, module:line), optional command filter",

				"query" => "query graph views: digests, memo",

				"replay" => "replay inputs and state digest",

				"substitutions" => "substitution records (boundary, contract, impl, verification, retired), optional filter",

				"watch" => "new store rows since the last watch",

				"help" => "this table",

				"quit" => "leave the REPL",

				"exit" => "leave the REPL",
			),

			Reduce(
				"rails" => "reduce rails for the active selection (writes rails + touches)",

				"select" => "switch the active composition, reduce rails",

				"advance" => "pure machine advance",

				"machine" => "machine add <machine> <from> <event> <to> <guard>",

				"reduce" => "run a registered reducer (Reducer::Run)",

				"cascade" => "run reducers to fixed point in dependency order derived from the Reducer graph",

				"check" => "run the checks, or one check by id: check [id]",
			),

			Write(
			),

			Code(
				"member" => "one member of a declaration: member <Type>.<Name>",

				"hole" => "typed hole: candidate declarations for a partial name",

				"schema" => "list matching declarations (kind, name, module:line)",

				"meaning" => "what a TypeScript snippet declares and whether VSCode has it",

				"when" => "our own syntax: when(\"flag\") -> rail state + subscription",

				"land" => "our own syntax: Rust items + every when(...) flag resolved",

				"abilities" => "every REPL command and code form, read dynamically from the registry",
			),
		}
	}
}

/// The Notice! declarations in Element/*/Source/Library.rs: (Element, needs).
fn Notices(Root:&std::path::Path) -> Vec<(String, Vec<(String, String)>)> {
	let mut Out:Vec<(String, Vec<(String, String)>)> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Element")) else {
		return Out;
	};

	for Entry in Entries.flatten() {
		let Current = Entry
			.path()
			.join("Configuration")
			.join("Source")
			.join("Library.rs");

		let At = if Current.is_file() {
			Current
		} else {
			Entry.path().join("Source").join("Library.rs")
		};

		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Start = M!(Let_Some(Text.find("StoreNotice::Notice!"), Start, {
			continue;
		}));

		let Rest = &Text[Start..];

		let End = M!(Let_Some(Rest.find('}'), End, {
			continue;
		}));

		let Block = &Rest[..End];

		let Element = M!(Block
			.find("Element:")
			.and_then(|Open| {
				let After = &Block[Open + "Element:".len()..];

				let First = After.find('"')?;

				let Last = After[First + 1..].find('"')?;

				Some(After[First + 1..First + 1 + Last].to_string())
			})
			|> Default);

		if Element.is_empty() {
			continue;
		}

		let mut Need:Vec<(String, String)> = Vec::new();

		match Block.find("Needs:") {
			Some(Open) => {
				let Inside = &Block[Open..];

				match Inside.find(']') {
					Some(Close) => {
						let mut List = &Inside[..Close];

						while let Some(Paren) = List.find('(') {
							let After = &List[Paren + 1..];

							let Comma = M!(Let_Some(After.find(','), Comma, {
								break;
							}));

							let From = After[..Comma]
								.trim()
								.trim_matches('"')
								.to_string();

							let After_From = &After[Comma + 1..];

							let Close_Paren = M!(Let_Some(
								After_From.find(')'),
								Close_Paren,
								{
									break;
								}
							));

							let Kind = After_From[..Close_Paren]
								.trim()
								.trim_matches('"')
								.to_string();

							Need.push((From, Kind));

							List = &After_From[Close_Paren..];
						}
					},

					None => {},
				}
			},

			None => {},
		}

		Out.push((Element, Need));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}

fn Help() {
	print!("{}", Commands::Help());
}

fn State(Path:&std::path::Path) -> Result<(), String> {
	let mut Parts:Vec<String> = Vec::new();

	for One in Store::Family::All() {
		let Count = (One.Count)(Path).unwrap_or(0);

		Parts.push(format!("{} {}", One.Name, Count));
	}

	println!("{}", Parts.join(" "));

	Ok(())
}

fn List_Commands(
	Path:&std::path::Path,

	Filter:Option<&str>,
) -> Result<(), String> {
	let Rows = Store::Command::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.Id.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} command(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<48} {:<8} {}:{}",
			Each.Id,
			Each.Side,
			Each.Module,
			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

fn List_Services(
	Path:&std::path::Path,

	Filter:Option<&str>,
) -> Result<(), String> {
	let Rows = Store::Service::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.Id.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} service(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<40} {:<10} {:<8} {}",
			Each.Id, Each.Symbol, Each.Side, Each.Module
		);
	}

	Ok(())
}

fn Machine(Path:&std::path::Path, Words:&[&str]) -> Result<(), String> {
	if Words.get(1) != Some(&"add") {
		println!("usage: machine add <machine> <from> <event> <to> <guard>");

		return Ok(());
	}

	if Words.len() < 7 {
		println!("usage: machine add <machine> <from> <event> <to> <guard>");

		return Ok(());
	}

	let mut Rows = Store::Machine::Read(Path)?;

	let One = Store::Machine::Type {
		Machine:Words[2].to_string(),

		From:Words[3].to_string(),

		Event:Words[4].to_string(),

		To:Words[5].to_string(),

		Guard:Words[6].to_string(),
	};

	Rows.retain(|Each| Each.Key() != One.Key());

	Rows.push(One.clone());

	let Count = Store::Machine::Write(Path, &Rows)?;

	println!(
		"machine added: {} --{}--> {} (guard {}) · {} transition(s)",
		One.Machine, One.Event, One.To, One.Guard, Count
	);

	Ok(())
}
