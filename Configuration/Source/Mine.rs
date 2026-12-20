//! # Mine: one miner round over the assembly port
//!
//! ## Contract
//!
//! - `Round(Store, Ledger, DryRun) -> Result<String, String>`: walk the
//!   `Procedure/Assembly` hooks (`begin -> derive -> gate -> measure -> apply
//!   -> settle -> retire`), run one step per hook, and return the printed
//!   summary.
//! - `Rank(Motif) -> u8`: rank declaration-shaped motifs first (0), `create*`
//!   second (1), others last (2).
//! - `Unclaimed(Mined) -> Vec<&Store::Mined::Type>`: unclaimed motifs in review
//!   order: rank, production before test, frequency, modules, name.
//! - `Propose(Store, Mined, Candidates, DryRun) -> Result<Vec<String>,
//!   String>`: propose up to three unclaimed motifs not already candidates;
//!   `DryRun` writes nothing.
//! - `Triage(Store, Why) -> Result<String, String>`: record an `Ignore`
//!   decision for every unclaimed motif and claim it.
//! - `Ignore(Store, Motif, Why) -> Result<String, String>`: record an `Ignore`
//!   decision for one motif and claim it.
//! - `Split(Store, Units, Dir) -> Result<String, String>`: split sessions
//!   deterministically into `Train.jsonl` and `Eval.jsonl` by the first digest
//!   byte modulo `Units`.
//! - `Eval(Dir) -> Result<String, String>`: verify the split has no shared
//!   session and each eval session is a contiguous turn chain with digests.
//! - `Promote(Store, Id) -> Result<String, String>`: promote an admitted
//!   `FactKind` candidate, claim its motif and refresh keys.
//! - `Ledger_Path(Base) -> PathBuf`: default ledger path `Base/Ledger.jsonl`.
//! - `MUST` refuse a gate with error diagnostics before proposing (`Refused`
//!   flag).
//! - `MUST NOT` write under `DryRun`.
//! - Refuses a missing port transition: returns an error naming state and hook
//!   (mechanism: `Let_Some` match).
//! - Refuses a candidate that is absent, not `FactKind` or not `Admitted` in
//!   `Promote` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not hardcode a ledger path; the caller passes `Ledger` or `None`.
//! - `Split` ignores a failure to create `Dir` and refuses only `Units == 0`.
//! - Does not skip the remaining hooks after a gate refusal; it prevents
//!   `apply` and `settle` writes and the round returns `Err`.
//!
//! Because: the tools existed but nothing drove them as one lifecycle.

use std::{
	io::Write as _,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeMap;

/// Rank a motif by how likely it names a declaration surface: `register*`,
/// `define*`, `declare*`, `contribute*`, `provide*`, `appendMenu*` first,
/// `create*` second, everything else last.
pub fn Rank(Motif:&str) -> u8 {

	let Lower = Motif.to_lowercase();

	if ["register", "define", "declare", "contribute", "provide", "appendmenu"]
		.iter()
		.any(|Each| Lower.starts_with(Each))

	{
		0
	} else if Lower.starts_with("create") {
		1
	} else {
		2
	}
}

/// Whether a motif's sample comes from a test path: test fixtures call the
/// same names but rank after production declaration surfaces.
fn Test_Sample(Sample:&str) -> bool {

	Sample.contains("/test/") || Sample.starts_with("test/")
}

/// The unclaimed mined motifs in review order: declaration-shaped first, then
/// production samples before test samples, then by frequency, modules, name.
pub fn Unclaimed(Mined:&[Store::Mined::Type]) -> Vec<&Store::Mined::Type> {

	let mut Open:Vec<&Store::Mined::Type> =
		Mined.iter().filter(|Each| !Each.Claimed).collect();

	Open.sort_by_cached_key(|Each| {
		(
			Rank(&Each.Motif),

			Test_Sample(&Each.Sample),

			std::cmp::Reverse(Each.Count),

			std::cmp::Reverse(Each.Modules),

			Each.Motif.clone(),
		)
	});

	Open
}

/// Propose up to three unclaimed motifs that are not already candidates.
/// With `DryRun`, the ids are returned and nothing is written.
///
/// # Errors
///
/// Returns an error string when writing a proposed candidate fails.
pub fn Propose(
	Store:&Path,

	Mined:&[Store::Mined::Type],

	Candidates:&[Store::Candidate::Type],

	DryRun:bool,
) -> Result<Vec<String>, String> {

	let mut Proposed = Vec::new();

	for Each in Unclaimed(Mined)
		.iter()
		.filter(|Each| {
			let Id = format!("motif-{}", Each.Motif);

			!Candidates.iter().any(|One| One.Id == Id)
		})
		.take(3)

	{
		let Id = format!("motif-{}", Each.Motif);

		if !DryRun {
			let Evidence = vec![format!(
				"count={} modules={} sample={}",

				Each.Count, Each.Modules, Each.Sample
			)];

			Store::Candidate::Propose(
				Store,

				&Id,

				&Each.Motif,

				"FactKind",

				"mined",

				&Evidence,

				"Rest-facts",
			)?;
		}

		Proposed.push(Id);
	}

	Ok(Proposed)
}

/// One `Ignore` decision row for a mined motif.
fn Ignore_Row(Motif:&str, Why:&str) -> Store::Decision::Type {

	Store::Decision::Type {
		Gate:String::from("review"),

		Id:format!("Ignore-{Motif}"),

		Kind:String::from("Ignore"),

		Subject:Motif.to_string(),

		Why:Why.to_string(),
	}
}

/// Triage every unclaimed mined motif: record an `Ignore` decision for each
/// and claim it, then write the decision list and the mined rows. A motif is
/// never silently skipped.
///
/// # Errors
///
/// Returns an error string when reading or writing the decisions or mined
/// rows, or running the reducer, fails.
pub fn Triage(Store:&Path, Why:&str) -> Result<String, String> {

	let mut Mined = Store::Mined::Read(Store)?;

	let mut Decisions = M!(Store::Decision::Read(Store) |> Default);

	let mut Count = 0usize;

	for Row in &mut Mined {
		if Row.Claimed {
			continue;
		}

		let Decision = Ignore_Row(&Row.Motif, Why);

		match Decisions.iter().position(|Each| Each.Id == Decision.Id) {
			Some(Index) => Decisions[Index] = Decision,

			None => Decisions.push(Decision),
		}

		Row.Claimed = true;

		Count += 1;
	}

	Store::Decision::Write(Store, &Decisions)?;

	Store::Mined::Write(Store, &Mined)?;

	let Keys = Store::Reducer::Run(Store, "Key::Collect")?;

	Ok(format!("triage\tignored={Count} {Keys}"))
}

/// Record an `Ignore` decision for a mined motif that is not a fact kind and
/// claim it so the review frontier moves past it. A rejected motif is a
/// recorded decision, never a silent skip.
///
/// # Errors
///
/// Returns an error string when reading or writing decisions, claiming the
/// motif, or running the reducer fails.
pub fn Ignore(Store:&Path, Motif:&str, Why:&str) -> Result<String, String> {

	let mut Rows = M!(Store::Decision::Read(Store) |> Default);

	let Row = Ignore_Row(Motif, Why);

	let Id = Row.Id.clone();

	match Rows.iter().position(|Each| Each.Id == Row.Id) {
		Some(Index) => Rows[Index] = Row,

		None => Rows.push(Row),
	}

	Store::Decision::Write(Store, &Rows)?;

	Store::Mined::Claim(Store, Motif)?;

	let Keys = Store::Reducer::Run(Store, "Key::Collect")?;

	Ok(format!("ignored\tdecision={Id} motif={Motif} {Keys}"))
}

/// Deterministic held-out split: a session whose digest's first byte modulo
/// `Units` is zero goes to `Eval.jsonl`, the rest to `Train.jsonl` under
/// `Dir`. The split is by digest, never by hand; the summary carries the
/// split digest.
///
/// # Errors
///
/// Returns an error string when `Units` is zero, when reading sessions fails,
/// or when writing either output file fails.
pub fn Split(Store:&Path, Units:u32, Dir:&Path) -> Result<String, String> {

	if Units == 0 {
		return Err(String::from("split needs a positive unit count"));
	}

	let Sessions:Vec<String> = M!(Store::Session::Read(Store) |> Default)
		.into_iter()
		.map(|Each| Each.Id)
		.collect();

	let _ = Hosted::File::Ensure(Dir);

	let mut Train = Hosted::Text::Builder::New();

	let mut Eval = Hosted::Text::Builder::New();

	let mut Train_Count = 0usize;

	let mut Eval_Count = 0usize;

	for Id in Sessions {
		let Text = M!(Store::Turn::Export(Store, &Id) |> Default);

		if Text.is_empty() {
			continue;
		}

		let Digest = Projective::File::Digest_Of(&Id);

		let Byte = u32::from_str_radix(&Digest[..2], 16).unwrap_or(0);

		if Byte % Units == 0 {
			match Text.ends_with('\n') {
				true => Eval.Text(&Text),

				false => Eval.Line(&Text),
			};

			Eval_Count += 1;
		} else {
			match Text.ends_with('\n') {
				true => Train.Text(&Text),

				false => Train.Line(&Text),
			};

			Train_Count += 1;
		}
	}

	let Train = Train.Finish();

	let Eval = Eval.Finish();

	Hosted::File::Write(&Dir.join("Train.jsonl"), &Train)?;

	Hosted::File::Write(&Dir.join("Eval.jsonl"), &Eval)?;

	let Split_Digest = Projective::File::Digest_Of(&format!(
		"{Train_Count}:{Eval_Count}:{}:{}",

		Train.len(),

		Eval.len()
	));

	Ok(format!(
		"split\ttrain={Train_Count} eval={Eval_Count} digest={Split_Digest} \
		 out={}",
		Dir.display()
	))
}

/// Evaluate a held-out split: read `Train.jsonl` and `Eval.jsonl` under `Dir`,
/// verify the two sides share no session, and verify each eval session's turns
/// are a contiguous chain from 1 with recorded input/output digests.
///
/// # Errors
///
/// Returns an error string when a JSON line cannot be parsed, when a session
/// appears on both sides, or when a chain check fails.
pub fn Eval(Dir:&Path) -> Result<String, String> {

	let Train = M!(std::fs::read_to_string(Dir.join("Train.jsonl")) |> Default);

	let Eval = M!(std::fs::read_to_string(Dir.join("Eval.jsonl")) |> Default);

	let Sessions =
		|Text:&str| -> Result<Vec<(String, Vec<u64>, bool)>, String> {
			let mut Map:BBTreeMap<String, Vec<(u64, bool)>> = BBTreeMap::new();

			for Line in Text.lines() {
				if Line.trim().is_empty() {
					continue;
				}

				let Value:serde_json::Value =
					M!(serde_json::from_str(Line) |> Text)?;

				let Session = M!(Value
					|> Key("Session")
					|> Texted
					|> Map(|Each| Each.to_string())
					|> Default);

				let Seq = M!(Value |> Key("Seq") |> Numbered |> Or(0));

				let Digests =
					["Input_Digest", "Output_Digest"].iter().all(|Key| {
						Value
							.get(*Key)
							.and_then(|Each| Each.as_str())
							.map(|Each| !Each.is_empty())
							.unwrap_or(false)
					});

				Map.entry(Session).or_default().push((Seq, Digests));
			}

			Ok(Map
				.into_iter()
				.map(|(Session, Turns)| {
					let mut Seqs:Vec<u64> =
						Turns.iter().map(|(Seq, _)| *Seq).collect();

					Seqs.sort_unstable();

					let Contiguous = Seqs
						.iter()
						.enumerate()
						.all(|(Index, Seq)| *Seq == Index as u64 + 1);

					let Digests = Turns.iter().all(|(_, Has)| *Has);

					(Session, Seqs, Contiguous && Digests)
				})
				.collect())
		};

	let Train_Sessions = Sessions(&Train)?;

	let Eval_Sessions = Sessions(&Eval)?;

	let Mut:bbtree::unsync::BBTreeSet<&str> =
		Train_Sessions.iter().map(|(Id, ..)| Id.as_str()).collect();

	for (Id, ..) in &Eval_Sessions {
		if Mut.contains(Id.as_str()) {
			return Err(format!(
				"session `{Id}` appears on both sides of the split"
			));
		}
	}

	let Turns:usize = Eval_Sessions.iter().map(|(_, Seqs, _)| Seqs.len()).sum();

	let Chain = Eval_Sessions.iter().all(|(_, _, Ok_)| *Ok_);

	M!(Guard(
		Chain,

		String::from(
			"an eval session's turns are not a contiguous chain with digests"
		)
	));

	let Digest = Projective::File::Digest_Of(&format!("{Train}{Eval}"));

	Ok(format!(
		"eval\tsessions={} turns={Turns} chain=ok digest={Digest}",

		Eval_Sessions.len()
	))
}

/// Promote an admitted `FactKind` candidate: write the `FactKind` row, claim
/// the mined motif, and refresh the derived keys. A candidate that is not an
/// admitted `FactKind` is refused.
///
/// # Errors
///
/// Returns an error string when the candidate is absent, not a `FactKind`,
/// not `Admitted`, or when writing or reducing fails.
pub fn Promote(Store:&Path, Id:&str) -> Result<String, String> {

	let Candidates = Store::Candidate::Read(Store)?;

	let One =
		M!(Let_Some(Candidates.iter().find(|Each| Each.Id == Id), One, {
			return Err(format!("candidate `{Id}` is absent"));
		}));

	if One.Kind != "FactKind" {
		return Err(format!("candidate `{Id}` is not a FactKind"));
	}

	if One.Status != "Admitted" {
		return Err(format!(
			"candidate `{Id}` is not admitted (status `{}`)",

			One.Status
		));
	}

	let Motif = One.Subject.clone();

	let Row = Store::FactKind::Type {
		Arg:String::from("0"),

		Callee:Motif.clone(),

		Claimed:true,

		Derivation:String::from("mined"),

		Field:vec![
			String::from("Id"),

			String::from("Module"),

			String::from("Line"),
		],

		Form:String::from("Any"),

		Id:Motif.clone(),

		Key:String::from("Id"),

		Node:String::from("CallExpression"),

		Side:String::from("both"),

		Value:String::from("Literal"),
	};

	let mut Rows = M!(Store::FactKind::Read(Store) |> Default);

	match Rows.iter().position(|Each| Each.Id == Row.Id) {
		Some(Index) => Rows[Index] = Row,

		None => Rows.push(Row),
	}

	Store::FactKind::Write(Store, &Rows)?;

	Store::Mined::Claim(Store, &Motif)?;

	let Keys = Store::Reducer::Run(Store, "Key::Collect")?;

	Ok(format!("promoted\tcandidate={Id} factkind={Motif} claimed=true {Keys}"))
}

/// One miner round. Returns the printed summary; `--DryRun` writes nothing.
///
/// # Errors
///
/// Returns an error string when the assembly port or its machine is absent,
/// when a hook has no transition, when the gate refuses the round, or when a
/// store operation fails.
pub fn Round(
	Store:&Path,

	Ledger:Option<&Path>,

	DryRun:bool,
) -> Result<String, String> {

	let Port = Store::Port::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Procedure/Assembly")
		.ok_or_else(|| String::from("the assembly port is not declared"))?;

	let Machine = Store::Port::Lifecycle(&Port);

	if Machine.is_empty() {
		return Err(String::from("the assembly port derives no machine"));
	}

	let Step = |From:&str, Event:&str| -> Option<String> {
		Machine
			.iter()
			.find(|Each| Each.From == From && Each.Event == Event)
			.map(|Each| Each.To.clone())
	};

	let Input = M!(Store::Replay::Fn(Store).map(|One| One.Digest) |> Default);

	let Mined = M!(Store::Mined::Read(Store) |> Default);

	let Candidates = M!(Store::Candidate::Read(Store) |> Default);

	let Unclaimed = Unclaimed(&Mined);

	let mut State = String::from("Idle");

	let mut Out = Hosted::Text::Builder::New();

	let mut Proposed:Vec<String> = Vec::new();

	let mut Metric = String::new();

	let mut Refused:Option<String> = None;

	for Hook in &Port.Hooks {
		let Next = M!(Let_Some(Step(&State, Hook), Next, {
			return Err(format!(
				"the assembly machine has no transition from `{State}` on \
				 `{Hook}`"
			));
		}));

		State = Next;

		match Hook.as_str() {
			"begin" => {
				Out.Line(&format!(
					"begin	motifs={} unclaimed={} candidates={}",

					Mined.len(),

					Unclaimed.len(),

					Candidates.len()
				));
			},

			"derive" => {
				if DryRun {
					Out.Line(&format!(
						"derive	stored mined rows: {} claimed, {} unclaimed \
						 (dry run)",
						Mined.len() - Unclaimed.len(),

						Unclaimed.len()
					));
				} else {
					let Keys = Store::Reducer::Run(Store, "Key::Collect")?;

					Out.Line(&format!(
						"derive	stored mined rows: {} claimed, {} unclaimed; \
						 {}",
						Mined.len() - Unclaimed.len(),

						Unclaimed.len(),

						Keys
					));
				}
			},

			"gate" => {
				let Diagnostics = Store::Check::Run(Store)?;

				let Errors = Diagnostics
					.iter()
					.filter(|Each| Each.Severity == "Error")
					.count();

				Out.Line(&format!(
					"gate	diagnostics={} errors={}",

					Diagnostics.len(),

					Errors
				));

				if Errors > 0 {
					let First:Vec<String> = Diagnostics
						.iter()
						.filter(|Each| Each.Severity == "Error")
						.take(3)
						.map(|Each| {
							format!(
								"{} {}: {}",

								Each.Check, Each.Subject, Each.Message
							)
						})
						.collect();

					Refused = Some(format!(
						"the round is refused: {Errors} error diagnostic(s): \
						 {}",
						First.join("; ")
					));
				}
			},

			"measure" => {
				let Admitted = Candidates
					.iter()
					.filter(|Each| Each.Status == "Admitted")
					.count();

				Metric = format!(
					"motifs={} unclaimed={} candidates={} admitted={}",

					Mined.len(),

					Unclaimed.len(),

					Candidates.len(),

					Admitted
				);

				Out.Line(&format!("measure	{Metric}"));
			},

			"apply" => {
				if Refused.is_some() {
					Out.Line("apply	skipped (gate refused)");
				} else {
					Proposed = Propose(Store, &Mined, &Candidates, DryRun)?;

					Out.Line(&format!(
						"apply	proposed={} {}",

						Proposed.len(),

						if Proposed.is_empty() {
							String::new()
						} else {
							Proposed.join(",")
						}
					));
				}
			},

			"settle" => {
				if DryRun || Refused.is_some() {
					Out.Line("settle	dry run, nothing written");
				} else {
					let Output = M!(Store::Replay::Fn(Store).map(|One| One.Digest) |> Default);

					let Now = std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|Each| Each.as_secs())
						.unwrap_or(0);

					let Session = format!("mine-{Now}");

					Store::Session::Ensure(
						Store,

						&Session,

						&Now.to_string(),

						"1",

						"Active",
					)?;

					Store::Turn::Record(
						Store,

						&Session,

						"Model",

						"mine",

						&[],

						&Input,

						&Output,

						&Proposed,

						"ok",
					)?;

					match Ledger {
						Some(At) => {
							let Line = serde_json::json!({
								"input": Input,
								"metric": Metric,
								"output": Output,
								"proposed": Proposed,
								"session": Session,
							});

							match At.parent() {
								Some(Parent) => {
									let _ = std::fs::create_dir_all(Parent);
								},

								None => {},
							}

							let mut File = std::fs::OpenOptions::new()
								.create(true)
								.append(true)
								.open(At)
								.map_err(|Why| {
									format!("ledger {}: {Why}", At.display())
								})?;

							let Line = Hosted::Line::End(&Line.to_string());

							File.write_all(Line.as_bytes()).map_err(|Why| {
								format!("ledger {}: {Why}", At.display())
							})?;
						},

						None => {},
					}

					let Keys = Store::Reducer::Run(Store, "Key::Collect")?;

					Out.Line(&format!(
						"settle	session={Session} turn=1 ledger={} keys={}",

						Ledger
							.map(|Each| Each.display().to_string())
							.unwrap_or_else(|| String::from("-")),

						Keys
					));
				}
			},

			"retire" => {
				Out.Line("retire	nothing to retire");
			},

			Other => {
				Out.Line(&format!("{Other}	no step"));
			},
		}
	}

	if State != "Retired" {
		return Err(format!(
			"the assembly machine ended in `{State}`, not `Retired`"
		));
	}

	match Refused {
		Some(Why) => {
			Out.Line(&format!("refused	{Why}"));

			return Err(Why);
		},

		None => {},
	}

	Ok(Out.Finish())
}

/// The default ledger path a caller may pass (no path is hardcoded here).
pub fn Ledger_Path(Base:&Path) -> PathBuf { Base.join("Ledger.jsonl") }
