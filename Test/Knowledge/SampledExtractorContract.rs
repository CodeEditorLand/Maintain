//! # LibraryMaintain::Test::Knowledge::SampledExtractorContract: procedurally sampled extractor contract
//!
//! ## Contract
//!
//! - The sample set is derived procedurally from the pinned VS Code source:
//!   every product `.ts`/`.tsx` file under
//!   `Dependency/Microsoft/Dependency/Editor/src` that mentions a construct,
//!   stratified by construct kind (`registerCommand`, `services.set` /
//!   `registerSingleton`), sorted by relative path and sampled every `len /
//!   5`-th file (deterministic).
//! - Expected values stay independent of the extractor: a simple lexical reader
//!   (first quoted literal after the callee) supplies the expected command ids;
//!   oracle-free invariants hold - every recognized command id appears in the
//!   sampled file text, `Receipt.Candidate == Recognized + Unsupported`, and
//!   `Candidate <=` the simple call-site count.
//! - Reports per-kind coverage (sites in corpus vs recognized vs unsupported)
//!   and writes the manifest to `Target/ExtractorSample.json`.
//!
//! ## Limits
//!
//! - The simple reader is a lexical scan, not a parser: it does not resolve
//!   identifiers, member expressions or template literals.
//! - Covers the two TS-reading extractor families (`Command`, `Registration`);
//!   other extractors keep their pinned-source tests in `ExtractorEnvironment`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};

/// The crate root (`Element/Maintain`).
fn Root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

/// The Land root (`../..` from the crate root).
fn LandRoot() -> PathBuf {
	Root()
		.parent()
		.and_then(|Each| Each.parent())
		.expect("land root")
		.to_path_buf()
}

/// The pinned VS Code TypeScript source root.
fn Upstream() -> PathBuf {
	LandRoot().join("Dependency/Microsoft/Dependency/Editor/src")
}

/// Whether a relative path names a test fixture rather than product source.
fn IsTest(Relative:&str) -> bool {
	let Segments:Vec<&str> = Relative.split('/').collect();

	if Segments
		.iter()
		.any(|Each| matches!(*Each, "test" | "tests" | "__tests__"))
	{
		return true;
	}

	let Name = Segments.last().copied().unwrap_or("");

	Name.ends_with(".test.ts")
		|| Name.ends_with(".test.tsx")
		|| Name.ends_with(".test.mts")
}

/// Every product `.ts`/`.tsx` file mentioning `Needle`, sorted by relative
/// path.
fn Files(Needle:&str) -> Vec<(PathBuf, String)> {
	let Source = Upstream();

	let mut Out:Vec<(PathBuf, String)> = Vec::new();

	for Entry in walkdir::WalkDir::new(&Source) {
		let Ok(Entry) = Entry else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		if Extension != Some("ts") && Extension != Some("tsx") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(&Source) else {
			continue;
		};

		let Relative = Relative.to_string_lossy().replace('\\', "/");

		if IsTest(&Relative) {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		if Text.contains(Needle) {
			Out.push((Path.to_path_buf(), Relative));
		}
	}

	Out.sort_by(|Left, Right| Left.1.cmp(&Right.1));

	Out
}

/// Deterministic stratified sample: every `len / Max`-th file, at most `Max`.
fn Sample(Files:&[(PathBuf, String)], Max:usize) -> Vec<(PathBuf, String)> {
	let Stride = std::cmp::max(1, Files.len() / Max.max(1));

	Files.iter().step_by(Stride).take(Max).cloned().collect()
}

/// The first quoted string literal after `Callee(` - a simple lexical reader,
/// independent of the extractor.
fn Literal_After(Text:&str, Callee:&str) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	let Bytes = Text.as_bytes();

	let Needle = format!("{Callee}(");

	let Needle_Bytes = Needle.as_bytes();

	let mut Index = 0;

	while Index < Bytes.len() {
		if Bytes[Index..].starts_with(Needle_Bytes) {
			let mut At = Index + Needle_Bytes.len();

			while At < Bytes.len() && (Bytes[At] as char).is_whitespace() {
				At += 1;
			}

			if At < Bytes.len() && (Bytes[At] == b'"' || Bytes[At] == b'\'') {
				let Quote = Bytes[At];

				let Start = At + 1;

				let mut End = Start;

				while End < Bytes.len()
					&& Bytes[End] != Quote
					&& Bytes[End] != b'\n'
				{
					End += 1;
				}

				if End < Bytes.len() && Bytes[End] == Quote && End > Start {
					Out.push(Text[Start..End].to_string());
				}
			}

			Index += Needle_Bytes.len();
		} else {
			Index += 1;
		}
	}

	Out
}

/// Write the manifest to `Target/ExtractorSample.json`.
fn Manifest(Value:&serde_json::Value) {
	let At = LandRoot().join("Target/ExtractorSample.json");

	if let Some(Dir) = At.parent() {
		let _ = std::fs::create_dir_all(Dir);
	}

	let _ = std::fs::write(
		&At,
		serde_json::to_string_pretty(Value).unwrap_or_default(),
	);
}

/// Sampled `registerCommand` contract: extractor ids agree with the simple
/// reader and every recognized id appears in the sampled file text.
#[test]
fn Command_RegisterCommand_Sampled() {
	let Corpus = Files("registerCommand(");

	assert!(
		Corpus.len() >= 5,
		"the corpus has registerCommand files: {}",
		Corpus.len()
	);

	let Picked = Sample(&Corpus, 5);

	let mut Corpus_Total = 0usize;

	let mut Recognized_Total = 0usize;

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for (Path, Relative) in &Picked {
		let Text = std::fs::read_to_string(Path).expect("read");

		let Oracle = Literal_After(&Text, "registerCommand");

		let Found = CommandExtract::Fn(&Text, Relative)
			.expect("the sampled module is extracted");

		let Ids:Vec<&str> = Found
			.Registration
			.iter()
			.filter(|Each| Each.Kind == "Command")
			.map(|Each| Each.Command.as_str())
			.collect();

		for Id in &Ids {
			assert!(
				Text.contains(Id),
				"recognized id {Id} appears in {Relative}"
			);

			assert!(
				Oracle.iter().any(|Each| Each == Id),
				"extractor id {Id} is not in the simple reader's set {Oracle:?} for {Relative}"
			);
		}

		Corpus_Total += Oracle.len();

		Recognized_Total += Ids.len();

		Rows.push(serde_json::json!({
			"Corpus":Oracle.len(),
			"File":Relative,
			"Recognized":Ids.len(),
		}));
	}

	let Unsupported = Corpus_Total.saturating_sub(Recognized_Total);

	println!(
		"coverage registerCommand: corpus={Corpus_Total} recognized={Recognized_Total} \
		 unsupported={Unsupported} (sampled {} of {} files)",
		Picked.len(),
		Corpus.len()
	);

	Manifest(&serde_json::json!({
		"Corpus":Corpus_Total,
		"Files":Corpus.len(),
		"Kind":"registerCommand",
		"Recognized":Recognized_Total,
		"Rows":Rows,
		"Sampled":Picked.len(),
		"Unsupported":Unsupported,
	}));
}

/// Sampled `services.set` / `registerSingleton` contract: the receipt invariant
/// holds and the candidate count never exceeds the simple call-site count.
#[test]
fn Registration_Sampled_Invariants() {
	let Corpus = Files("services.set(");

	assert!(
		Corpus.len() >= 5,
		"the corpus has services.set files: {}",
		Corpus.len()
	);

	let Picked = Sample(&Corpus, 5);

	let mut Corpus_Total = 0usize;

	let mut Candidate_Total = 0usize;

	let mut Recognized_Total = 0usize;

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for (Path, Relative) in &Picked {
		let Text = std::fs::read_to_string(Path).expect("read");

		let Receipt = RegistrationExtract::Receipt(&Text, Relative)
			.expect("the sampled module is counted");

		assert_eq!(
			Receipt.Unsupported,
			Receipt.Candidate - Receipt.Recognized,
			"candidate == recognized + unsupported in {Relative}"
		);

		let Calls = Text.matches("services.set(").count()
			+ Text.matches("registerSingleton(").count();

		assert!(
			(Receipt.Candidate as usize) <= Calls,
			"candidate {} <= call sites {Calls} in {Relative}",
			Receipt.Candidate
		);

		Corpus_Total += Calls;

		Candidate_Total += Receipt.Candidate as usize;

		Recognized_Total += Receipt.Recognized as usize;

		Rows.push(serde_json::json!({
			"Calls":Calls,
			"Candidate":Receipt.Candidate,
			"File":Relative,
			"Recognized":Receipt.Recognized,
			"Unsupported":Receipt.Unsupported,
		}));
	}

	let Unsupported = Corpus_Total.saturating_sub(Recognized_Total);

	println!(
		"coverage registration: corpus={Corpus_Total} candidate={Candidate_Total} \
		 recognized={Recognized_Total} unsupported={Unsupported} \
		 (sampled {} of {} files)",
		Picked.len(),
		Corpus.len()
	);

	Manifest(&serde_json::json!({
		"Candidate":Candidate_Total,
		"Corpus":Corpus_Total,
		"Files":Corpus.len(),
		"Kind":"services.set",
		"Recognized":Recognized_Total,
		"Rows":Rows,
		"Sampled":Picked.len(),
		"Unsupported":Unsupported,
	}));
}
