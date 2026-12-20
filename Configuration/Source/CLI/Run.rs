//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb:Option<Enum>) -> Type<()>`: dispatch each parsed verb to the
//!   context that owns it; `None` returns `Ok(())` without doing anything.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` map context errors into `Runtime::Error::Enum` (mechanism: `?` and
//!   `map_err`).
//! - Refuses a missing required flag with `Enum::Refused` (mechanism:
//!   `ok_or_else` in the arm).
//! - Refuses `Ask --Digest` without `--Element` and `--Kind`, a diverged
//!   `Verify` replay, a failed `Gate`, and `Legacy` without a command
//!   (mechanism: `Enum::Refused` from `match` / `Guard` / `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; the context functions do. Arms still resolve
//!   the default `Target/Knowledge.redb` store path, print output and validate
//!   required options.
//! - Exits the process with status 1 instead of returning an error when
//!   `Codegen --Check` or `Template --Check` finds a difference.
//! - Prints a `Corpus` write failure to stderr and continues instead of failing
//!   the command.
//! - Does not validate subcommand arguments beyond clap; `--Digest` is checked
//!   here.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Read_File` and `Show_Record` are private helpers
//! used by `Fn` alone.

use crate::{
	CLI::Verb::Enum,
	Runtime::{Error::Result::Type, Root},
};

/// Read a UTF-8 text file, mapping the IO failure into the runtime error.
fn Read_File(
	Path:&std::path::Path,
) -> Result<String, crate::Runtime::Error::Enum> {

	std::fs::read_to_string(Path).map_err(crate::Runtime::Error::Enum::IO)
}

/// Read, parse, check and report one text record with its digest.
fn Show_Record<Item>(
	Path:&std::path::Path,

	What:&str,

	Parse:impl Fn(&str) -> Option<Item>,

	Check:impl Fn(&Item) -> Result<(), String>,

	Digest:impl Fn(&Item) -> String,
) -> crate::Runtime::Error::Result::Type<()> {

	let Text = Read_File(Path)?;

	let Parsed = Parse(&Text).ok_or_else(|| {
		crate::Runtime::Error::Enum::Refused(format!(
			"{What} text did not parse"
		))
	})?;

	Check(&Parsed).map_err(crate::Runtime::Error::Enum::Refused)?;

	crate::Runtime::Report::Line(
		Evidential::Word::Done,

		&[&Path.display().to_string(), &Digest(&Parsed)],
	);

	Ok(())
}

/// Dispatch one parsed verb to the context that owns it.
///
/// `None` returns `Ok(())` without doing anything. Exits the process with
/// status 1 when `Codegen --Check` or `Template --Check` finds a difference.
///
/// # Errors
///
/// Returns `Runtime::Error::Enum` from the selected context, a missing
/// required flag, or a refused gate, replay or digest check.
pub fn Fn(Verb:Option<Enum>) -> Type<()> {

	match Verb {
		Some(Enum::Explore { Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Row = Store::Round::Advance(std::path::Path::new(&Store))
				.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!(
				"round {} input={} state={} settled={}",

				Row.Round, Row.Input, Row.State, Row.Settled
			);

			Ok(())
		},

		Some(Enum::Dispatch { Cap, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Outcome = crate::Knowledge::Dispatch::Fn(
				std::path::Path::new(&Store),

				Cap,
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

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

			Ok(())
		},

		Some(Enum::Review { Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Path = std::path::Path::new(&Store);

			let Candidates = M!(Store::Candidate::Read(Path) |> Default);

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

			let Mined = M!(Store::Mined::Read(Path) |> Default);

			let mut Open = crate::Mine::Unclaimed(&Mined);

			Open.truncate(10);

			println!("review: {} unclaimed mined motif(s), top:", Open.len());

			for Each in &Open {
				println!(
					"  {:<32} count={} modules={} sample={}",

					Each.Motif, Each.Count, Each.Modules, Each.Sample
				);
			}

			Ok(())
		},

		Some(Enum::Triage { Why, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			match crate::Mine::Triage(std::path::Path::new(&Store), &Why) {
				Ok(Text) => {
					println!("{Text}");

					Ok(())
				},

				Err(Why) => Err(crate::Runtime::Error::Enum::Knowledge(Why)),
			}
		},

		Some(Enum::Eval { Out, Store }) => {
			let LandRoot = Root::Fn()?;

			let Dir = match Out {
				Some(Path) => std::path::PathBuf::from(Path),

				None => LandRoot.join("Target").join("Sessions"),
			};

			match crate::Mine::Eval(&Dir) {
				Ok(Text) => {
					println!("{Text}");

					Ok(())
				},

				Err(Why) => Err(crate::Runtime::Error::Enum::Knowledge(Why)),
			}
		},

		Some(Enum::Ignore { Motif, Why, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			match crate::Mine::Ignore(
				std::path::Path::new(&Store),

				&Motif,

				&Why,
			) {
				Ok(Text) => {
					println!("{Text}");

					Ok(())
				},

				Err(Why) => Err(crate::Runtime::Error::Enum::Knowledge(Why)),
			}
		},

		Some(Enum::Promote { Id, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			match crate::Mine::Promote(std::path::Path::new(&Store), &Id) {
				Ok(Text) => {
					println!("{Text}");

					Ok(())
				},

				Err(Why) => Err(crate::Runtime::Error::Enum::Knowledge(Why)),
			}
		},

		Some(Enum::Mine { Ledger, DryRun, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Path = std::path::Path::new(&Store);

			let At = Ledger.map(std::path::PathBuf::from);

			match crate::Mine::Round(Path, At.as_deref(), DryRun) {
				Ok(Text) => {
					print!("{Text}");

					Ok(())
				},

				Err(Why) => Err(crate::Runtime::Error::Enum::Knowledge(Why)),
			}
		},

		Some(Enum::Corpus { Session, Out, Split, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Path = std::path::Path::new(&Store);

			let Sessions:Vec<String> = match Session {
				Some(One) => vec![One],

				None => {
					M!(Store::Session::Read(Path) |> Default)
						.into_iter()
						.map(|Each| Each.Id)
						.collect()
				},
			};

			let Dir = match Out {
				Some(Path) => std::path::PathBuf::from(Path),

				None => LandRoot.join("Target").join("Sessions"),
			};

			let _ = std::fs::create_dir_all(&Dir);

			match Split {
				Some(Units) => {
					let Text = crate::Mine::Split(Path, Units, &Dir)
						.map_err(crate::Runtime::Error::Enum::Knowledge)?;

					println!("{Text}");

					return Ok(());
				},

				None => {},
			}

			let mut Written = 0usize;

			for Id in Sessions {
				let Text = M!(Store::Turn::Export(Path, &Id) |> Default);

				if Text.is_empty() {
					continue;
				}

				let At = Dir.join(format!("{Id}.jsonl"));

				match std::fs::write(&At, Text) {
					Ok(()) => {
						Written += 1;

						println!("corpus {} -> {}", Id, At.display());
					},

					Err(Why) => {
						eprintln!("not written {}: {Why}", At.display())
					},
				}
			}

			println!("corpus: {Written} session(s) exported");

			Ok(())
		},

		Some(Enum::Place { Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Count =
				crate::Knowledge::Placement::Fn(std::path::Path::new(&Store))
					.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!("placements	{Count} applied");

			Ok(())
		},

		Some(Enum::Pages { Variant, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Summary = crate::Knowledge::Pages::Fn(
				&LandRoot,

				std::path::Path::new(&Store),

				&Variant,
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!("{Summary}");

			Ok(())
		},

		Some(Enum::Workaround { Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let (Count, Obligations) =
				crate::Knowledge::Workaround::Fn(std::path::Path::new(&Store))
					.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!(
				"workarounds	{Count} written, obligations	{Obligations} \
				 written"
			);

			Ok(())
		},

		Some(Enum::Claim { Element, From, Kind, Variant, All, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			if All {
				let Count = crate::Knowledge::Claim::Declare_All(
					std::path::Path::new(&Store),
				)
				.map_err(crate::Runtime::Error::Enum::Knowledge)?;

				println!("claims	{Count} declared");

				return Ok(());
			}

			let Element = Element.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Claim needs --Element <name>",
				))
			})?;

			let From = From.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Claim needs --From <producer>",
				))
			})?;

			let Claim = crate::Knowledge::Claim::Declare(
				std::path::Path::new(&Store),

				&Element,

				&From,

				&Kind,

				&Variant,
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!(
				"claimed {} needs {} from {}",

				Claim.Element, Claim.Kind, Claim.From
			);

			Ok(())
		},

		Some(Enum::Parse { At }) => {
			let At = At.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Parse needs --At <file>",
				))
			})?;

			let Summary =
				Syntactic::Fn(std::path::Path::new(&At)).map_err(|Each| {
					crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
				})?;

			println!(
				"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",

				Summary.Language,

				Summary.Bytes,

				Summary.Items.len(),

				Summary.Imports.len()
			);

			for Each in &Summary.Items {
				println!("  {:<10} {}", Each.Kind, Each.Name);
			}

			for Each in &Summary.Imports {
				println!("  import     {Each}");
			}

			match crate::TypeCheck::Is_Script(std::path::Path::new(&At)) {
				true => {
					match crate::TypeCheck::Fn(
						std::path::Path::new(&At),

						false,

						true,
					) {
						Ok(Checked) => {
							println!(
								"  type check: {} error(s), {} warning(s) \
								 [tsrs]",
								Checked.Errors, Checked.Warnings
							);

							for Each in &Checked.Diagnostics {
								println!(
									"  {}({},{}): {} {}: {}",

									Each.Path,

									Each.Line,

									Each.Column,

									Each.Severity,

									Each.Code,

									Each.Message
								);
							}
						},

						Err(Cause) => {
							println!("  type check skipped: {Cause}");
						},
					}
				},

				false => {},
			}

			Ok(())
		},

		Some(Enum::TypeCheck { Path, Fast, SkipLibCheck }) => {
			let Checked = crate::TypeCheck::Fn(&Path, Fast, SkipLibCheck)
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			for Each in &Checked.Diagnostics {
				println!(
					"{}({},{}): {} {}: {}",

					Each.Path,

					Each.Line,

					Each.Column,

					Each.Severity,

					Each.Code,

					Each.Message
				);
			}

			println!(
				"TypeCheck: {} error(s), {} warning(s) [tsrs]",

				Checked.Errors, Checked.Warnings
			);

			match Checked.Errors {
				0 => Ok(()),

				_ => {
					Err(crate::Runtime::Error::Enum::Refused(format!(
						"{} type error(s)",

						Checked.Errors
					)))
				},
			}
		},

		Some(Enum::Duplicates { Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Groups =
				crate::Knowledge::Duplicate::Fn(std::path::Path::new(&Store))
					.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			if Groups.is_empty() {
				println!(
					"no duplicate digests: every artefact has its own bytes"
				);

				return Ok(());
			}

			println!("{} digest(s) claimed more than once", Groups.len());

			for Each in &Groups {
				println!("  {}  {}", Each.Digest, Each.Keys.join(" = "));
			}

			Ok(())
		},

		Some(Enum::Publish { Element, Kind, At, Variant, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Element = Element.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Publish needs --Element <name>",
				))
			})?;

			let At = At.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Publish needs --At <address>",
				))
			})?;

			let Artefact = crate::Knowledge::Publish::Fn(
				std::path::Path::new(&Store),

				&Element,

				&Kind,

				&At,

				&Variant,

				0,
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!(
				"published {} {} at {} digest {}",

				Artefact.Element, Artefact.Kind, Artefact.At, Artefact.Digest
			);

			Ok(())
		},

		Some(Enum::Ask { Element, Kind, Digest, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			// `--Digest` is the build's helper: one artefact's digest, alone on
			// the line, so a shell can capture it without parsing prose. A
			// package that needs "which build is this" asks this question
			// rather than grepping the table a human reads.
			if Digest {
				let (Element, Kind) =
					match (Element.as_deref(), Kind.as_deref()) {
						(Some(Element), Some(Kind)) => (Element, Kind),

						_ => {
							return Err(crate::Runtime::Error::Enum::Refused(
								"--Digest names one artefact: pass --Element \
								 and --Kind"
									.to_string(),
							));
						},
					};

				let One = crate::Knowledge::Ask::One(
					std::path::Path::new(&Store),

					Element,

					Kind,
				)
				.map_err(crate::Runtime::Error::Enum::Knowledge)?;

				println!("{}", One.Digest);

				return Ok(());
			}

			let Artefacts = crate::Knowledge::Ask::Fn(
				std::path::Path::new(&Store),

				Element.as_deref(),
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			let Artefacts:Vec<_> = Artefacts
				.into_iter()
				.filter(|Each| {
					match Kind.as_deref() {
						Some(Wanted) => Each.Kind == Wanted,

						None => true,
					}
				})
				.collect();

			println!("{} artefact(s) published", Artefacts.len());

			for Each in &Artefacts {
				println!(
					"  {:<18} {:<8} {:<44} {}",

					Each.Element, Each.Kind, Each.At, Each.Digest
				);
			}

			Ok(())
		},

		Some(Enum::Tick { Facts, Store }) => {
			let LandRoot = Root::Fn()?;

			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			let Outcome = crate::Knowledge::Round::Fn(
				std::path::Path::new(&Store),

				Facts.as_ref().map(|Each| std::path::Path::new(Each)),
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!("{Outcome}");

			let (Ready, Waiting) =
				crate::Knowledge::Claim::Ready(std::path::Path::new(&Store))
					.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!(
				"{} claim(s) ready, {} waiting",

				Ready.len(),

				Waiting.len()
			);

			for Each in &Ready {
				println!("  ready    {Each}");
			}

			for Each in &Waiting {
				println!("  waiting  {Each}");
			}

			// An unsettled or oscillating automaton is a failure, not a report.
			M!(Guard(
				Outcome.Converged,

				crate::Runtime::Error::Enum::Refused(format!(
					"the loop did not settle: {Outcome}"
				))
			));

			Ok(())
		},

		Some(Enum::Knowledge { Ingest, Store, Show }) => {
			let LandRoot = Root::Fn()?;

			// A stable address, not scratch: the store is derived, so it may be
			// rebuilt, but every verb must find it without being told where.
			let Store = Store.unwrap_or_else(|| {
				LandRoot
					.join("Target")
					.join("Knowledge.redb")
					.display()
					.to_string()
			});

			if Show {
				let (Count, Keys) = crate::Knowledge::Ingest::Show(
					std::path::Path::new(&Store),
				)
				.map_err(crate::Runtime::Error::Enum::Knowledge)?;

				println!("store {} holds {} service record(s)", Store, Count);

				for Each in Keys.iter().take(20) {
					println!("  {Each}");
				}

				return Ok(());
			}

			let Ingest = Ingest.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Knowledge needs --Ingest <facts.json> or --Show",
				))
			})?;

			let Count = crate::Knowledge::Ingest::Fn(
				std::path::Path::new(&Store),

				std::path::Path::new(&Ingest),
			)
			.map_err(crate::Runtime::Error::Enum::Knowledge)?;

			println!("ingested {} service record(s) into {}", Count, Store);

			Ok(())
		},

		Some(Enum::Resolve { Facts }) => {
			let Facts = Facts.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Resolve needs --Facts <services.json>",
				))
			})?;

			let Queue = crate::Resolve::Fn(std::path::Path::new(&Facts))
				.map_err(|Each| {
					crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
				})?;

			println!("resolved {} candidate(s) on the node side", Queue.len());

			for (At, Each) in Queue.iter().enumerate() {
				println!(
					"{:>3}  {:<44} {:>4} dependent(s)  {}",

					At + 1,

					Each.ID,

					Each.Dependents,

					Each.Module
				);
			}

			Ok(())
		},

		Some(Enum::Plan { Variant, Facts, Out, Check }) => {
			let Out = Out.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Plan needs --Out <plan.json>",
				))
			})?;

			if Check {
				let Plan = crate::Plan::Check(std::path::Path::new(&Out))
					.map_err(|Each| {
						crate::Runtime::Error::Enum::Knowledge(format!(
							"{Each}"
						))
					})?;

				println!(
					"plan {} variant={} inputs={} selection={}",

					Plan.Schema,

					Plan.Variant,

					Plan.Inputs.len(),

					Plan.Selection.len()
				);

				return Ok(());
			}

			let Facts = Facts.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Plan needs --Facts <services.json>",
				))
			})?;

			let Queue = crate::Resolve::Fn(std::path::Path::new(&Facts))
				.map_err(|Each| {
					crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
				})?;

			let Bytes = std::fs::read(&Facts)
				.map_err(crate::Runtime::Error::Enum::IO)?;

			let Inputs = vec![crate::Plan::Input {
				ID:Facts.clone(),

				Digest:crate::Identity::Digest::Type::Fn(&Bytes)
					.Text()
					.to_string(),
			}];

			let Selection = Queue
				.iter()
				.map(|Each| {
					crate::Plan::Selection {
						Digest:String::new(),

						// Nothing is expected of a subject until it is observed
						// once.
						ID:Each.ID.clone(),
					}
				})
				.collect();

			let Plan = crate::Plan::Write(
				std::path::Path::new(&Out),

				&Variant,

				Inputs,

				Selection,
			)
			.map_err(|Each| {
				crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
			})?;

			println!(
				"plan written: {} (variant {}, {} selected)",

				Out,

				Plan.Variant,

				Plan.Selection.len()
			);

			Ok(())
		},

		Some(Enum::Receipt { Subject, Variant, Tree, Facts, Out, Show }) => {
			let Out = Out.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Receipt needs --Out <receipt.json>",
				))
			})?;

			if Show {
				let Receipt = crate::Receipt::Show(std::path::Path::new(&Out))
					.map_err(|Each| {
						crate::Runtime::Error::Enum::Knowledge(format!(
							"{Each}"
						))
					})?;

				println!(
					"receipt {} subject={} variant={} observed={} verdict={}",

					Receipt.Schema,

					Receipt.Subject,

					Receipt.Variant,

					Receipt.Observed.len(),

					Receipt.Verdict
				);

				return Ok(());
			}

			let Tree = Tree.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Receipt needs --Tree <path>",
				))
			})?;

			let Receipt = match &Facts {
				Some(Facts) => {
					crate::Receipt::Observe(
						std::path::Path::new(&Out),

						&Subject,

						&Variant,

						std::path::Path::new(&Tree),

						std::path::Path::new(Facts),
					)
				},

				None => {
					crate::Receipt::Write(
						std::path::Path::new(&Out),

						&Subject,

						&Variant,

						std::path::Path::new(&Tree),

						"observed",
					)
				},
			}
			.map_err(|Each| {
				crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
			})?;

			println!(
				"receipt written: {} ({} row(s), subject {}, verdict {})",

				Out,

				Receipt.Observed.len(),

				Receipt.Subject,

				Receipt.Verdict
			);

			Ok(())
		},

		Some(Enum::Verify { A, B }) => {
			let A = A.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Verify needs --A <tree>",
				))
			})?;

			let B = B.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Verify needs --B <tree>",
				))
			})?;

			let Report = crate::Verify::Fn(
				std::path::Path::new(&A),

				std::path::Path::new(&B),
			)
			.map_err(|Each| {
				crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
			})?;

			if Report.Identical {
				println!("identical: {} file(s) compared", Report.Compared);

				return Ok(());
			}

			println!(
				"diverged: {} of {} file(s)",

				Report.Divergences.len(),

				Report.Compared
			);

			for Each in &Report.Divergences {
				println!("  {}  A={}  B={}", Each.Path, Each.A, Each.B);
			}

			if Report.Truncated {
				println!(
					"  (truncated at {} divergences)",

					crate::Verify::Replay::Cap
				);
			}

			// A gate that reports a divergence must fail, or it is a log line.
			Err(crate::Runtime::Error::Enum::Refused(format!(
				"replay diverged: {} file(s)",

				Report.Divergences.len()
			)))
		},

		Some(Enum::Reconcile { Plan, Receipt }) => {
			let Plan = Plan.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Reconcile needs --Plan <plan.json>",
				))
			})?;

			let Receipt = Receipt.ok_or_else(|| {
				crate::Runtime::Error::Enum::Refused(String::from(
					"Reconcile needs --Receipt <receipt.json>",
				))
			})?;

			let Delta = crate::Reconcile::Fn(
				std::path::Path::new(&Plan),

				std::path::Path::new(&Receipt),
			)
			.map_err(|Each| {
				crate::Runtime::Error::Enum::Knowledge(format!("{Each}"))
			})?;

			if Delta.Empty() {
				println!("reconciled: the receipt satisfies the plan");

				return Ok(());
			}

			println!(
				"missing {} \\ extra {} \\ changed {}",

				Delta.Missing.len(),

				Delta.Extra.len(),

				Delta.Changed.len()
			);

			for Each in &Delta.Missing {
				println!("  missing  {Each}");
			}

			for Each in &Delta.Extra {
				println!("  extra    {Each}");
			}

			for Each in &Delta.Changed {
				println!("  changed  {Each}");
			}

			Ok(())
		},

		Some(Enum::Policy) => {
			let Resolved = crate::Policy::Defaults::Fn();

			println!("{}", crate::Policy::Describe::Fn(&Resolved));

			Ok(())
		},

		Some(Enum::Scopes) => {
			let LandRoot = Root::Fn()?;

			let Resolved = crate::Policy::Defaults::Fn();

			crate::Policy::Scope::Show::Fn(&LandRoot, &Resolved, None)
		},

		Some(Enum::Invocation { Path }) => {
			Show_Record(
				&Path,

				"invocation",

				Operational::Activation::Invocation::Parse,

				|Each| Each.Check(),

				|Each| Each.Digest(),
			)
		},

		Some(Enum::ReceiptFile { Path }) => {
			Show_Record(
				&Path,

				"receipt",

				Operational::Activation::Receipt::Parse,

				|Each| Each.Check(),

				|Each| Each.Digest(),
			)
		},

		Some(Enum::Activation { Path }) => {
			Show_Record(
				&Path,

				"activation",

				Operational::Activation::Activation::Parse,

				|Each| Each.Check(),

				|Each| Each.Digest(),
			)
		},

		Some(Enum::Declare { Path, All }) => {
			let Text = Read_File(&Path)?;

			if All {
				let Rows = Factory::Declaration::All(&Text)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				crate::Runtime::Report::Line(
					Evidential::Word::Kind,

					&["Declarations", &Rows.len().to_string()],
				);

				for Each in &Rows {
					crate::Runtime::Report::Line(
						Evidential::Word::Note,

						&[
							&Each.Kind,

							&Each.Name,

							&Each.Field.len().to_string(),
						],
					);
				}

				return Ok(());
			}

			let Errors = Factory::Declaration::Errors(&Text)
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			crate::Runtime::Report::Line(
				Evidential::Word::Kind,

				&["Errors", &Errors.len().to_string()],
			);

			for Each in &Errors {
				crate::Runtime::Report::Line(
					Evidential::Word::Note,

					&[&Each.Name, &Each.Code, &Each.Message],
				);
			}

			Ok(())
		},

		Some(Enum::Gate { Out }) => {
			let LandRoot = Root::Fn()?;

			let mut Outcomes = crate::Gate::Fn();

			Outcomes.extend(crate::Gate::Shell::Fn(&LandRoot));

			match crate::Boundary::Check(&LandRoot) {
				Ok(Detail) => {
					Outcomes.push(crate::Gate::Outcome {
						Detail,
						Name:"MaintainBoundary".to_string(),
						Passed:true,
					});
				},

				Err(Detail) => {
					Outcomes.push(crate::Gate::Outcome {
						Detail,
						Name:"MaintainBoundary".to_string(),
						Passed:false,
					});
				},
			}

			match crate::Boundary::Check_Elements(&LandRoot) {
				Ok(Detail) => {
					Outcomes.push(crate::Gate::Outcome {
						Detail,
						Name:"ElementBoundary".to_string(),
						Passed:true,
					});
				},

				Err(Detail) => {
					Outcomes.push(crate::Gate::Outcome {
						Detail,
						Name:"ElementBoundary".to_string(),
						Passed:false,
					});
				},
			}

			let mut Failed:Vec<String> = Vec::new();

			let mut Lines = String::new();

			for Each in &Outcomes {
				let Word = match Each.Passed {
					true => Evidential::Word::Pass,

					false => Evidential::Word::Fail,
				};

				crate::Runtime::Report::Line(Word, &[&Each.Name, &Each.Detail]);

				Lines.push_str(&Evidential::Text(
					Word,

					&[&Each.Name, &Each.Detail],
				));

				Lines.push('\n');

				if !Each.Passed {
					Failed.push(Each.Name.clone());
				}
			}

			match Out {
				Some(Out) => {
					std::fs::write(&Out, Lines)
						.map_err(crate::Runtime::Error::Enum::IO)?;
				},

				None => {},
			}

			match Failed.is_empty() {
				true => Ok(()),

				false => {
					Err(crate::Runtime::Error::Enum::Refused(format!(
						"gates failed: {}",

						Failed.join(", ")
					)))
				},
			}
		},

		Some(Enum::Census { Tree, Out, ByCrate }) => {
			let Root = M!(Take_Some_Or(Tree, Path, {
				std::env::current_dir()
					.map_err(crate::Runtime::Error::Enum::IO)?
			}));

			if ByCrate {
				let Rows = crate::Census::By_Crate(&Root)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				for (Name, Each) in &Rows {
					crate::Runtime::Report::Line(
						Evidential::Word::Note,

						&[
							Name,

							&Each.Files.to_string(),

							&Each.Lines.to_string(),

							&Each.Tests.to_string(),
						],
					);
				}

				return Ok(());
			}

			let Counts = crate::Census::Fn(&Root)
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			crate::Runtime::Report::Line(
				Evidential::Word::Kind,

				&[
					"Census",

					&Counts.Files.to_string(),

					&Counts.Lines.to_string(),

					&Counts.Tests.to_string(),
				],
			);

			let Panic = [
				"Panic",

				&Counts.Unwraps.to_string(),

				&Counts.Expects.to_string(),

				&Counts.Panics.to_string(),

				&Counts.Unreachables.to_string(),

				&Counts.Todos.to_string(),

				&Counts.Unimplementeds.to_string(),
			];

			crate::Runtime::Report::Line(Evidential::Word::Note, &Panic);

			let Central = [
				"Census",

				&Counts.Raw_Cfg.to_string(),

				&Counts.Build_Script_Lines.to_string(),

				&Counts.Element_Assemblies.to_string(),

				&Counts.Materials.to_string(),
			];

			crate::Runtime::Report::Line(Evidential::Word::Kind, &Central);

			match Out {
				Some(Out) => {
					let Text = format!(
						"{}\n{}\n{}\n",

						Evidential::Text(
							Evidential::Word::Kind,

							&[
								"Census",

								&Counts.Files.to_string(),

								&Counts.Lines.to_string(),

								&Counts.Tests.to_string(),
							],
						),

						Evidential::Text(Evidential::Word::Note, &Panic),

						Evidential::Text(Evidential::Word::Kind, &Central)
					);

					std::fs::write(&Out, Text)
						.map_err(crate::Runtime::Error::Enum::IO)?;
				},

				None => {},
			}

			Ok(())
		},

		Some(Enum::Catalogue) => {
			Composite::Catalogue::Validate()
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			let Addresses = Composite::Catalogue::All_Addresses();

			crate::Runtime::Report::Line(
				Evidential::Word::Kind,

				&["Catalogue", &Composite::Catalogue::Count().to_string()],
			);

			for Each in Composite::Catalogue::Division::All() {
				crate::Runtime::Report::Line(
					Evidential::Word::Note,

					&[
						Each.Number(),

						Each.Name(),

						&Each.Operations().len().to_string(),
					],
				);
			}

			for Each in &Addresses {
				crate::Runtime::Report::Line(Evidential::Word::Note, &[Each]);
			}

			Ok(())
		},

		Some(Enum::Manifest { Path }) => {
			let Parsed = Factory::Report::Manifest::Read(&Path)
				.map_err(crate::Runtime::Error::Enum::Refused)?;

			Parsed.Check().map_err(crate::Runtime::Error::Enum::Refused)?;

			crate::Runtime::Report::Line(
				Evidential::Word::Kind,

				&["Manifest", &Parsed.Len().to_string(), &Parsed.Digest()],
			);

			Ok(())
		},

		Some(Enum::Cell { Path }) => {
			Show_Record(
				&Path,

				"cell",

				Compositional::Graph::Cell::Parse,

				|Each| Each.Check(),

				|Each| Each.Digest(),
			)
		},

		Some(Enum::Provider { Path }) => {
			let Text = Read_File(&Path)?;

			let Parsed =
				Composite::Provider::Parse(&Text).ok_or_else(|| {
					crate::Runtime::Error::Enum::Refused(
						"provider text did not parse".to_string(),
					)
				})?;

			Parsed.Check().map_err(crate::Runtime::Error::Enum::Refused)?;

			crate::Runtime::Report::Line(
				Evidential::Word::Done,

				&[&Path.display().to_string(), &Parsed.Name, &Parsed.Operation],
			);

			Ok(())
		},

		Some(Enum::Material { Path }) => {
			let Text = Read_File(&Path)?;

			let Parsed =
				Composite::Material::Parse(&Text).ok_or_else(|| {
					crate::Runtime::Error::Enum::Refused(
						"material text did not parse".to_string(),
					)
				})?;

			Parsed.Check().map_err(crate::Runtime::Error::Enum::Refused)?;

			let Address = M!(Parsed.Address() |> Default);

			crate::Runtime::Report::Line(
				Evidential::Word::Done,

				&[&Path.display().to_string(), &Address],
			);

			Ok(())
		},

		Some(Enum::Assembly { Path }) => {
			match Path {
				Some(Path) => {
					let Text = Read_File(&Path)?;

					let Parsed =
						Composite::Assembly::Parse(&Text).ok_or_else(|| {
							crate::Runtime::Error::Enum::Refused(
								"assembly text did not parse".to_string(),
							)
						})?;

					Parsed
						.Check()
						.map_err(crate::Runtime::Error::Enum::Refused)?;

					crate::Runtime::Report::Line(
						Evidential::Word::Done,

						&[&Path.display().to_string(), &Parsed.Digest()],
					);

					crate::Runtime::Report::Line(
						Evidential::Word::Note,

						&[
							"Declaration",

							&Parsed.Materials.len().to_string(),

							&Parsed.Requires.len().to_string(),

							&Parsed.Provides.len().to_string(),
						],
					);
				},

				None => {
					let Declaration = crate::Assembly::Declaration();

					Declaration
						.Check()
						.map_err(crate::Runtime::Error::Enum::Refused)?;

					let Graph = crate::Assembly::Graph()
						.map_err(crate::Runtime::Error::Enum::Refused)?;

					let Root = Compositional::Graph::Node::Assembly(
						Declaration.Name.clone(),
					);

					crate::Runtime::Report::Line(
						Evidential::Word::Kind,

						&[
							"Assembly",

							&Declaration.Name,

							&crate::Assembly::Addresses().len().to_string(),

							&Graph.Nodes.len().to_string(),

							&Graph.Connections.len().to_string(),

							&Graph.Closure(&Root).len().to_string(),
						],
					);

					crate::Runtime::Report::Line(
						Evidential::Word::Note,

						&[
							"Declaration",

							&Declaration.Materials.len().to_string(),

							&Declaration.Requires.len().to_string(),

							&Declaration.Provides.len().to_string(),
						],
					);
				},
			}

			Ok(())
		},

		Some(Enum::Graph { Path }) => {
			let Parsed = match Path {
				Some(Path) => {
					let Text = Read_File(&Path)?;

					let Parsed = Compositional::Graph::Connective::Parse(&Text)
						.map_err(|Why| {
							crate::Runtime::Error::Enum::Refused(Why.Text())
						})?;

					M!(Guard(
						Parsed.Check_Digest(),

						crate::Runtime::Error::Enum::Refused(
							"graph digest does not match its text".to_string()
						)
					));

					Parsed
						.Validate()
						.map_err(crate::Runtime::Error::Enum::Refused)?;

					crate::Runtime::Report::Line(
						Evidential::Word::Done,

						&[&Path.display().to_string(), &Parsed.Digest],
					);

					Parsed
				},

				None => {
					let Out = crate::Assembly::Graph()
						.map_err(crate::Runtime::Error::Enum::Refused)?;

					crate::Runtime::Report::Line(
						Evidential::Word::Done,

						&["Maintain", &Out.Digest],
					);

					Out
				},
			};

			crate::Runtime::Report::Line(
				Evidential::Word::Kind,

				&[
					"Graph",

					&Parsed.Nodes.len().to_string(),

					&Parsed.Connections.len().to_string(),

					&Parsed.Roots().len().to_string(),

					&Parsed.Leaves().len().to_string(),
				],
			);

			for Each in &Parsed.Nodes {
				let Label = format!("{Each:?}");

				let Degree = format!(
					"{}/{}/{}/{}",

					Parsed.Out(Each).len(),

					Parsed.In(Each).len(),

					Parsed.Neighbors(Each).len(),

					Parsed.Closure(Each).len()
				);

				crate::Runtime::Report::Line(
					Evidential::Word::Note,

					&[&Label, &Degree],
				);
			}

			let Roots = Parsed
				.Roots()
				.iter()
				.map(|Each| format!("{Each:?}"))
				.collect::<Vec<_>>()
				.join(", ");

			let Leaves = Parsed
				.Leaves()
				.iter()
				.map(|Each| format!("{Each:?}"))
				.collect::<Vec<_>>()
				.join(", ");

			crate::Runtime::Report::Line(
				Evidential::Word::Note,

				&["Roots", &Roots],
			);

			crate::Runtime::Report::Line(
				Evidential::Word::Note,

				&["Leaves", &Leaves],
			);

			Ok(())
		},

		Some(Enum::Dev) => {
			for Each in Pulse::Drained() {
				let Field:Vec<&str> =
					Each.Field.iter().map(String::as_str).collect();

				println!("{}", Evidential::Text(Each.Word, &Field));
			}

			Ok(())
		},

		Some(Enum::Repository { Operation, DryRun, Name, Tree }) => {
			let LandRoot = Root::Fn()?;

			// The operation acts on the repository the working directory is
			// in, unless `--Tree` asks for every repository below the root.
			// The policy is read from the Land root either way.
			let Scope = match Tree {
				true => LandRoot.clone(),

				false => {
					crate::Repository::Open::Fn(
						&std::env::current_dir()
							.map_err(crate::Runtime::Error::Enum::IO)?,
					)?
					.Path
				},
			};

			crate::Repository::Run::Fn(
				&Scope,

				Tree,

				Operation,

				DryRun,

				Name.as_deref(),
			)
		},

		Some(Enum::Update {
			Operation,
			Mode,
			Ecosystem,
			DryRun,
			Dangerous,
			Install,
		}) => {
			let LandRoot = Root::Fn()?;

			let mut Resolved = crate::Policy::Defaults::Fn();

			match Mode {
				Some(Chosen) => Resolved.Mode = Chosen,

				None => {},
			}

			match Dangerous {
				true => Resolved.Dangerous.Dependents = true,

				false => {},
			}

			let Operation = M!(Take_Some_Or(
				Operation,

				Chosen,

				crate::Update::Verb::Enum::Apply
			));

			crate::Update::Run::Fn(
				&LandRoot, &Resolved, Operation, Ecosystem, DryRun, Install,
			)
		},

		Some(Enum::Format { Only, DryRun }) => {
			let LandRoot = Root::Fn()?;

			crate::Format::Run::Fn(&LandRoot, Only, DryRun)
		},

		Some(Enum::Codegen { Operation, DryRun, Check }) => {
			let LandRoot = Root::Fn()?;

			let Changed =
				crate::Codegen::Run::Fn(&LandRoot, Operation, DryRun || Check)?;

			if Check && Changed {
				eprintln!(
					"codegen: the tree is not what the generator would write"
				);

				std::process::exit(1);
			}

			Ok(())
		},

		Some(Enum::Documentation { Operation, Only, DryRun }) => {
			let LandRoot = Root::Fn()?;

			let Operation = M!(Take_Some_Or(
				Operation,

				Chosen,

				crate::Documentation::Verb::Enum::Render
			));

			crate::Documentation::Run::Fn(&LandRoot, Operation, &Only, DryRun)
		},

		Some(Enum::Template { DryRun, Check, Out }) => {
			let LandRoot = Root::Fn()?;

			let Changed = crate::Template::Run::Fn(
				&LandRoot,

				DryRun || Check,

				Out.as_deref(),
			)?;

			if Check && Changed {
				eprintln!(
					"template: an Element index is not what its templates \
					 render"
				);

				std::process::exit(1);
			}

			Ok(())
		},

		Some(Enum::Derive {
			Source,
			Out,
			Revision,
			Type,
			Dependency,
			DryRun,
		}) => {
			let LandRoot = Root::Fn()?;

			crate::Derive::Run::Fn(
				&LandRoot,

				&Source,

				&Out,

				Revision.as_deref(),

				&Type,

				&Dependency,

				DryRun,
			)
		},

		Some(Enum::Script {
			Operation,
			Action,
			Name,
			Event,
			Property,
			DryRun,
		}) => {
			let LandRoot = Root::Fn()?;

			crate::Script::Run::Fn(
				&LandRoot,

				Operation,

				Action,

				Name.as_deref(),

				Event.as_deref(),

				&Property,

				DryRun,
			)
		},

		Some(Enum::Release { Version, From, To, DryRun, Apply }) => {
			let LandRoot = Root::Fn()?;

			crate::Release::Plan::Fn(
				&LandRoot,

				&Version,

				From.as_deref(),

				To.as_deref(),

				DryRun,

				Apply,
			)
		},

		Some(Enum::Integration { Apply }) => {
			let LandRoot = Root::Fn()?;

			crate::Integration::Fn(&LandRoot, Apply)
		},

		Some(Enum::List { Fork, Org, DryRun }) => {
			let LandRoot = Root::Fn()?;

			match Fork {
				true => crate::Inventory::Fork::Fn(&LandRoot, &Org, DryRun),

				false => {
					let Resolved = crate::Policy::Defaults::Fn();

					crate::Inventory::Manifest::Fn(&LandRoot, &Resolved)
				},
			}
		},

		Some(Enum::Test { Check, DryRun, Telemetry, Target }) => {
			let LandRoot = Root::Fn()?;

			match Telemetry {
				true => crate::Test::Telemetry::Fn(&LandRoot, &Target, DryRun),

				false => crate::Test::Run::Fn(&LandRoot, Check, DryRun),
			}
		},

		Some(Enum::Transfer {
			Source,
			Destination,
			Repository,
			SourceOrg,
			DestinationOrg,
			DryRun,
			Apply,
		}) => {
			let LandRoot = Root::Fn()?;

			match Repository.is_empty() {
				false => {
					let DestinationOrg = M!(DestinationOrg |> Default);

					crate::Transfer::Repository::Fn(
						&LandRoot,

						&SourceOrg,

						&DestinationOrg,

						&Repository,

						DryRun || !Apply,
					)
				},

				true => {
					let Source = M!(Source |> Default);

					let Destination = M!(Destination |> Default);

					crate::Transfer::Copy::Fn(
						std::path::Path::new(&Source),

						std::path::Path::new(&Destination),

						DryRun,

						Apply,
					)
				},
			}
		},

		Some(Enum::Console { Store, Publish, Run }) => {
			match (Publish, Run) {
				(true, _) | (_, true) => {
					let LandRoot = Root::Fn()?;

					match Run {
						true => crate::Viewer::Publish::Run(&LandRoot),

						false => crate::Viewer::Publish::Fn(&LandRoot),
					}
					.map_err(crate::Runtime::Error::Enum::Refused)
				},

				(false, false) => {
					crate::Console::Fn(Store)
						.map_err(crate::Runtime::Error::Enum::Refused)?;

					Ok(())
				},
			}
		},

		Some(Enum::Debug) => {
			let LandRoot = Root::Fn()?;

			crate::Debug::Fn(&LandRoot)
		},

		Some(Enum::Build { Argument }) => {
			crate::Build::CLI::Fn(&Argument, Argument.Command.clone())
		},

		Some(Enum::Infer { DryRun }) => crate::Build::Infer::CLI(DryRun),

		Some(Enum::Substitute { Service, DryRun }) => {
			crate::Build::Substitute::CLI(&Service, DryRun)
		},

		Some(Enum::Run { Argument }) => {
			crate::Run::CLI::Fn(&Argument, Argument.Command.clone())
		},

		Some(Enum::Eliminate { Argument }) => {
			crate::CLI::Eliminate::Run::Fn(&crate::CLI::Eliminate::Struct {
				DryRun:Argument.DryRun,

				Glob:Argument.Glob,

				InlineComments:Argument.InlineComments,

				MaxSize:Argument.MaxSize,

				Path:Argument.Path,

				Reformat:Argument.Reformat,

				Verbose:Argument.Verbose,
			})
		},

		Some(Enum::Container { Operation }) => {
			let LandRoot = Root::Fn()?;

			crate::Container::Run_Fn(&LandRoot, Operation)
		},

		Some(Enum::Legacy { Command }) => {
			let LandRoot = Root::Fn()?;

			let (Program, Args) = match Command.split_first() {
				Some((Program, Args)) => (Program, Args),

				None => {
					return Err(crate::Runtime::Error::Enum::Refused(
						"legacy: name a command after `--`".to_string(),
					));
				},
			};

			let Borrowed:Vec<&str> =
				Args.iter().map(|Each| Each.as_str()).collect();

			let Done = crate::Runtime::Command::Run::Fn(
				Program, &Borrowed, &LandRoot,
			)?;

			print!("{}{}", Done.Stdout, Done.Stderr);

			match Done.Code {
				0 => Ok(()),

				Code => {
					Err(crate::Runtime::Error::Enum::Refused(format!(
						"legacy: {} exited {}",

						Program, Code
					)))
				},
			}
		},

		None => Ok(()),
	}
}

pub mod Argument;

pub mod Verb;
