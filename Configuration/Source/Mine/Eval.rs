//! # Mine::Eval: verify a held-out split
//!
//! ## Contract
//!
//! - `Fn(<Dir>) -> Result<String, String>`: verify the split has no shared
//!   session and each eval session is a contiguous turn chain with digests.
//! - `MUST` refuse a session that appears on both sides (mechanism: the
//!   `Mut.contains` check).
//! - `MUST` require every eval session's turns to be a contiguous chain from 1
//!   with non-empty input/output digests (mechanism: `Guard`).
//!
//! ## Limits
//!
//! - Reads the whole `Train.jsonl` and `Eval.jsonl` into memory.
//! - Does not verify the split digest against a recorded one.

/// Evaluate a held-out split: read `Train.jsonl` and `Eval.jsonl` under `Dir`,
/// verify the two sides share no session, and verify each eval session's turns
/// are a contiguous chain from 1 with recorded input/output digests.
///
/// # Errors
///
/// Returns an error string when a JSON line cannot be parsed, when a session
/// appears on both sides, or when a chain check fails.
pub fn Fn(Dir:&Path) -> Result<String, String> {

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

					(
						Session,

						Seqs,

						Contiguous && Turns.iter().all(|(_, Has)| *Has),
					)
				})
				.collect())
		};

	let Train_Sessions = Sessions(&Train)?;

	let Eval_Sessions = Sessions(&Eval)?;

	let Mut:bbtree::unsync::BBTreeSet<&str> =
		Train_Sessions.iter().map(|(ID, ..)| ID.as_str()).collect();

	for (ID, ..) in &Eval_Sessions {
		if Mut.contains(ID.as_str()) {
			return Err(format!(
				"session `{ID}` appears on both sides of the split"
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

	let Digest = Projective::File::Digest_Of::Fn(&format!("{Train}{Eval}"));

	Ok(format!(
		"eval\tsessions={} turns={Turns} chain=ok digest={Digest}",

		Eval_Sessions.len()
	))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
