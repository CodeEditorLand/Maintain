//! # Mine::Round: one miner round over the assembly port
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Ledger>, <DryRun>) -> Result<String, String>`: walk the
//!   `Procedure/Assembly` hooks (`begin -> derive -> gate -> measure -> apply
//!   -> settle -> retire`), run one step per hook, and return the printed
//!   summary.
//! - `MUST NOT` write under `DryRun` (mechanism: the `DryRun` guards in
//!   `derive`, `apply` and `settle`).
//! - `MUST` refuse a gate with error diagnostics before proposing (mechanism:
//!   the `Refused` flag).
//! - Refuses a missing port transition naming state and hook (mechanism:
//!   `Let_Some` match).
//!
//! ## Limits
//!
//! - Does not skip the remaining hooks after a gate refusal; it prevents
//!   `apply` and `settle` writes and the round returns `Err`.
//! - Requires the machine to end in `Retired`.

/// One miner round. Returns the printed summary; `--DryRun` writes nothing.
///
/// # Errors
///
/// Returns an error string when the assembly port or its machine is absent,
/// when a hook has no transition, when the gate refuses the round, or when a
/// store operation fails.
pub fn Fn(
	Store:&Path,

	Ledger:Option<&Path>,

	DryRun:bool,
) -> Result<String, String> {
	let Port = Store::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Assembly")
		.ok_or_else(|| String::from("the assembly port is not declared"))?;

	let Machine = Store::Workflow::Port::Lifecycle::Fn(&Port);

	if Machine.is_empty() {
		return Err(String::from("the assembly port derives no machine"));
	}

	let Step = |From:&str, Event:&str| -> Option<String> {
		Machine
			.iter()
			.find(|Each| Each.From == From && Each.Event == Event)
			.map(|Each| Each.To.clone())
	};

	let Input = M!(Store::Foundation::Replay::Fn(Store).map(|One| One.Digest) |> Default);

	let Mined = M!(Store::Knowledge::Mined::Read(Store) |> Default);

	let Candidates = M!(Store::Knowledge::Candidate::Read(Store) |> Default);

	let Unclaimed = super::Unclaimed::Fn(&Mined);

	let mut State = String::from("Idle");

	let mut Out = Hosted::Text::Builder::Struct::New();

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
					"begin\tmotifs={} unclaimed={} candidates={}",
					Mined.len(),
					Unclaimed.len(),
					Candidates.len()
				));
			},

			"derive" => {
				if DryRun {
					Out.Line(&format!(
						"derive\tstored mined rows: {} claimed, {} unclaimed \
						 (dry run)",
						Mined.len() - Unclaimed.len(),
						Unclaimed.len()
					));
				} else {
					Out.Line(&format!(
						"derive\tstored mined rows: {} claimed, {} unclaimed; \
						 {}",
						Mined.len() - Unclaimed.len(),
						Unclaimed.len(),
						Store::Flow::Reducer::Run::Fn(Store, "Key::Collect")?
					));
				}
			},

			"gate" => {
				let Diagnostics = Store::Build::Check::Run::Fn(Store)?;

				let Errors = Diagnostics
					.iter()
					.filter(|Each| Each.Severity == "Error")
					.count();

				Out.Line(&format!(
					"gate\tdiagnostics={} errors={}",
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

				Out.Line(&format!("measure\t{Metric}"));
			},

			"apply" => {
				if Refused.is_some() {
					Out.Line("apply\tskipped (gate refused)");
				} else {
					Proposed =
						super::Propose::Fn(Store, &Mined, &Candidates, DryRun)?;

					Out.Line(&format!(
						"apply\tproposed={} {}",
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
					Out.Line("settle\tdry run, nothing written");
				} else {
					let Output = M!(Store::Foundation::Replay::Fn(Store).map(|One| One.Digest) |> Default);

					let Now = std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|Each| Each.as_secs())
						.unwrap_or(0);

					let Session = format!("mine-{Now}");

					Store::Knowledge::Session::Ensure::Fn(
						Store,
						&Session,
						&Now.to_string(),
						"1",
						"Active",
					)?;

					Store::Knowledge::Turn::Record::Fn(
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

							if let Some(Parent) = At.parent() {
								std::fs::create_dir_all(Parent).map_err(
									|Why| {
										format!(
											"ledger directory {}: {Why}",
											Parent.display()
										)
									},
								)?;
							}

							let mut File = std::fs::OpenOptions::new()
								.create(true)
								.append(true)
								.open(At)
								.map_err(|Why| {
									format!("ledger {}: {Why}", At.display())
								})?;

							File.write_all(
								Hosted::Line::End::Fn(&Line.to_string())
									.as_bytes(),
							)
							.map_err(|Why| {
								format!("ledger {}: {Why}", At.display())
							})?;
						},

						None => {},
					}

					Out.Line(&format!(
						"settle\tsession={Session} turn=1 ledger={} keys={}",
						Ledger
							.map(|Each| Each.display().to_string())
							.unwrap_or_else(|| String::from("-")),
						Store::Flow::Reducer::Run::Fn(Store, "Key::Collect")?
					));
				}
			},

			"retire" => {
				Out.Line("retire\tnothing to retire");
			},

			Other => {
				Out.Line(&format!("{Other}\tno step"));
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
			Out.Line(&format!("refused\t{Why}"));

			return Err(Why);
		},

		None => {},
	}

	Ok(Out.Finish())
}

use std::{io::Write as _, path::Path};
