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
//! - `MUST` pass every dispatched line through
//!   `Store::Knowledge::Turn::Record::Fn` (mechanism: the call in `Fn`; its
//!   error is discarded).
//! - `MUST NOT` add a Console command for `publish`, `run publish`,
//!   `telemetry`, `digest`, `verify`, `condense` or `project`; those stay
//!   internal (mechanism: the closed `Commands::Closed_Forms!` grammar). `land`
//!   is a code form, not a Console command.
//! - Refuses an unknown command by printing a hint to `help` and returning
//!   `Ok(())` (mechanism: `Commands::Classify` returning `None` and the match
//!   arm in `Route::Fn`).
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
//! Cohesive mechanism: `Fn`, `Route::Fn`, `Commands`, `Condense` and the
//! private section helpers all serve the one Console session over the store.

pub(crate) mod Dispatch;

pub mod Condense;

pub(crate) mod Route;

pub(crate) mod Commands;

mod Support;

/// Run the Console until `quit`, `exit`, EOF or a failed command.
///
/// # Errors
///
/// Returns `Err` when the store path cannot be resolved or a dispatched
/// command fails; the failed command ends the session.
pub fn Fn(Store:Option<String>) -> Result<(), String> {

	let Path = crate::Console::Support::Store_Path::Fn(Store)?;

	println!("Land Console - store {}", Path.display());

	println!("type `help` for commands; `quit` to leave");

	let Stdin = std::io::stdin();

	let mut Input = Stdin.lock();

	let mut Line = String::new();

	let mut Code_Mode = false;

	let mut Watched = Store::Knowledge::Change::Read(&Path)
		.map(|Each| Each.len())
		.unwrap_or(0);

	let Session = format!(
		"session-{}",

		std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Each| Each.as_secs())
			.unwrap_or(0)
	);

	let Selection = M!(Store::Contract::Selection::Active::Fn(&Path).map(|Each| Each.Composition) |> Default);

	let _ = Store::Knowledge::Session::Ensure::Fn(
		&Path, &Session, &Session, "", &Selection,
	);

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

			match crate::Code::Entry::Eval::Fn(&Path, &Trimmed, &mut Watched) {
				Err(Why) => {
					println!("code: {Why}");
				},

				Ok(_) => {},
			}

			continue;
		}

		match Trimmed.strip_prefix(':') {
			Some(Rest) => {
				match crate::Code::Entry::Eval::Fn(&Path, Rest, &mut Watched) {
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

				crate::Code::Entry::Abilities::Fn();
			},

			_ => {},
		}

		if Words[0] == "code" {
			continue;
		}

		if Words[0] == "quit" || Words[0] == "exit" {
			break;
		}

		let Before = M!(Store::Foundation::Replay::Fn(&Path).map(|Each| Each.Digest) |> Default);

		let Outcome = crate::Console::Route::Fn(&Path, &Words, &mut Watched);

		let After = M!(Store::Foundation::Replay::Fn(&Path).map(|Each| Each.Digest) |> Default);

		let Args:Vec<String> =
			Words.iter().skip(1).map(|Each| Each.to_string()).collect();

		let Verdict = match &Outcome {
			Ok(()) => "ok",

			Err(_) => "error",
		};

		let _ = Store::Knowledge::Turn::Record::Fn(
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

	let _ = Store::Knowledge::Session::Finish::Fn(&Path, &Session, &Session);

	Ok(())
}

use std::io::{BufRead, Write};
