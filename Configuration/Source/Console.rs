//! # Console: the live Console over the Knowledge store
//!
//! ## Contract
//!
//! - `Fn(Store: Option<String>) -> Result<(), String>`: runs the line-oriented
//!   Console over the store at `Store`, or `Target/Knowledge.redb` under the
//!   resolved Land root, until `quit`, `exit`, EOF or a failed command.
//! - `Dispatch(Path, Words, Watched) -> Result<(), String>`: classifies one
//!   line through `Commands::Classify` and prints the command's answer.
//! - `Condense::Fn(Store, Element, Predicate) -> Result<(), String>`: runs the
//!   projector and records one `Change` row for each projection file under the
//!   Land root whose digest changed.
//! - `Commands`: the closed command-form grammar and the `help` table.
//! - `MUST` pass every dispatched line through `Store::Turn::Record`
//!   (mechanism: the call in `Fn`; its error is discarded).
//! - `MUST NOT` add a Console command for `publish`, `run publish`,
//!   `telemetry`, `digest`, `verify`, `condense` or `project`; those stay
//!   internal (mechanism: the closed `Commands::Closed_Forms!` grammar). `land`
//!   is a code form, not a Console command.
//! - Refuses an unknown command by printing a hint to `help` and returning
//!   `Ok(())` (mechanism: `Commands::Classify` returning `None` and the match
//!   arm in `Dispatch`).
//! - Refuses a failed command by returning `Err(String)` from `Fn`, which ends
//!   the session (mechanism: `Result` and the match on `Outcome`).
//!
//! ## Limits
//!
//! - Does not use the network or Docker.
//! - Does not run a process except the Rest binary, for the `Rest/Scan` and
//!   `Rest/Model` reducers.
//! - Does not access files beyond the store path, the Land root and the
//!   `Model/*.md` projections `Condense` snapshots and rewrites.
//! - Does not make `advance` write a machine state: it reports the derived
//!   transition; `rail` writes a rail and `machine add` writes a transition.
//! - Does not reject a malformed `machine add` with an error: it prints the
//!   expected shape and writes nothing.
//! - Does not guarantee the `Turn` row is stored: the record call's error is
//!   discarded.
//!
//! Cohesive mechanism: `Fn`, `Dispatch`, `Commands`, `Condense` and the
//! private section helpers all serve the one Console session over the store.

use std::{
	io::{BufRead, Write},
	path::PathBuf,
};

use bbtree::unsync::BBTreeMap;

pub mod Condense {
	//! # Console::Condense: one deliberate pass - regenerate and record (internal)
	//!
	//! ## Contract
	//!
	//! - `Fn(Store, Element, Predicate) -> Result<(), String>`: runs
	//!   `Store::Projector::Fn` for `Element` and appends a `Store::Change` row
	//!   for every returned file under the Land root whose digest differs from
	//!   the snapshot taken before the run.
	//! - `MUST` write no `Change` row for an unchanged file (mechanism: the
	//!   `Before` digest comparison in `Fn`).
	//! - Refuses a failed projection or row write with `Err(String)`
	//!   (mechanism: `Result` and `?`).
	//!
	//! ## Limits
	//!
	//! - Does not scan the work tree: `Snapshot` digests only `Model/*.md`
	//!   files under the target before the run, and only files the projector
	//!   returns are compared.
	//! - Does not expose a Console command; condensing is an internal pass.

	use std::path::{Path, PathBuf};

	use bbtree::unsync::BBTreeMap;

	/// Regenerate `Element`'s projections, record the changed ones.
	///
	/// # Errors
	///
	/// Returns `Err` when the Land root cannot be resolved, the projector fails
	/// or a `Change` row cannot be written.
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

			let Text = M!(Take_Ok_Or(
				std::fs::read_to_string(&Key),
				Each,
				_,
				continue
			));

			let After = Projective::File::Digest_Of(&Text);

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
				"Projective::File::Gate",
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

					Out.insert(Key, Projective::File::Digest_Of(&Text));
				},

				Err(_) => {},
			}
		}
	}
}

/// Resolve the store path: the explicit argument, or `Target/Knowledge.redb`
/// under the Land root.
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

/// Run the Console until `quit`, `exit`, EOF or a failed command.
///
/// # Errors
///
/// Returns `Err` when the store path cannot be resolved or a dispatched
/// command fails; the failed command ends the session.
pub fn Fn(Store:Option<String>) -> Result<(), String> {
	let Path = Store_Path(Store)?;

	println!("Land Console - store {}", Path.display());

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

		let Read = M!(Take_Ok_Or(Input.read_line(&mut Line), Value, _, break));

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

/// Classify one Console line and print the command's answer.
///
/// `Watched` is the number of `Change` rows the `watch` command has already
/// printed; the command advances it.
///
/// # Errors
///
/// Returns `Err` when the dispatched store read or write fails.
pub(crate) fn Dispatch(
	Path:&std::path::Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {
	let Form =
		M!(Take_Some_Or(crate::Console::Commands::Classify(Words[0]), Each, {
			println!("unknown command `{}`; type `help`", Words[0]);

			return Ok(());
		}));

	match Form {
		crate::Console::Commands::Form::Quit
		| crate::Console::Commands::Form::Exit => return Ok(()),

		crate::Console::Commands::Form::Help => Help(),

		crate::Console::Commands::Form::Watch => {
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

		crate::Console::Commands::Form::Exits => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows = M!(Store::Terminal::Read(&Path) |> Default);

			println!("{} terminal(s)", Rows.len());

			for Each in &Rows {
				if !Filter.is_empty()
					&& !Each.ID.to_lowercase().contains(&Filter)
					&& !Each.Owner.to_lowercase().contains(&Filter)
					&& !Each.Kind.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"  {:<24} {:<9} {:<9} {}  code={}",
					Each.ID, Each.Owner, Each.Kind, Each.Trigger, Each.Code
				);
			}
		},

		crate::Console::Commands::Form::Terminal => {
			if Words.len() < 2 {
				println!("usage: terminal <id>");

				return Ok(());
			}

			let Rows = M!(Store::Terminal::Read(&Path) |> Default);

			match Rows.iter().find(|Each| Each.ID == Words[1]) {
				Some(One) => {
					println!(
						"{} owner={} kind={} trigger={} code={} cleanup={} \
						 gate={}",
						One.ID,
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

		crate::Console::Commands::Form::Errors => {
			let Filter = Words.get(1).cloned();

			let Rows:Vec<_> = M!(Store::Error::Read(&Path) |> Default)
				.into_iter()
				.filter(|Each| {
					match Filter {
						Some(ID) => Each.ID == ID,

						None => true,
					}
				})
				.collect();

			println!("{} error contract(s)", Rows.len());

			for Each in &Rows {
				println!(
					"  {:<28} {:<14} {:<8} {}  when={} recovery={}",
					Each.ID,
					Each.Boundary,
					Each.Kind,
					Each.Code,
					Each.When,
					Each.Recovery
				);
			}
		},

		crate::Console::Commands::Form::IPC => {
			let Channels = M!(crate::Build::Facts::Read(&Path, "channels", Store::Channel::Read) |> Default);

			let Proxies = M!(crate::Build::Facts::Read(&Path, "proxies", Store::Proxy::Read) |> Default);

			let Services = M!(crate::Build::Facts::Read(&Path, "services", Store::Service::Read) |> Default);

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
					Each.ID, Each.Interface, Each.Side
				);
			}
		},

		crate::Console::Commands::Form::Position => {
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

			let Commands = M!(crate::Build::Facts::Read(&Path, "commands", Store::Command::Read) |> Default).len();

			let Services = M!(crate::Build::Facts::Read(&Path, "services", Store::Service::Read) |> Default).len();

			let Channels = M!(crate::Build::Facts::Read(&Path, "channels", Store::Channel::Read) |> Default).len();

			let Proxies = M!(crate::Build::Facts::Read(&Path, "proxies", Store::Proxy::Read) |> Default).len();

			let Schemas = M!(crate::Build::Facts::Read(&Path, "schemas", Store::Schema::Read) |> Default).len();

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

		crate::Console::Commands::Form::Inventory => {
			let Commands = M!(crate::Build::Facts::Read(&Path, "commands", Store::Command::Read) |> Default).len();

			let Services = M!(crate::Build::Facts::Read(&Path, "services", Store::Service::Read) |> Default).len();

			let Channels = M!(crate::Build::Facts::Read(&Path, "channels", Store::Channel::Read) |> Default).len();

			let Schemas = M!(crate::Build::Facts::Read(&Path, "schemas", Store::Schema::Read) |> Default).len();

			let Proxies = M!(crate::Build::Facts::Read(&Path, "proxies", Store::Proxy::Read) |> Default).len();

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

		crate::Console::Commands::Form::State => State(&Path)?,

		crate::Console::Commands::Form::Capabilities => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			for Each in Store::Capability::Read(&Path)? {
				if !Filter.is_empty()
					&& !Each.ID.to_lowercase().contains(&Filter)
					&& !Each.Feature.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"{:<16} compiled={} feature={} tokens={}",
					Each.ID,
					Each.Compiled,
					Each.Feature,
					Each.Tokens.len()
				);
			}
		},

		crate::Console::Commands::Form::Propose => {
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
					let Keys = Store::Reducer::Run(&Path, "Key::Collect")
						.unwrap_or_else(|Why| Why);

					println!(
						"candidate {} status={} {Keys}",
						One.ID, One.Status
					);
				},

				Err(Why) => println!("{Why}"),
			}
		},

		crate::Console::Commands::Form::Claim => {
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

		crate::Console::Commands::Form::Ports => {
			let Rows = M!(Store::Port::Read(&Path) |> Default);

			println!("{} port(s)", Rows.len());

			for Each in Rows {
				println!(
					"{} hooks={} machine={} contract={}",
					Each.ID,
					Each.Hooks.join(","),
					Each.Lifecycle,
					Each.Contract
				);
			}
		},

		crate::Console::Commands::Form::Port => {
			if Words.len() < 2 {
				println!("usage: port <id>");

				return Ok(());
			}

			let Rows = M!(Store::Port::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
				One,
				{
					println!("port `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} hooks={} machine={} contract={}",
				One.ID,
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

		crate::Console::Commands::Form::Review => {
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
					Each.ID, Each.Kind, Each.Score, Each.Subject, Each.Gate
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

		crate::Console::Commands::Form::Admit
		| crate::Console::Commands::Form::Refuse
		| crate::Console::Commands::Form::Retire => {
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
						One.ID, One.Status, One.Tool, One.Input
					)
				},

				Err(Why) => println!("{Why}"),
			}
		},

		crate::Console::Commands::Form::Corpus => {
			if Words.len() < 2 {
				println!("usage: corpus <session>");

				return Ok(());
			}

			match Store::Turn::Export(&Path, Words[1]) {
				Ok(Text) => print!("{Text}"),

				Err(Why) => println!("{Why}"),
			}
		},

		crate::Console::Commands::Form::Replayturns => {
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

		crate::Console::Commands::Form::Candidates => {
			let Filter = Words.get(1).cloned();

			let Rows = M!(Store::Candidate::Read(&Path) |> Default);

			println!("{} candidate(s)", Rows.len());

			for Each in Rows.iter().filter(|Each| {
				match &Filter {
					Some(Needle) => {
						Each.Subject.contains(&Needle[..])
							|| Each.ID.contains(&Needle[..])
					},

					None => true,
				}
			}) {
				println!(
					"{:<28} status={:<8} kind={:<8} subject={} gate={}",
					Each.ID, Each.Status, Each.Kind, Each.Subject, Each.Gate
				);
			}
		},

		crate::Console::Commands::Form::Candidate => {
			if Words.len() < 2 {
				println!("usage: candidate <id>");

				return Ok(());
			}

			let Rows = M!(Store::Candidate::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
				One,
				{
					println!("candidate `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} status={} kind={} subject={} score={} why={} evidence={} \
				 gate={} tool={} input={} output={}",
				One.ID,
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

		crate::Console::Commands::Form::Tools => {
			let Rows = M!(Store::Tool::Read(&Path) |> Default);

			println!("{} tool(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<24} digest={} reads={} writes={} gate={}",
					Each.ID,
					Each.Digest,
					Each.Reads.join(","),
					Each.Writes.join(","),
					Each.Gate
				);
			}
		},

		crate::Console::Commands::Form::Tool => {
			if Words.len() < 2 {
				println!("usage: tool <id>");

				return Ok(());
			}

			let Rows = M!(Store::Tool::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
				One,
				{
					println!("tool `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} digest={} reads={} writes={} gate={}",
				One.ID,
				One.Digest,
				One.Reads.join(","),
				One.Writes.join(","),
				One.Gate
			);
		},

		crate::Console::Commands::Form::Sessions => {
			let Rows = M!(Store::Session::Read(&Path) |> Default);

			println!("{} session(s)", Rows.len());

			for Each in Rows {
				println!(
					"{} started={} ended={} revision={} selection={}",
					Each.ID,
					Each.Started,
					Each.Ended,
					Each.Revision,
					Each.Selection
				);
			}
		},

		crate::Console::Commands::Form::Session => {
			if Words.len() < 2 {
				println!("usage: session <id>");

				return Ok(());
			}

			let Rows = M!(Store::Session::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
				One,
				{
					println!("session `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} started={} ended={} revision={} selection={}",
				One.ID, One.Started, One.Ended, One.Revision, One.Selection
			);
		},

		crate::Console::Commands::Form::Turns => {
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

		crate::Console::Commands::Form::Factkinds => {
			let Rows = M!(Store::FactKind::Read(&Path) |> Default);

			println!("{} fact kind(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<24} node={} callee={} arg={} fields={} claimed={}",
					Each.ID,
					Each.Node,
					Each.Callee,
					Each.Arg,
					Each.Field.join(","),
					Each.Claimed
				);
			}
		},

		crate::Console::Commands::Form::Mined => {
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

		crate::Console::Commands::Form::Trees => {
			let Filter = Words.get(1).cloned();

			let Rows = M!(Store::Tree::Read(&Path) |> Default);

			println!("{} tree(s)", Rows.len());

			for Each in Rows.iter().filter(|Each| {
				match &Filter {
					Some(Needle) => Each.ID.contains(&Needle[..]),

					None => true,
				}
			}) {
				println!(
					"{:<24} element={:<8} services={} schemas={} commands={} \
					 prefixes={}",
					Each.ID,
					Each.Element,
					Each.Services,
					Each.Schemas,
					Each.Commands,
					Each.Prefixes.join(",")
				);
			}
		},

		crate::Console::Commands::Form::Tree => {
			if Words.len() < 2 {
				println!("usage: tree <id>");

				return Ok(());
			}

			let Rows = M!(Store::Tree::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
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
				One.ID,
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

		crate::Console::Commands::Form::Adapters => {
			let Rows = M!(Store::Adapter::Read(&Path) |> Default);

			println!("{} adapter(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<24} element={:<8} root={} gate={}",
					Each.ID, Each.Element, Each.Root, Each.Gate
				);
			}
		},

		crate::Console::Commands::Form::Adapter => {
			if Words.len() < 2 {
				println!("usage: adapter <id>");

				return Ok(());
			}

			let Rows = M!(Store::Adapter::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
				One,
				{
					println!("adapter `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			println!(
				"{} element={} root={} phases={} derive={} gate={} metric={} \
				 apply={}",
				One.ID,
				One.Element,
				One.Root,
				One.Phases.join(","),
				One.Derive,
				One.Gate,
				One.Metric,
				One.Apply
			);
		},

		crate::Console::Commands::Form::Capability => {
			if Words.len() < 2 {
				println!("usage: capability <id>");

				return Ok(());
			}

			let Rows = Store::Capability::Read(&Path)?;

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
				One,
				{
					println!("capability `{}` is absent", Words[1]);

					return Ok(());
				}
			));

			let Rail = M!(Store::Rail::Read(&Path) |> Default);

			let State = Rail
				.iter()
				.find(|Each| Each.ID == format!("Capability/{}", One.ID))
				.map(|Each| Each.State.clone())
				.unwrap_or_else(|| String::from("absent"));

			let Flag = Compositional::Cfg::Capability_Name(&One.Feature);

			let Subscribed = M!(Store::Subscription::Read(&Path) |> Default)
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag);

			println!(
				"{} provided_by={} compiled={} feature={} rail={} flag={} \
				 subscribed={} tokens={}",
				One.ID,
				One.Provided_By,
				One.Compiled,
				One.Feature,
				State,
				Flag,
				Subscribed,
				One.Tokens.join(",")
			);
		},

		crate::Console::Commands::Form::Compositions => {
			for Each in Store::Composition::Read(&Path)? {
				println!("{:<16} {}", Each.ID, Each.Capabilities.join(", "));
			}
		},

		crate::Console::Commands::Form::Route => {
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
				.find(|Each| Each.ID == format!("Route/{}", One.Command))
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

		crate::Console::Commands::Form::Routes => {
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

		crate::Console::Commands::Form::Manifests => {
			for Each in Store::Manifest::Read(&Path)? {
				println!(
					"{:<16} included {} forbidden {}",
					Each.Composition,
					Each.Included.len(),
					Each.Forbidden.len()
				);
			}
		},

		crate::Console::Commands::Form::Commands => {
			List_Commands(&Path, Words.get(1).copied())?
		},

		crate::Console::Commands::Form::Service => {
			if Words.len() < 2 {
				println!("usage: service <id>");

				return Ok(());
			}

			let Rows = crate::Build::Facts::Read(
				&Path,
				"services",
				Store::Service::Read,
			)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.ID == Words[1]).collect();

			if Found.is_empty() {
				println!("service `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} symbol={} side={} dependents={} at {}:{}",
					Each.ID,
					Each.Symbol,
					Each.Side,
					Each.Dependents,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::Console::Commands::Form::Services => {
			List_Services(&Path, Words.get(1).copied())?
		},

		crate::Console::Commands::Form::Channel => {
			if Words.len() < 2 {
				println!("usage: channel <id>");

				return Ok(());
			}

			let Rows = crate::Build::Facts::Read(
				&Path,
				"channels",
				Store::Channel::Read,
			)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.ID == Words[1]).collect();

			if Found.is_empty() {
				println!("channel `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} service={} side={} at {}:{}",
					Each.ID,
					Each.Service,
					Each.Side,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::Console::Commands::Form::Channels => {
			for Each in crate::Build::Facts::Read(
				&Path,
				"channels",
				Store::Channel::Read,
			)? {
				println!(
					"{:<32} {:<24} {:<8} {}",
					Each.ID, Each.Service, Each.Side, Each.Module
				);
			}
		},

		crate::Console::Commands::Form::Conditions => {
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

		crate::Console::Commands::Form::Proxy => {
			if Words.len() < 2 {
				println!("usage: proxy <id>");

				return Ok(());
			}

			let Rows = crate::Build::Facts::Read(
				&Path,
				"proxies",
				Store::Proxy::Read,
			)?;

			let Found:Vec<_> =
				Rows.iter().filter(|Each| Each.ID == Words[1]).collect();

			if Found.is_empty() {
				println!("proxy `{}` is absent", Words[1]);
			}

			for Each in Found {
				println!(
					"{} interface={} side={} at {}:{}",
					Each.ID,
					Each.Interface,
					Each.Side,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::Console::Commands::Form::Proxies => {
			let Rows = crate::Build::Facts::Read(
				&Path,
				"proxies",
				Store::Proxy::Read,
			)?;

			println!("{} proxy(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<36} {}", Each.ID, Each.Interface);
			}
		},

		crate::Console::Commands::Form::Schemas => {
			let Rows = crate::Build::Facts::Read(
				&Path,
				"schemas",
				Store::Schema::Read,
			)?;

			println!("{} schema record(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<12} {:<48} {}", Each.Kind, Each.ID, Each.Module);
			}
		},

		crate::Console::Commands::Form::Rails => {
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

			let Digest = Projective::File::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.ID, Each.State))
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
				println!("  {} = {} #{}", Each.ID, Each.State, Each.Seq);
			}
		},

		crate::Console::Commands::Form::Subscriptions => {
			for Each in Store::Subscription::Read(&Path)? {
				println!(
					"{:<24} {:<32} {:<12} {}",
					Each.ID, Each.Rail, Each.Consumer, Each.Detail
				);
			}
		},

		crate::Console::Commands::Form::Touches => {
			let Rows = Store::Rail::Read_Touches(&Path)?;

			println!("{} touch(es)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				println!(
					"  {:<44} {} {} #{}",
					Each.Rail, Each.Event, Each.State, Each.Seq
				);
			}
		},

		crate::Console::Commands::Form::Select => {
			if Words.len() < 2 {
				println!("usage: select <composition>");

				return Ok(());
			}

			let Compositions = Store::Composition::Read(&Path)?;

			if !Compositions.iter().any(|Each| Each.ID == Words[1]) {
				println!("composition `{}` is absent", Words[1]);

				return Ok(());
			}

			let mut Rows = M!(Store::Selection::Read(&Path) |> Default);

			if Rows.is_empty() {
				Rows = Store::Selection::Defaults();
			}

			for Each in Rows.iter_mut() {
				if Each.ID == "Active" {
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

			let Digest = Projective::File::Digest_Of(
				&Rails
					.iter()
					.map(|Each| format!("{}={}", Each.ID, Each.State))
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
				"selected {} \\ {} rail(s), {} touch(es)",
				Words[1],
				Rails.len(),
				Touches.len()
			);
		},

		crate::Console::Commands::Form::Emulate => {
			let Rails = M!(Store::Rail::Read(&Path) |> Default);

			let Subscriptions = M!(Store::Subscription::Read(&Path) |> Default);

			println!("cfg flags:");

			print!("{}", Store::Emit::Cfg_Flags_From(&Rails, &Subscriptions));

			for Each in
				Rails.iter().filter(|Each| Each.ID.starts_with("Route/"))
			{
				println!(
					"route {:<44} {}",
					Each.ID.trim_start_matches("Route/"),
					Each.State
				);
			}
		},

		crate::Console::Commands::Form::Derived => {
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

		crate::Console::Commands::Form::Decisions => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Decision::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if !Each.Subject.contains(&Filter[..])
							&& !Each.ID.contains(&Filter[..])
						{
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} kind={} subject={} gate={} why={}",
					Each.ID, Each.Kind, Each.Subject, Each.Gate, Each.Why
				);
			}
		},

		crate::Console::Commands::Form::Substitutions => {
			let Filter = Words.get(1).cloned();

			for Each in Store::Substitution::Read(&Path)? {
				match &Filter {
					Some(Filter) => {
						if !Each.Boundary.contains(&Filter[..])
							&& !Each.ID.contains(&Filter[..])
						{
							continue;
						}
					},

					None => {},
				}

				println!(
					"{} boundary={} contract={} impl={} verification={} \
					 retired={}",
					Each.ID,
					Each.Boundary,
					Each.Contract,
					Each.Impl,
					Each.Verification,
					Each.Retired
				);
			}
		},

		crate::Console::Commands::Form::Replay => {
			let State = Store::Replay::Fn(&Path)?;

			for (Name, Digest) in &State.Inputs {
				println!("{Name} {Digest}");
			}

			println!("state {}", State.Digest);
		},

		crate::Console::Commands::Form::Boundary => {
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

		crate::Console::Commands::Form::Machines => {
			let Name = M!(Let_Some(Words.get(1), Name, {
				println!("usage: machines <StateFamily>");

				return Ok(());
			}));

			match Store::Transition::Derive::Candidates(&Path, Name) {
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

		crate::Console::Commands::Form::Advance => {
			if Words.len() < 4 {
				println!("usage: advance <StateFamily> <state> <event>");

				return Ok(());
			}

			let Rows = Store::Transition::Derive::Candidates(&Path, Words[1])?;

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

		crate::Console::Commands::Form::Extensions => {
			for Each in Store::ExtensionPoint::Read(&Path)? {
				println!(
					"{} owner={} module={}:{}",
					Each.ID,
					Each.Owner,
					Each.Module,
					Each.Line.unwrap_or(0)
				);
			}
		},

		crate::Console::Commands::Form::Keybindings => {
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

		crate::Console::Commands::Form::Menus => {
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

		crate::Console::Commands::Form::Query => {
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

		crate::Console::Commands::Form::Eval => {
			if Words.len() < 2 {
				println!("usage: eval <key>  (Element name, or Family/Id)");

				return Ok(());
			}

			println!("{}", Store::Eval::Fn(&Path, &Words[1..].join("/"))?);
		},

		crate::Console::Commands::Form::Keys => {
			let Rows = M!(Store::Key::Read(&Path) |> Default);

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
						Each.Family, Each.ID, Each.Source
					);
				}
			}
		},

		crate::Console::Commands::Form::Key => {
			if Words.len() < 2 {
				println!("usage: key <needle>");

				return Ok(());
			}

			let Needle = Words[1].to_lowercase();

			let Rows = M!(Store::Key::Read(&Path) |> Default);

			let Hits:Vec<_> = Rows
				.iter()
				.filter(|Each| Each.ID.to_lowercase().contains(&Needle))
				.collect();

			println!("{} key(s) matching `{}`", Hits.len(), Words[1]);

			for Each in Hits.iter().take(40) {
				println!(
					"  {:<14} {:<44} {}",
					Each.Family, Each.ID, Each.Source
				);
			}
		},

		crate::Console::Commands::Form::Holes => {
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
					Each.ID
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
					Each.ID
				);
			}
		},

		crate::Console::Commands::Form::Checks => {
			let Rows = M!(Store::Check::Read(&Path) |> Default);

			println!("{} check(s)", Rows.len());

			for Each in Rows {
				println!(
					"{:<28} {:<10} {:<36} {}",
					Each.ID, Each.Severity, Each.Subject, Each.Message
				);
			}
		},

		crate::Console::Commands::Form::Cascade => {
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

		crate::Console::Commands::Form::Check => {
			let Filter = Words.get(1).cloned();

			let Diagnostics:Vec<_> = Store::Check::Run(&Path)?
				.into_iter()
				.filter(|Each| {
					match Filter {
						Some(ID) => Each.Check == ID,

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

		crate::Console::Commands::Form::Derive => {
			let Rows = Store::Feature::Derive(&Path)?;

			let Count = Store::Feature::Write(&Path, &Rows)?;

			println!(
				"derive features -> {} row(s) written from {} derived",
				Count,
				Rows.len()
			);
		},

		crate::Console::Commands::Form::Gate => {
			let Filter = Words.get(1).cloned();

			let Diagnostics:Vec<_> = Store::Check::Run(&Path)?
				.into_iter()
				.filter(|Each| {
					match Filter {
						Some(ID) => Each.Check == ID,

						None => true,
					}
				})
				.collect();

			if Diagnostics.is_empty() {
				println!("gate: ok: checks passed");
			} else {
				for Each in &Diagnostics {
					println!(
						"gate: {}[{}]: {} at {}",
						Each.Severity.to_lowercase(),
						Each.Check,
						Each.Message,
						Each.Subject
					);
				}

				println!("gate: {} diagnostic(s)", Diagnostics.len());
			}
		},

		crate::Console::Commands::Form::Rail => {
			if Words.len() < 3 {
				println!("usage: rail <id> <On|Off>");

				return Ok(());
			}

			let Existing = Store::Rail::Read(&Path)?;

			let mut Row = match Existing.iter().find(|Each| Each.ID == Words[1])
			{
				Some(Found) => Found.clone(),

				None => {
					Store::Rail::Type {
						Digest:String::new(),

						ID:Words[1].to_string(),

						Seq:0,

						State:String::new(),
					}
				},
			};

			Row.State = Words[2].to_string();

			Row.Seq += 1;

			let Count = Store::Rail::Write(&Path, &[Row])?;

			println!(
				"rail {} -> {} ({} row(s) written)",
				Words[1], Words[2], Count
			);
		},

		crate::Console::Commands::Form::Diagnostics => {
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

		crate::Console::Commands::Form::Reduction => {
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

		crate::Console::Commands::Form::Reductions => {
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

		crate::Console::Commands::Form::Reducers => {
			let Rows = M!(Store::Reducer::Read(&Path) |> Default);

			for Each in Rows {
				println!(
					"{:<30} {:<10} {:<8} reads {:<64} writes {}",
					Each.ID,
					Each.Element,
					Each.Kind,
					Each.Reads.join(","),
					Each.Writes.join(",")
				);
			}
		},

		crate::Console::Commands::Form::Feature => {
			if Words.len() < 2 {
				println!("usage: feature <id>");

				return Ok(());
			}

			let Rows = M!(Store::Feature::Read(&Path) |> Default);

			let One = M!(Let_Some(
				Rows.iter().find(|Each| Each.ID == Words[1]),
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
						.find(|Each| Each.ID == *Rail)
						.map(|Each| Each.State.clone())
						.unwrap_or_else(|| String::from("absent"));

					format!("{}={State}", Rail)
				})
				.collect();

			println!(
				"{} element={} capability={} reducer={} macro={} checks={} \
				 type={} rails=[{}]",
				One.ID,
				One.Element,
				One.Capability,
				One.Reducer,
				One.Macro,
				One.Checks.join(","),
				if One.Type.is_empty() { "hole" } else { &One.Type },
				States.join(", ")
			);
		},

		crate::Console::Commands::Form::Features => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows = M!(Store::Feature::Read(&Path) |> Default);

			for Each in Rows {
				if !Filter.is_empty()
					&& !Each.ID.to_lowercase().contains(&Filter)
					&& !Each.Element.to_lowercase().contains(&Filter)
				{
					continue;
				}

				println!(
					"{:<16} {:<10} capability={} reducer={} macro={} \
					 checks={} type={} rails={}",
					Each.ID,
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

		crate::Console::Commands::Form::Reduce => {
			if Words.len() < 2 {
				println!("usage: reduce <reducer> (reducers)");

				return Ok(());
			}

			match Store::Reducer::Run(&Path, Words[1]) {
				Ok(Message) => println!("{Message}"),

				Err(Why) => {
					let Element =
						Store::Reducer::Read(&Path).ok().and_then(|Rows| {
							Rows.into_iter()
								.find(|Each| Each.ID == Words[1])
								.map(|Each| Each.Element)
						});

					match Element.as_deref() {
						Some("Rest") => {
							match Rest_Reducer(Words[1]) {
								Ok(Message) => println!("{Message}"),

								Err(External) => {
									println!(
										"refused: {Why} (external: {External})"
									);
								},
							}
						},

						_ => {
							println!("refused: {Why}");
						},
					}
				},
			}
		},

		crate::Console::Commands::Form::Manifest => {
			if Words.len() < 2 {
				println!("usage: manifest <composition>");

				return Ok(());
			}

			let Capabilities = Store::Capability::Read(&Path)?;

			let Compositions = Store::Composition::Read(&Path)?;

			let Routes = Store::Route::Read(&Path)?;

			let Composition = M!(Let_Some(
				Compositions.iter().find(|Each| Each.ID == Words[1]),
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
				&Composition.ID,
				&[],
			)?;

			let Manifest = Store::Manifest::Derive_From_Rails(
				Composition,
				&Rails,
				&Capabilities,
				&Routes,
			);

			println!(
				"manifest {} \\ included {} forbidden {}",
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

		crate::Console::Commands::Form::Diff => {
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
				match Rails.iter().find(|Each| Each.ID == One.ID) {
					Some(Found) if Found.State == One.State => {},

					Some(Found) => {
						println!(
							"~ {} {} -> {}",
							One.ID, Found.State, One.State
						);

						Drift += 1;
					},

					None => {
						println!("+ {} {}", One.ID, One.State);

						Drift += 1;
					},
				}
			}

			let Manifests = M!(Store::Manifest::Read(&Path) |> Default);

			match Compositions.iter().find(|Each| Each.ID == Active.Composition)
			{
				Some(Composition) => {
					let (Fresh, _) = Store::Rail::Reduce(
						&Capabilities,
						&Compositions,
						&Routes,
						&Composition.ID,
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
						.find(|Each| Each.Composition == Composition.ID)
					{
						Some(Found) if *Found == Expected_Manifest => {},

						_ => {
							println!("~ manifest {} stale", Composition.ID);

							Drift += 1;
						},
					}
				},

				None => {},
			}

			let Stored = M!(Store::Key::Read(&Path) |> Default);

			let Derived = M!(Store::Key::Collect(&Path) |> Default);

			let Stored_Keys:bbtree::unsync::BBTreeSet<String> =
				Stored.iter().map(|Each| Each.Key()).collect();

			let Derived_Keys:bbtree::unsync::BBTreeSet<String> =
				Derived.iter().map(|Each| Each.Key()).collect();

			let Key_Drift =
				Stored_Keys.symmetric_difference(&Derived_Keys).count();

			if Key_Drift > 0 {
				println!("~ keys drift {} (missing or stale keys)", Key_Drift);

				Drift += Key_Drift;
			}

			println!("diff {}: {} drift(s)", Active.Composition, Drift);
		},

		crate::Console::Commands::Form::Requirement => {
			let Filter = Words.get(1).copied().unwrap_or("").to_lowercase();

			let Rows:Vec<_> = Store::Requirement::Read(&Path)?
				.into_iter()
				.filter(|Each| {
					Filter.is_empty()
						|| Each.Element.to_lowercase().contains(&Filter)
						|| Each.ID.to_lowercase().contains(&Filter)
						|| Each.Status.to_lowercase().contains(&Filter)
				})
				.collect();

			println!("{} requirement(s)", Rows.len());

			for Each in &Rows {
				println!(
					"{:<32} {:<8} {:<24} {:<48} {}",
					Each.ID,
					Each.Status,
					Each.Predicate,
					Each.Subject,
					Each.Gate
				);
			}
		},

		crate::Console::Commands::Form::Receipts => {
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
					Each.ID,
					Each.Rule,
					Short,
					Each.Verdict,
					Each.Gate
				);
			}
		},

		crate::Console::Commands::Form::Selection => {
			let Rows = M!(Store::Selection::Read(&Path) |> Default);

			for Each in Rows {
				println!(
					"{} composition={} host={}",
					Each.ID, Each.Composition, Each.Host
				);
			}
		},

		crate::Console::Commands::Form::Uses => {
			println!("{} use door(s)", 1);

			println!(
				"  {} → module Use_ast_grep crate={} tool={}",
				crate::Uses::Use_ast_grep::TOOL,
				crate::Uses::Use_ast_grep::CRATE,
				crate::Uses::Use_ast_grep::TOOL
			);
		},

		crate::Console::Commands::Form::Needs => {
			let Rows = M!(Store::Need::Read(&Path) |> Default);

			println!("{} need(s)", Rows.len());

			for Each in &Rows {
				println!(
					"  {:<14} use={} reason={} gate={}",
					Each.Tool, Each.Use, Each.Reason, Each.Gate
				);
			}
		},

		crate::Console::Commands::Form::Aliases => {
			for (Capability, Types) in Store::Feature::Type_Aliases {
				println!("{:<16} → {}", Capability, Types.join(", "));
			}
		},

		crate::Console::Commands::Form::Type => {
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

		crate::Console::Commands::Form::Walk => {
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

		crate::Console::Commands::Form::Statefamilies => {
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

		crate::Console::Commands::Form::Events => {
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

		crate::Console::Commands::Form::Notice => {
			let Filter = Words.get(1).map(|Each| Each.to_lowercase());

			for (Element, Need) in Claims(&Path) {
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
					.map(|(From, Kind, Variant)| {
						Store::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:Variant.as_str(),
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
					.map(|(From, Kind, _)| format!("{From}/{Kind}"))
					.collect::<Vec<_>>()
					.join(", ");

				println!("{Element} needs=[{List}] {Verdict}");
			}
		},

		crate::Console::Commands::Form::Chain => {
			for (Element, Need) in Claims(&Path) {
				let Borrowed:Vec<Store::Poll::Need> = Need
					.iter()
					.map(|(From, Kind, Variant)| {
						Store::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:Variant.as_str(),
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
					.map(|(From, Kind, _)| format!("{From}/{Kind}"))
					.collect::<Vec<_>>()
					.join(", ");

				println!("{Element} -> [{List}] : {Verdict}");
			}
		},

		crate::Console::Commands::Form::Env => {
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

		crate::Console::Commands::Form::Rounds => {
			for Each in Store::Round::Read(&Path)? {
				let Input:String = Each.Input.chars().take(12).collect();

				let State:String = Each.State.chars().take(12).collect();

				println!(
					"round {} input={Input} state={State} settled={}",
					Each.Round, Each.Settled
				);
			}
		},

		crate::Console::Commands::Form::Explore => {
			for (Element, Need) in Claims(&Path) {
				let Borrowed:Vec<Store::Poll::Need> = Need
					.iter()
					.map(|(From, Kind, Variant)| {
						Store::Poll::Need {
							From:From.as_str(),

							Kind:Kind.as_str(),

							Variant:Variant.as_str(),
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
					.map(|(From, Kind, _)| format!("{From}/{Kind}"))
					.collect::<Vec<_>>()
					.join(", ");

				println!("{Element} -> [{List}] : {Verdict}");
			}

			let Row = Store::Round::Advance(&Path)?;

			let Input:String = Row.Input.chars().take(12).collect();

			let State:String = Row.State.chars().take(12).collect();

			println!(
				"round {} input={Input} state={State} settled={}",
				Row.Round, Row.Settled
			);
		},

		crate::Console::Commands::Form::Dispatch => {
			let Cap = Words
				.get(1)
				.and_then(|Each| Each.parse::<u32>().ok())
				.unwrap_or(8);

			let Outcome = crate::Knowledge::Dispatch::Fn(&Path, Cap)?;

			println!(
				"dispatch	{} round(s), {} producer(s) ran, {} claim(s) waiting",
				Outcome.Rounds,
				Outcome.Ran.len(),
				Outcome.Waiting.len()
			);

			println!(
				"  round    {} settled={}",
				Outcome.Round, Outcome.Settled
			);

			for Each in &Outcome.Ran {
				println!("  ran      {Each}");
			}

			for Each in &Outcome.Waiting {
				println!("  waiting  {Each}");
			}
		},

		crate::Console::Commands::Form::References => {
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
					Each.ID,
					Each.Source,
					Each.Concepts.join(","),
					Each.Family
				);
			}
		},

		crate::Console::Commands::Form::Reference => {
			let ID = M!(Let_Some(Words.get(1), ID, {
				println!("usage: reference <id>");

				return Ok(());
			}));

			match Store::Reference::Read(&Path)?
				.into_iter()
				.find(|Each| Each.ID == *ID)
			{
				Some(Each) => {
					println!(
						"{} source={} concepts={} family={}",
						Each.ID,
						Each.Source,
						Each.Concepts.join(", "),
						Each.Family
					)
				},

				None => println!("reference: '{ID}' is absent"),
			}
		},

		crate::Console::Commands::Form::Families => {
			for One in Store::Family::All() {
				let Mode = match One.Key_Mode {
					Tabular::Descriptor::Key_Mode::Full => "Full",

					Tabular::Descriptor::Key_Mode::Summary => "Summary",

					Tabular::Descriptor::Key_Mode::None => "None",
				};

				println!(
					"{} title={} rows={} keys={Mode}",
					One.Name,
					One.Title,
					(One.Count)(&Path).unwrap_or(0)
				);
			}
		},

		crate::Console::Commands::Form::Family => {
			let Name = M!(Let_Some(Words.get(1), Name, {
				println!("usage: family <Name>");

				return Ok(());
			}));

			match Store::Family::All()
				.iter()
				.find(|Each| Each.Name == &Name[..])
			{
				Some(One) => {
					let Mode = match One.Key_Mode {
						Tabular::Descriptor::Key_Mode::Full => "Full",

						Tabular::Descriptor::Key_Mode::Summary => "Summary",

						Tabular::Descriptor::Key_Mode::None => "None",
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

					println!("  field: {}", One.Field.join(", "));

					println!("  reads: {}", One.Reads.join(", "));

					println!("  message: {}", One.Message);
				},

				None => println!("family: '{Name}' is unknown"),
			}
		},

		crate::Console::Commands::Form::Machine => Machine(&Path, &Words)?,

		crate::Console::Commands::Form::Plans => {
			for Each in Store::Plan::Read(&Path)? {
				println!(
					"{:<16} {:<24} {} {}",
					Each.ID, Each.Schema, Each.Digest, Each.Revision
				);
			}
		},

		crate::Console::Commands::Form::Changes => {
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

		crate::Console::Commands::Form::Code => {
			println!("code mode: enter `code` or use `: <command>`");
		},

		crate::Console::Commands::Form::Abilities
		| crate::Console::Commands::Form::Hole
		| crate::Console::Commands::Form::Land
		| crate::Console::Commands::Form::Meaning
		| crate::Console::Commands::Form::Member
		| crate::Console::Commands::Form::Schema
		| crate::Console::Commands::Form::When => {
			println!("unknown command `{}`; type `help`", Words[0]);
		},
	}

	Ok(())
}

/// The closed command-form grammar and the `help` table.
pub(crate) mod Commands {
	Grammar::Closed_Forms! {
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

				"notice" => "claims: element, needs, readiness (optional element filter)",

				"chain" => "the claim chain with readiness",

				"env" => "Env rows: key, profiles, value (optional key filter)",

				"rounds" => "Round rows: round, input digest, state hash, settled",

				"explore" => "poll every claim, then run one round (Round::Advance)",

				"dispatch" => "run the producer builds the claims say are needed: dispatch [cap]",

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

				"code" => "code mode: chain Console commands with `;`; `abilities` reads the registry dynamically",

				"type" => "one VSCode declaration (members, extends, holes)",

				"aliases" => "capability -> VSCode type aliases used by feature derivation",

				"needs" => "Need rows: tool -> single Use door, reason, gate",

				"uses" => "sealed wrapper modules (the only door to a tool)",

				"walk" => "meaning walk over Schema (type -> members/extends -> types)",

				"selection" => "Selection rows (active composition, destination)",

				"diff" => "rails + manifest + keys drift against the reducer",

				"checks" => "Check rows (id, severity, subject, message)",

				"diagnostics" => "last diagnostics",

				"reductions" => "reducer event journal",

				"reduction" => "reductions for one reducer (seq, digest, touches)",

				"requirement" => "Requirement rows, optional filter",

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

				"quit" => "leave the Console",

				"exit" => "leave the Console",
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
				"derive" => "derive Feature rows from capabilities, routes and schemas and write them (Feature::Derive)",

				"gate" => "run the store checks as a landing gate: gate [check-id]",

				"rail" => "write one rail state: rail <id> <On|Off>",
			),

			Code(
				"member" => "one member of a declaration: member <Type>.<Name>",

				"hole" => "typed hole: candidate declarations for a partial name",

				"schema" => "list matching declarations (kind, name, module:line)",

				"meaning" => "what a TypeScript snippet declares and whether VSCode has it",

				"when" => "our own syntax: when(\"flag\") -> rail state + subscription",

				"land" => "our own syntax: Rust items + every when(...) flag resolved",

				"abilities" => "every Console command and code form, read dynamically from the registry",
			),
	}
}

/// The claims in the store, grouped by the Element that holds them:
/// (Element, [(From, Kind, Variant)]).
fn Claims(
	Store:&std::path::Path,
) -> Vec<(String, Vec<(String, String, String)>)> {
	let mut Out:Vec<(String, Vec<(String, String, String)>)> = Vec::new();

	let Ok(Rows) = crate::Knowledge::Claim::All(Store) else {
		return Out;
	};

	for Each in Rows {
		match Out.iter_mut().find(|(Element, _)| Element == &Each.Element) {
			Some((_, Need)) => Need.push((Each.From, Each.Kind, Each.Variant)),

			None => {
				Out.push((
					Each.Element,
					vec![(Each.From, Each.Kind, Each.Variant)],
				))
			},
		}
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}

/// Print the `Commands` help table.
fn Help() {
	print!("{}", Commands::Help());
}

/// Run a Rest reducer through the Rest binary, which links Rest's own
/// handlers. Maintain does not depend on Rest, so the Console reaches a
/// Rest-owned reducer by running the verb that owns the work.
fn Rest_Reducer(ID:&str) -> Result<String, String> {
	let Verb = match ID {
		"Rest/Scan" => "facts",

		"Rest/Model" => "model",

		Other => {
			return Err(format!("no external verb for `{Other}`"));
		},
	};

	let Root = crate::Runtime::Root::Fn()
		.map_err(|Error| format!("Land root unresolved: {Error:?}"))?;

	let Candidates = ["Target/debug/Rest", "Target/release/Rest"];

	let Binary = Candidates
		.iter()
		.map(|Relative| Root.join(Relative))
		.find(|Path| Path.is_file())
		.ok_or_else(|| {
			String::from("no Rest binary under Target/debug or Target/release")
		})?;

	let Output = std::process::Command::new(&Binary)
		.arg(Verb)
		.output()
		.map_err(|Error| format!("Rest {Verb} failed to start: {Error}"))?;

	match Output.status.success() {
		true => {
			Ok(format!(
				"derive {ID} -> Rest {Verb} ran ({} byte(s) of output)",
				Output.stdout.len()
			))
		},

		false => {
			Err(format!(
				"Rest {Verb} exited {}: {}",
				Output.status,
				String::from_utf8_lossy(&Output.stderr).trim()
			))
		},
	}
}

/// Print one `Family Count` pair per store family on one line.
fn State(Path:&std::path::Path) -> Result<(), String> {
	let mut Parts:Vec<String> = Vec::new();

	for One in Store::Family::All() {
		let Count = (One.Count)(Path).unwrap_or(0);

		Parts.push(format!("{} {}", One.Name, Count));
	}

	println!("{}", Parts.join(" "));

	Ok(())
}

/// Print the derived commands, optionally filtered by a substring, first 24.
fn List_Commands(
	Path:&std::path::Path,

	Filter:Option<&str>,
) -> Result<(), String> {
	let Rows = Store::Command::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.ID.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} command(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<48} {:<8} {}:{}",
			Each.ID,
			Each.Side,
			Each.Module,
			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

/// Print the derived services, optionally filtered by a substring, first 24.
fn List_Services(
	Path:&std::path::Path,

	Filter:Option<&str>,
) -> Result<(), String> {
	let Rows = Store::Service::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.ID.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} service(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<40} {:<10} {:<8} {}",
			Each.ID, Each.Symbol, Each.Side, Each.Module
		);
	}

	Ok(())
}

/// Handle `machine add <machine> <from> <event> <to> <guard>`, replacing a
/// transition with the same key.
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
		Event:Words[4].to_string(),

		From:Words[3].to_string(),

		Guard:Words[6].to_string(),

		Machine:Words[2].to_string(),

		To:Words[5].to_string(),
	};

	Rows.retain(|Each| Each.Key() != One.Key());

	Rows.push(One.clone());

	let Count = Store::Machine::Write(Path, &Rows)?;

	println!(
		"machine added: {} --{}--> {} (guard {}) \\ {} transition(s)",
		One.Machine, One.Event, One.To, One.Guard, Count
	);

	Ok(())
}
