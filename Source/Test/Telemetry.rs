//! # Test::Telemetry: the tree-shake check over built output
//!
//! ## What this is
//!
//! The forbidden-symbol scan: every built consumer, read as bytes or as a
//! JavaScript bundle, searched for the telemetry names a production build
//! must not contain.
//!
//! ## Why it exists
//!
//! A release build is supposed to drop telemetry when the tier says so, and
//! a symbol that survives is a build that still phones home. The scan is the
//! proof, and it reads the output that is already on disk rather than
//! rebuilding: the release build is the step before this one.
//!
//! The pattern set is the one the ported script used - `posthog` (folded),
//! the `phc_` key prefix, the ingestion host, the OTLP path, the capture
//! path and the `land:` event-name prefix - and the skip set is the same:
//! source maps are tree-shake metadata, and `node_modules` and
//! `Documentation` are not this tree's output.
//!
//! ## What it refuses
//!
//! - A missing output: reported as a skip, because a consumer that was not
//!   built is not a consumer that failed the check.
//! - A rebuild: this verb inspects and never builds, so its verdict is about
//!   the bytes on disk.
//! - A silent pass: every hit is named, and any hit makes the verb fail.
//! - A source map as evidence: `.map` files are skipped, because their symbol
//!   tables are noisy by design.
//!
//! Implementation detail: `Patterns`, `Probe`, `Bundle`, `Hits` and `Lines`
//! are the scan's own, used only by `Fn`.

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
pub fn Fn(LandRoot:&Path, Targets:&[String], DryRun:bool) -> Type<()> {
	let Chosen:Vec<String> = match Targets.is_empty() {
		true => {
			["mountain", "cocoon", "sky", "output", "worker"]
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
					let At = LandRoot.join(Relative);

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

			"cocoon" | "Cocoon" => {
				let (Each, Fail) = Bundle(
					"Cocoon",
					&LandRoot.join("Element/Cocoon/Target"),
					DryRun,
				)?;

				Checked += Each;

				Failed += Fail;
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

			"output" | "Output" => {
				let (Each, Fail) = Bundle(
					"Output",
					&LandRoot.join("Element/Output/Configuration"),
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
				&& Entry.Path.extension().and_then(|Each| Each.to_str())
					== Some("js")
		},
	);

	// Every bundle file is one read and one pattern scan, so the checks run
	// on the pool and the offenders are collected in walk order.
	let Clean = crate::Runtime::Pool::Fn(
		&Found.Paths,
		|At:&PathBuf| -> Type<bool> {
			let Bytes = fs::read(At).map_err(Enum::IO)?;

			Ok(Hits(&Bytes).is_empty())
		},
	)?;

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

		let Hit = Patterns.iter().any(|(Pattern, Case)| {
			match Case {
				true => Lower.contains(Pattern),

				false => Line.contains(Pattern),
			}
		});

		match Hit {
			true => Out.push(format!("{}: {}", Index + 1, Line.trim())),

			false => {},
		}

		if Out.len() == 3 {
			break;
		}
	}

	Out
}
