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
//! - Streams `Train.jsonl` and `Eval.jsonl` line-by-line in bounded chunks; a
//!   missing or invalid-UTF-8 file counts as empty.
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
	let Train_Path = Dir.join("Train.jsonl");

	let Eval_Path = Dir.join("Eval.jsonl");

	let Train_Sessions = Sessions(&Train_Path)?;

	let Eval_Sessions = Sessions(&Eval_Path)?;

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

	let mut Stream = Hosted::Digest::Stream::DigestStream::New();

	for Path in [&Train_Path, &Eval_Path] {
		if Hosted::Digest::Stream::Read_Text(Path).is_ok() {
			let _ = Hosted::Digest::Stream::Read_Chunks(Path, |Chunk| {
				Stream.Update(Chunk);

				Ok(())
			});
		}
	}

	let Digest = Stream.Finish();

	Ok(format!(
		"eval\tsessions={} turns={Turns} chain=ok digest={Digest}",
		Eval_Sessions.len()
	))
}

/// Reads one JSONL split file line-by-line; a missing or unreadable file
/// yields an empty session map.
fn Sessions(Path:&Path) -> Result<Vec<(String, Vec<u64>, bool)>, String> {
	let Ok(Handle) = std::fs::File::open(Path) else {
		return Ok(Vec::new());
	};

	let mut Map:BBTreeMap<String, Vec<(u64, bool)>> = BBTreeMap::new();

	for Line in std::io::BufReader::new(Handle).lines() {
		let Ok(Line) = Line else {
			return Ok(Vec::new());
		};

		if Line.trim().is_empty() {
			continue;
		}

		let Value:serde_json::Value = M!(serde_json::from_str(&Line) |> Text)?;

		let Session = M!(Value
			|> Key("Session")
			|> Texted
			|> Map(|Each| Each.to_string())
			|> Default);

		let Seq = M!(Value |> Key("Seq") |> Numbered |> Or(0));

		let Digests = ["Input_Digest", "Output_Digest"].iter().all(|Key| {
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
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn streams_large_jsonl_splits_and_preserves_empty_file_semantics() {
		let Root = TestSupport::Scratch::Dir::Fn("land-mine-eval", "root");

		let Padding = "x".repeat(200_000);

		let Train = format!(
			"{{\"Session\":\"train-1\",\"Seq\":1,\"Input_Digest\":\"a\",\"Output_Digest\":\"b\",\"Pad\":\"{Padding}\"}}\n"
		);

		let Eval = format!(
			"{{\"Session\":\"eval-1\",\"Seq\":1,\"Input_Digest\":\"a\",\"Output_Digest\":\"b\",\"Pad\":\"{Padding}\"}}\n{{\"Session\":\"eval-1\",\"Seq\":2,\"Input_Digest\":\"c\",\"Output_Digest\":\"d\"}}\n"
		);

		std::fs::write(Root.join("Train.jsonl"), &Train).expect("train");

		std::fs::write(Root.join("Eval.jsonl"), &Eval).expect("eval");

		let Summary = Fn(&Root).expect("evaluate large split");

		assert!(Summary.contains("sessions=1 turns=2 chain=ok"), "{Summary}");

		assert!(
			Summary.contains(&format!(
				"digest={}",
				Hosted::Digest::Bytes::Fn(format!("{Train}{Eval}").as_bytes())
			)),
			"{Summary}"
		);

		std::fs::write(Root.join("Eval.jsonl"), [0xffu8]).expect("invalid eval");

		let Invalid = Fn(&Root).expect("invalid eval counts as empty");

		assert!(Invalid.contains("sessions=0 turns=0 chain=ok"), "{Invalid}");

		assert!(
			Invalid.contains(&format!(
				"digest={}",
				Hosted::Digest::Bytes::Fn(Train.as_bytes())
			)),
			"{Invalid}"
		);

		let Empty = Root.join("empty");

		std::fs::create_dir_all(&Empty).expect("empty dir");

		let Missing = Fn(&Empty).expect("missing splits count as empty");

		assert!(Missing.contains("sessions=0 turns=0 chain=ok"), "{Missing}");

		assert!(
			Missing.contains(&format!(
				"digest={}",
				Hosted::Digest::Bytes::Fn(b"")
			)),
			"{Missing}"
		);

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

use std::io::BufRead;

use std::path::Path;

use bbtree::unsync::BBTreeMap;
