//! # Test::Knowledge::SampledExtractorContract::Command::Command_RegisterCommand_Sampled: Sampled `registerCommand` contract: extractor ids agree with the simple

/// Sampled `registerCommand` contract: extractor ids agree with the simple
/// reader and every recognized id appears in the sampled file text.
#[test]
fn Fn() {

	let Corpus = crate::Support::Files::Fn("registerCommand(");

	assert!(
		Corpus.len() >= 5,

		"the corpus has registerCommand files: {}",

		Corpus.len()
	);

	let Picked = crate::Support::Sample::Fn(&Corpus, 5);

	let mut Corpus_Total = 0usize;

	let mut Recognized_Total = 0usize;

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for (Path, Relative) in &Picked {
		let Text = std::fs::read_to_string(Path).expect("read");

		let Oracle =
			crate::Support::Literal_After::Fn(&Text, "registerCommand");

		let Found = CommandExtract::Fn::Fn(&Text, Relative)
			.expect("the sampled module is extracted");

		let IDs:Vec<&str> = Found
			.Registration
			.iter()
			.filter(|Each| Each.Kind == "Command")
			.map(|Each| Each.Command.as_str())
			.collect();

		for ID in &IDs {
			assert!(
				Text.contains(ID),

				"recognized id {ID} appears in {Relative}"
			);

			assert!(
				Oracle.iter().any(|Each| Each == ID),

				"extractor id {ID} is not in the simple reader's set {Oracle:?} for {Relative}"
			);
		}

		Corpus_Total += Oracle.len();

		Recognized_Total += IDs.len();

		Rows.push(serde_json::json!({
			"Corpus":Oracle.len(),
			"File":Relative,
			"Recognized":IDs.len(),
		}));
	}

	let Unsupported = Corpus_Total.saturating_sub(Recognized_Total);

	println!(
		"coverage registerCommand: corpus={Corpus_Total} recognized={Recognized_Total} \
		 unsupported={Unsupported} (sampled {} of {} files)",
		Picked.len(),

		Corpus.len()
	);

	crate::Support::Manifest::Fn(&serde_json::json!({
		"Corpus":Corpus_Total,
		"Files":Corpus.len(),
		"Kind":"registerCommand",
		"Recognized":Recognized_Total,
		"Rows":Rows,
		"Sampled":Picked.len(),
		"Unsupported":Unsupported,
	}));
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
