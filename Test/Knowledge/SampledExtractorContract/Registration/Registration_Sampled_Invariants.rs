//! # Test::Knowledge::SampledExtractorContract::Registration::Registration_Sampled_Invariants: Sampled `services.set` / `registerSingleton` contract: the receipt invariant

/// Sampled `services.set` / `registerSingleton` contract: the receipt invariant
/// holds and every recognized binding is counted as a candidate.
#[test]
fn Fn() {

	let Corpus = crate::Support::Files::Fn("services.set(");

	assert!(
		Corpus.len() >= 5,

		"the corpus has services.set files: {}",

		Corpus.len()
	);

	let Picked = crate::Support::Sample::Fn(&Corpus, 5);

	let mut Candidate_Total = 0usize;

	let mut Recognized_Total = 0usize;

	let mut Rows:Vec<serde_json::Value> = Vec::new();

	for (Path, Relative) in &Picked {
		let Text = std::fs::read_to_string(Path).expect("read");

		let Receipt = RegistrationExtract::Receipt::Fn(&Text, Relative)
			.expect("the sampled module is counted");

		let Records = RegistrationExtract::Fn::Fn(&Text, Relative)
			.expect("the sampled module is extracted");

		assert_eq!(
			Receipt.Recognized as usize,

			Records.len(),

			"recognized agrees with the records it produced in {Relative}"
		);

		assert_eq!(
			Receipt.Unsupported,

			Receipt.Candidate - Receipt.Recognized,

			"candidate == recognized + unsupported in {Relative}"
		);

		assert!(
			(Receipt.Candidate as usize) >= Records.len(),

			"every recognized binding is a candidate in {Relative}"
		);

		Candidate_Total += Receipt.Candidate as usize;

		Recognized_Total += Receipt.Recognized as usize;

		Rows.push(serde_json::json!({
			"Candidate":Receipt.Candidate,
			"File":Relative,
			"Recognized":Receipt.Recognized,
			"Unsupported":Receipt.Unsupported,
		}));
	}

	let Unsupported = Candidate_Total.saturating_sub(Recognized_Total);

	println!(
		"coverage registration: candidate={Candidate_Total} \
		 recognized={Recognized_Total} unsupported={Unsupported} \
		 (sampled {} of {} files)",
		Picked.len(),

		Corpus.len()
	);

	crate::Support::Manifest::Fn(&serde_json::json!({
		"Candidate":Candidate_Total,
		"Files":Corpus.len(),
		"Kind":"services.set",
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
