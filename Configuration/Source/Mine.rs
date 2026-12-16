//! # Mine: one miner round over the assembly port
//!
//! ## What this is
//!
//! One round of the miner operating procedure: walk the `Procedure/Assembly`
//! hooks (`begin -> derive -> gate -> measure -> apply -> settle -> retire`),
//! run one step per hook, and print what the round measured and proposed.
//!
//! ## Why it exists
//!
//! The tools exist (`Mined`, `Candidate`, `Check::Run`, `Replay`, `Session`,
//! `Turn`) but nothing drove them as one lifecycle. The port is the stable
//! contract; the round is the procedure that uses it.
//!
//! ## What it refuses
//!
//! - A failed gate: a round with diagnostics is refused before it proposes.
//! - A missing transition: a hook the port's machine does not answer is an
//!   error, not a silent skip.
//! - A hardcoded ledger path: the caller passes the ledger file, or none.
//! - A write under `--DryRun`: the round only prints.

use std::{
	io::Write as _,
	path::{Path, PathBuf},
};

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

	Open.sort_by(|A, B| {
		Rank(&A.Motif)
			.cmp(&Rank(&B.Motif))
			.then_with(|| Test_Sample(&A.Sample).cmp(&Test_Sample(&B.Sample)))
			.then_with(|| B.Count.cmp(&A.Count))
			.then_with(|| B.Modules.cmp(&A.Modules))
			.then_with(|| A.Motif.cmp(&B.Motif))
	});

	Open
}

/// Propose up to three unclaimed motifs that are not already candidates.
/// With `DryRun`, the ids are returned and nothing is written.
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
		Id:format!("Ignore-{Motif}"),

		Subject:Motif.to_string(),

		Kind:String::from("Ignore"),

		Why:Why.to_string(),

		Gate:String::from("review"),
	}
}

/// Triage every unclaimed mined motif: record an `Ignore` decision for each
/// and claim it, in one write. A motif is never silently skipped.
pub fn Triage(Store:&Path, Why:&str) -> Result<String, String> {
	let mut Mined = Store::Mined::Read(Store)?;

	let mut Decisions = Store::Decision::Read(Store).unwrap_or_default();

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

	let Keys = Store::Reducer::Run(Store, "Keys::Collect")?;

	Ok(format!("triage\tignored={Count} {Keys}"))
}

/// Record an `Ignore` decision for a mined motif that is not a fact kind and
/// claim it so the review frontier moves past it. A rejected motif is a
/// recorded decision, never a silent skip.
pub fn Ignore(Store:&Path, Motif:&str, Why:&str) -> Result<String, String> {
	let mut Rows = Store::Decision::Read(Store).unwrap_or_default();

	let Row = Ignore_Row(Motif, Why);

	let Id = Row.Id.clone();

	match Rows.iter().position(|Each| Each.Id == Row.Id) {
		Some(Index) => Rows[Index] = Row,

		None => Rows.push(Row),
	}

	Store::Decision::Write(Store, &Rows)?;

	Store::Mined::Claim(Store, Motif)?;

	let Keys = Store::Reducer::Run(Store, "Keys::Collect")?;

	Ok(format!("ignored\tdecision={Id} motif={Motif} {Keys}"))
}

/// Deterministic held-out split: a session whose id digest modulo `Units` is
/// zero goes to `Eval.jsonl`, the rest to `Train.jsonl` under `Dir`. The
/// split is by digest, never by hand; the summary carries the split digest.
pub fn Split(Store:&Path, Units:u32, Dir:&Path) -> Result<String, String> {
	if Units == 0 {
		return Err(String::from("split needs a positive unit count"));
	}

	let Sessions:Vec<String> = Store::Session::Read(Store)
		.unwrap_or_default()
		.into_iter()
		.map(|Each| Each.Id)
		.collect();

	let _ = std::fs::create_dir_all(Dir);

	let mut Train = String::new();

	let mut Eval = String::new();

	let mut Train_Count = 0usize;

	let mut Eval_Count = 0usize;

	for Id in Sessions {
		let Text = Store::Turn::Export(Store, &Id).unwrap_or_default();

		if Text.is_empty() {
			continue;
		}

		let Digest = Store::Model::Digest_Of(&Id);

		let Byte = u32::from_str_radix(&Digest[..2], 16).unwrap_or(0);

		if Byte % Units == 0 {
			Eval.push_str(&Text);

			if !Text.ends_with('\n') {
				Eval.push('\n');
			}

			Eval_Count += 1;
		} else {
			Train.push_str(&Text);

			if !Text.ends_with('\n') {
				Train.push('\n');
			}

			Train_Count += 1;
		}
	}

	std::fs::write(Dir.join("Train.jsonl"), &Train)
		.map_err(|Why| format!("{Why}"))?;

	std::fs::write(Dir.join("Eval.jsonl"), &Eval)
		.map_err(|Why| format!("{Why}"))?;

	let Split_Digest = Store::Model::Digest_Of(&format!(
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
pub fn Eval(Dir:&Path) -> Result<String, String> {
	let Train =
		std::fs::read_to_string(Dir.join("Train.jsonl")).unwrap_or_default();

	let Eval =
		std::fs::read_to_string(Dir.join("Eval.jsonl")).unwrap_or_default();

	let Sessions =
		|Text:&str| -> Result<Vec<(String, Vec<u64>, bool)>, String> {
			let mut Map:std::collections::BTreeMap<String, Vec<(u64, bool)>> =
				std::collections::BTreeMap::new();

			for Line in Text.lines() {
				if Line.trim().is_empty() {
					continue;
				}

				let Value:serde_json::Value = (serde_json::from_str(Line))
					.map_err(|Each| format!("{Each}"))?;

				let Session = Value
					.get("Session")
					.and_then(|Each| Each.as_str())
					.unwrap_or_default()
					.to_string();

				let Seq = Value
					.get("Seq")
					.and_then(|Each| Each.as_u64())
					.unwrap_or(0);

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

	let Mut:std::collections::BTreeSet<&str> =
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

	if !Chain {
		return Err(String::from(
			"an eval session's turns are not a contiguous chain with digests",
		));
	}

	let Digest = Store::Model::Digest_Of(&format!("{Train}{Eval}"));

	Ok(format!(
		"eval\tsessions={} turns={Turns} chain=ok digest={Digest}",
		Eval_Sessions.len()
	))
}

/// Promote an admitted `FactKind` candidate: write the `FactKind` row, claim
/// the mined motif, and refresh the derived keys. A candidate that is not an
/// admitted `FactKind` is refused.
pub fn Promote(Store:&Path, Id:&str) -> Result<String, String> {
	let Candidates = Store::Candidate::Read(Store)?;

	let Some(One) = Candidates.iter().find(|Each| Each.Id == Id) else {
		return Err(format!("candidate `{Id}` is absent"));
	};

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
		Id:Motif.clone(),

		Node:String::from("CallExpression"),

		Callee:Motif.clone(),

		Arg:String::from("0"),

		Form:String::from("Any"),

		Value:String::from("Literal"),

		Fields:vec![
			String::from("Id"),
			String::from("Module"),
			String::from("Line"),
		],

		Key:String::from("Id"),

		Side:String::from("both"),

		Derivation:String::from("mined"),

		Claimed:true,
	};

	let mut Rows = Store::FactKind::Read(Store).unwrap_or_default();

	match Rows.iter().position(|Each| Each.Id == Row.Id) {
		Some(Index) => Rows[Index] = Row,

		None => Rows.push(Row),
	}

	Store::FactKind::Write(Store, &Rows)?;

	Store::Mined::Claim(Store, &Motif)?;

	let Keys = Store::Reducer::Run(Store, "Keys::Collect")?;

	Ok(format!("promoted\tcandidate={Id} factkind={Motif} claimed=true {Keys}"))
}

/// One miner round. Returns the printed summary; `--DryRun` writes nothing.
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

	let Input =
		Store::Replay::Fn(Store).map(|One| One.Digest).unwrap_or_default();

	let Mined = Store::Mined::Read(Store).unwrap_or_default();

	let Candidates = Store::Candidate::Read(Store).unwrap_or_default();

	let Unclaimed = Unclaimed(&Mined);

	let mut State = String::from("Idle");

	let mut Out = String::new();

	let mut Proposed:Vec<String> = Vec::new();

	let mut Metric = String::new();

	let mut Refused:Option<String> = None;

	for Hook in &Port.Hooks {
		let Some(Next) = Step(&State, Hook) else {
			return Err(format!(
				"the assembly machine has no transition from `{State}` on \
				 `{Hook}`"
			));
		};

		State = Next;

		match Hook.as_str() {
			"begin" => {
				Out.push_str(&format!(
					"begin\tmotifs={} unclaimed={} candidates={}\n",
					Mined.len(),
					Unclaimed.len(),
					Candidates.len()
				));
			},

			"derive" => {
				if DryRun {
					Out.push_str(&format!(
						"derive	stored mined rows: {} claimed, {} unclaimed \
						 (dry run)\n",
						Mined.len() - Unclaimed.len(),
						Unclaimed.len()
					));
				} else {
					let Keys = Store::Reducer::Run(Store, "Keys::Collect")?;

					Out.push_str(&format!(
						"derive	stored mined rows: {} claimed, {} unclaimed; \
						 {}\n",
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

				Out.push_str(&format!(
					"gate\tdiagnostics={} errors={}\n",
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

				Out.push_str(&format!("measure\t{Metric}\n"));
			},

			"apply" => {
				if Refused.is_some() {
					Out.push_str("apply\tskipped (gate refused)\n");
				} else {
					Proposed = Propose(Store, &Mined, &Candidates, DryRun)?;

					Out.push_str(&format!(
						"apply\tproposed={} {}\n",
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
					Out.push_str("settle\tdry run, nothing written\n");
				} else {
					let Output = Store::Replay::Fn(Store)
						.map(|One| One.Digest)
						.unwrap_or_default();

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

					if let Some(At) = Ledger {
						let Line = serde_json::json!({
							"session": Session,
							"metric": Metric,
							"proposed": Proposed,
							"input": Input,
							"output": Output,
						});

						if let Some(Parent) = At.parent() {
							let _ = std::fs::create_dir_all(Parent);
						}

						let mut File = std::fs::OpenOptions::new()
							.create(true)
							.append(true)
							.open(At)
							.map_err(|Why| {
								format!("ledger {}: {Why}", At.display())
							})?;

						writeln!(File, "{Line}").map_err(|Why| {
							format!("ledger {}: {Why}", At.display())
						})?;
					}

					let Keys = Store::Reducer::Run(Store, "Keys::Collect")?;

					Out.push_str(&format!(
						"settle	session={Session} turn=1 ledger={} keys={}\n",
						Ledger
							.map(|Each| Each.display().to_string())
							.unwrap_or_else(|| String::from("-")),
						Keys
					));
				}
			},

			"retire" => {
				Out.push_str("retire\tnothing to retire\n");
			},

			Other => {
				Out.push_str(&format!("{Other}\tno step\n"));
			},
		}
	}

	if State != "Retired" {
		return Err(format!(
			"the assembly machine ended in `{State}`, not `Retired`"
		));
	}

	if let Some(Why) = Refused {
		Out.push_str(&format!("refused\t{Why}\n"));

		return Err(Why);
	}

	Ok(Out)
}

/// The default ledger path a caller may pass (no path is hardcoded here).
pub fn Ledger_Path(Base:&Path) -> PathBuf { Base.join("Ledger.jsonl") }
