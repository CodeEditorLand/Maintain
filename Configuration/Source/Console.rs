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

pub(crate) mod Dispatch;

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
			"Store" => Root.join("Substrate").join("Store"),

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

			match Before.get(&Key) {
				Some(Was) => {
					if *Was == Projective::File::Digest_Of(&Text) {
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
					&Root.join("Substrate").join("Store").join("Model"),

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
					Out.insert(
						At.canonicalize().unwrap_or_else(|_| At.clone()),

						Projective::File::Digest_Of(&Text),
					);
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

		if M!(Take_Ok_Or(Input.read_line(&mut Line), Value, _, break)) == 0 {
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

			match crate::Code::Eval(&Path, &Trimmed, &mut Watched) {
				Err(Why) => {
					println!("code: {Why}");
				},

				Ok(_) => {},
			}

			continue;
		}

		match Trimmed.strip_prefix(':') {
			Some(Rest) => {
				match crate::Code::Eval(&Path, Rest, &mut Watched) {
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

	Dispatch::Fn(Path, Words, Watched)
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

				"explore" => "poll every claim, then run one round (Round::Advance::Fn)",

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

	let Candidates = [
		format!("Target/debug/Rest{}", std::env::consts::EXE_SUFFIX),

		format!("Target/release/Rest{}", std::env::consts::EXE_SUFFIX),
	];

	let Binary = Candidates
		.iter()
		.map(|Relative| Root.join(Relative.as_str()))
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

	println!(
		"machine added: {} --{}--> {} (guard {}) \\ {} transition(s)",

		One.Machine,

		One.Event,

		One.To,

		One.Guard,

		Store::Machine::Write(Path, &Rows)?
	);

	Ok(())
}
