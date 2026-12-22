//! # Test::Telemetry: the tree-shake check over built output
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Targets>, <DryRun>) -> Type<()>`: scans built binaries
//!   (`mountain`) and JavaScript bundles (`sky`, `worker`) for six forbidden
//!   telemetry names; an empty `Targets` defaults to `mountain`, `cocoon`,
//!   `sky` and `worker`.
//! - `MUST` treat a missing output as a skip, not a failure (mechanism: `Probe`
//!   returns `None` and `Bundle` returns `(0, 0)`).
//! - `MUST NOT` build anything: the scan reads only bytes already on disk.
//! - Refuses a surviving forbidden name: returns `Enum::Refused` counting the
//!   failed outputs (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not handle a target outside `mountain`, `sky` and `worker`; `cocoon`
//!   from the default list and any other name print a warning and are not
//!   scanned.
//! - Does not scan `.map` files or `.js` files inside `node_modules` and
//!   `Documentation`.
//! - Under `DryRun` it prints the planned inspection and reports no hits.
//!
//! Implementation detail: `Patterns`, `Binaries`, `Probe`, `Bundle`, `Hits`
//! and `Lines` are the scan's own, used only by `Fn`.

use std::{
	fs,
	path::{Path, PathBuf},
};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Walk::Entry::Struct as Entry,
};

/// The forbidden names, and whether the match folds case.
const Patterns:[(&str, bool); 6] = [
	("posthog", true),

	("phc_", false),

	("i.posthog.com", false),

	("/v1/traces", false),

	("/capture/", false),

	("land:", false),
];

/// The binaries a release build emits, by name and path.
const Binaries:[(&str, &str); 6] = [
	("Mountain", "Element/Mountain/Target/release/Mountain"),

	("Air", "Element/Air/Target/release/Air"),

	("Rest", "Element/Rest/Target/release/Rest"),

	("Grove", "Element/Grove/Target/release/Grove"),

	("SideCar", "Element/SideCar/Target/release/SideCar"),

	("Download", "Element/SideCar/Target/release/Download"),
];

/// Scan every chosen consumer and fail when a forbidden name survives.
///
/// # Errors
///
/// Returns `Enum::IO` when a chosen file cannot be read, and `Enum::Refused`
/// when any scanned output contains a forbidden name.
pub fn Fn(LandRoot:&Path, Targets:&[String], DryRun:bool) -> Type<()> {

	let Chosen:Vec<String> = match Targets.is_empty() {
		true => {
			["mountain", "cocoon", "sky", "worker"]
				.iter()
				.map(|Each| Each.to_string())
				.collect()
		},

		false => Targets.to_vec(),
	};

	println!(
		"telemetry\tforbidden\tposthog|phc_|i.posthog.com|/v1/traces|/capture/\
		 |land:"
	);

	let mut Checked = 0usize;

	let mut Failed = 0usize;

	for Target in &Chosen {
		match Target.as_str() {
			"mountain" | "Mountain" => {
				for (Name, Relative) in Binaries {
					// Windows binaries carry `.exe`; the table names the crate
					// stem so the same row scans every host.
					let At = LandRoot.join(format!(
						"{Relative}{}",

						std::env::consts::EXE_SUFFIX
					));

					match Probe(&At, DryRun)? {
						Some(Hits) => {
							Checked += 1;

							match Hits.is_empty() {
								true => println!("  pass\t{}", Name),

								false => {
									Failed += 1;

									println!(
										"  fail\t{}\t{} symbols",

										Name,

										Hits.len()
									);

									for Hit in Hits.iter().take(20) {
										println!("         {}", Hit);
									}
								},
							}
						},

						None => {
							println!(
								"  skip\t{}\tnot built\t{}",

								Name,

								At.display()
							);
						},
					}
				}
			},

			"sky" | "Sky" => {
				let (Each, Fail) = Bundle(
					"Sky",

					&LandRoot.join("Element/Sky/Target/Static"),

					DryRun,
				)?;

				Checked += Each;

				Failed += Fail;
			},

			"worker" | "Worker" => {
				let (Each, Fail) = Bundle(
					"Worker",

					&LandRoot.join("Element/Worker/Target"),

					DryRun,
				)?;

				Checked += Each;

				Failed += Fail;
			},

			Other => println!("  warn\tunknown target\t{}", Other),
		}
	}

	println!("summary\t{}\tchecked\t{}\tfailed", Checked, Failed);

	match Failed {
		0 => Ok(()),

		_ => {
			Err(Enum::Refused(format!(
				"{} output(s) contain forbidden telemetry",

				Failed
			)))
		},
	}
}

/// Scan one binary, or report that it was not built.
fn Probe(At:&Path, DryRun:bool) -> Type<Option<Vec<String>>> {

	if !At.is_file() {
		return Ok(None);
	}

	if DryRun {
		println!("  plan\tinspect\t{}", At.display());

		return Ok(Some(Vec::new()));
	}

	let Bytes = fs::read(At).map_err(Enum::IO)?;

	Ok(Some(Hits(&Bytes)))
}

/// Scan every JavaScript file of one bundle, and report one result.
fn Bundle(Name:&str, Directory:&Path, DryRun:bool) -> Type<(usize, usize)> {

	if !Directory.is_dir() {
		println!("  skip\t{}\tnot built\t{}", Name, Directory.display());

		return Ok((0, 0));
	}

	if DryRun {
		println!("  plan\tinspect\t{}", Directory.display());

		return Ok((0, 0));
	}

	let Found = crate::Runtime::Walk::Fn(
		Directory,

		// The two trees are pruned at the directory rather than filtered by
		// path after every entry has already been paid for.
		|Entry:&Entry| {
			Entry.Name != "node_modules" && Entry.Name != "Documentation"
		},

		|Entry:&Entry| {
			Entry.File
				&& (Entry.Path).extension().and_then(|Each| Each.to_str())

					== Some("js")
		},
	);

	// Every bundle file is one read and one pattern scan, so the checks run
	// on the pool and the offenders are collected in walk order.
	let Clean =
		crate::Runtime::Pool::Fn(&Found.Paths, |At:&PathBuf| -> Type<bool> {
			let Bytes = fs::read(At).map_err(Enum::IO)?;

			Ok(Hits(&Bytes).is_empty())
		})?;

	let Files = Found.Paths.len();

	let Offenders:Vec<PathBuf> = Found
		.Paths
		.iter()
		.zip(Clean)
		.filter_map(|(At, Clean)| {
			match Clean {
				true => None,

				false => Some(At.clone()),
			}
		})
		.collect();

	match Offenders.is_empty() {
		true => {
			println!("  pass\t{}\t{}\tfiles", Name, Files);

			Ok((1, 0))
		},

		false => {
			println!("  fail\t{}\t{} files", Name, Offenders.len());

			for At in Offenders.iter().take(5) {
				println!("         {}", At.display());

				for Line in Lines(At) {
					println!("             {}", Line);
				}
			}

			Ok((1, 1))
		},
	}
}

/// The forbidden names one byte sequence contains.
fn Hits(Bytes:&[u8]) -> Vec<String> {

	let Text = String::from_utf8_lossy(Bytes);

	let Folded = Text.to_lowercase();

	let mut Out:Vec<String> = Vec::new();

	for (Pattern, Case) in Patterns {
		let Haystack:&str = match Case {
			true => Folded.as_str(),

			false => Text.as_ref(),
		};

		match Haystack.contains(Pattern) {
			true => Out.push(Pattern.to_string()),

			false => {},
		}
	}

	Out
}

/// The first three lines of `At` that carry a forbidden name.
fn Lines(At:&Path) -> Vec<String> {

	let Text = match fs::read_to_string(At) {
		Ok(Text) => Text,

		Err(_) => return Vec::new(),
	};

	let mut Out:Vec<String> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Lower = Line.to_lowercase();

		match Patterns.iter().any(|(Pattern, Case)| {
			match Case {
				true => Lower.contains(Pattern),

				false => Line.contains(Pattern),
			}
		}) {
			true => Out.push(format!("{}: {}", Index + 1, Line.trim())),

			false => {},
		}

		if Out.len() == 3 {
			break;
		}
	}

	Out
}
