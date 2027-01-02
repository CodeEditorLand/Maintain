//! # Test::Provenance::Metrics::CertificateOutcomeCacheFoldsPerShardMerkleRoots: the certificate outcome cache key folds per-shard Merkle roots and collector and JSONL projections match.

/// The certificate outcome cache key folds per-shard Merkle roots and collector and JSONL projections match.
#[test]
fn CertificateOutcomeCacheFoldsPerShardMerkleRoots() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("certificate-shard-cache");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	LibraryMaintain::Performance::Metrics::Certificate::Clear();

	let Store_Path = Seed_Shard_Store(&Root);

	let Selector = "Target/Knowledge.redb#Contract.Command";

	let Section = ::Generator::Provenance::Digest::Declared::Input::Fn(&Root, Selector);

	assert_eq!(Section.Kind, "File", "section selector resolves");

	let Row = Hosted::Certificate::DigestRow {
		Path: Selector.to_string(),

		Kind: String::from("Section"),

		SHA256: Section.SHA256.clone(),

		Bytes: Section.Bytes,

		Policy: String::from("CheckedIn"),
	};

	let Fresh = Verified_Certificate(vec![Row]);

	let Text = Hosted::Certificate::JSON(&Fresh).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text).expect("write certificate");

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain Test",
		"test/1",
		"Maintain.Test",
		"Maintain Test",
	);

	let Check = || {
		let Resolve = ::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
			&Fresh, &Root,
		);

		LibraryMaintain::Validate::Certificate::Verify_Certificate_With(
			&Root,
			"Cert.json",
			&Fresh,
			&Generator,
			Resolve,
		)
	};

	let First = Check();

	assert!(First.is_empty(), "{First:?}");

	let Before = Certificate_Outcomes(&Root);

	assert_eq!(Before.len(), 1, "the passing certificate outcome is recorded");

	assert!(Before[0].Passed);

	let Original_Input = Before[0].Input_Digest.clone();

	let Original_Output = Before[0].Output_Digest.clone();

	// Repeating the exact verification replays the cached pass.
	assert!(Check().is_empty());

	let Repeated = Certificate_Outcomes(&Root);

	assert_eq!(Repeated.len(), 1);

	assert_eq!(Repeated[0].Input_Digest, Original_Input);

	assert_eq!(Repeated[0].Output_Digest, Original_Output);

	// A change in another shard leaves the Contract shard root and the
	// certificate's referenced section unchanged: the cached pass is reused.
	Store::Upstream::Constant::Write(
		&Store_Path,
		&[Constant_Row("test.constant"), Constant_Row("test.constant.two")],
	)
	.expect("change upstream shard");

	assert!(
		Check().is_empty(),
		"other-shard change keeps the certificate pass"
	);

	let Other = Certificate_Outcomes(&Root);

	assert_eq!(Other.len(), 1);

	assert_eq!(
		Other[0].Input_Digest, Original_Input,
		"another shard's change must not invalidate the certificate outcome"
	);

	// A sibling table in the same Contract shard changes the Contract Merkle
	// root while Contract.Command's own section digest is unchanged: the
	// shard-aware key misses and the certificate recomputes and passes.
	Store::Contract::Service::Write(
		&Store_Path,
		&[Service_Row("test.service")],
	)
	.expect("change sibling contract table");

	assert!(Check().is_empty(), "sibling table change still verifies");

	let Shard_Changed = Certificate_Outcomes(&Root);

	assert_eq!(Shard_Changed.len(), 1);

	assert_ne!(
		Shard_Changed[0].Input_Digest, Original_Input,
		"a changed per-shard Merkle root must change the certificate outcome key"
	);

	let Shard_Input = Shard_Changed[0].Input_Digest.clone();

	// The referenced section itself changes: verification fails and the failed
	// outcome is never recorded, so the recorded pass stays the prior key.
	Store::Contract::Command::Write(
		&Store_Path,
		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("change referenced section");

	let Stale = Check();

	assert!(
		!Stale.is_empty(),
		"a stale referenced section must fail certificate verification"
	);

	let Failed = Certificate_Outcomes(&Root);

	assert_eq!(Failed.len(), 1);

	assert_eq!(
		Failed[0].Input_Digest, Shard_Input,
		"a failed verification must not overwrite the recorded pass"
	);

	// Restoring the referenced section restores the prior identity and replays
	// the cached pass without recomputing.
	Store::Contract::Command::Write(
		&Store_Path,
		&[Command_Row("test.command", 1)],
	)
	.expect("restore referenced section");

	assert!(Check().is_empty(), "restored section replays the cached pass");

	let Restored = Certificate_Outcomes(&Root);

	assert_eq!(Restored.len(), 1);

	assert_eq!(Restored[0].Input_Digest, Shard_Input);

	// The root-computing helper agrees with the precomputed-roots helper, and a
	// certificate without store sections has no shard digest.
	let Roots = Provenance::Shard::Roots(&Root).expect("shard roots");

	assert_eq!(
		Provenance::Shard::Certificate_Shard_Digest_For(&Root, &Fresh),
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Fresh)
	);

	let Plain = Shard_Certificate(
		vec![Hosted::Certificate::DigestRow {
			Path: String::from("Element/Test/Input.txt"),

			Kind: String::from("File"),

			SHA256: String::from("x"),

			Bytes: 1,

			Policy: String::from("CheckedIn"),
		}],
		Vec::new(),
	);

	assert!(
		Provenance::Shard::Certificate_Shard_Digest_For(&Root, &Plain)
			.is_empty()
	);

	// Full-store Verify equivalence is preserved after the direct writes.
	assert_eq!(
		Provenance::Shard::All_Problems(&Root, false).expect("shard problems"),
		Store::Shard::Verify::Fn(&Store_Path).expect("full verify")
	);

	let Collector =
		LibraryMaintain::Performance::Metrics::Certificate::Snapshot()
			.expect("certificate outcome cache collector");

	assert_eq!(Collector.Hits, 3);

	assert_eq!(Collector.Misses, 3);

	assert_eq!(Collector.Rechecks, 0);

	assert_eq!(Collector.Recorded, 2);

	let Certificate_Row = Collector
		.Certificates
		.iter()
		.find(|Each| Each.Name == "Cert.json")
		.expect("certificate collector row");

	assert_eq!(
		(
			Certificate_Row.Hits,
			Certificate_Row.Misses,
			Certificate_Row.Rechecks,
			Certificate_Row.Recorded
		),
		(3, 3, 0, 2)
	);

	let Root_All =
		Provenance::Shard::Root_All(&Root).expect("store shard root");

	let Metrics_Sample =
		LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Certificate: Some(Collector.clone()),

			Outcomes: LibraryMaintain::Validate::Incremental::Outcomes(&Root),

			Shard_Roots: Roots.clone(),

			Shard_Root_All: Root_All.clone(),

			..Default::default()
		};

	let Report =
		LibraryMaintain::Performance::Metrics::Build::Fn(&Metrics_Sample);

	let Verification =
		Report.Verification.as_ref().expect("verification metrics");

	assert_eq!(Verification.Shard_Roots.len(), 13);

	assert_eq!(Verification.Shard_Root_All, Root_All);

	assert_eq!(
		Verification.Certificate.as_ref().map(|Each| Each.Recorded),
		Some(2)
	);

	assert!(
		Verification
			.Certificate_Outcomes
			.iter()
			.any(|Each| Each.Name == "Cert.json" && Each.Passed),
		"{:?}",
		Verification.Certificate_Outcomes
	);

	assert!(Verification.Certificate_Outcome_Passed >= 1);

	assert!(
		Verification.Certificate_Outcome_Hits
			+ Verification.Certificate_Outcome_Misses
			>= 1
	);

	let JSONL =
		LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(
		JSONL
			.lines()
			.any(|Each| Each.contains("\"kind\":\"certificate-outcome\""))
	);

	assert!(
		JSONL.lines().any(|Each| Each.contains("\"kind\":\"certificate\""))
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"shard-root\""))
			.count(),
		13
	);

	assert_eq!(
		JSONL
			.lines()
			.filter(|Each| Each.contains("\"kind\":\"certificate-row\""))
			.count(),
		1
	);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"certificate-row\"")
			&& Each.contains("Cert.json")
	}));

	assert!(Store::Shard::Seal::All::Fn(&Store_Path).expect("seal all") > 0);

	let Shard_Results =
		Provenance::Shard::Verify(&Root, true).expect("shard verify");

	assert!(Shard_Results.iter().all(|Each| Each.Passed));

	let Report_JSON = Provenance::Shard::Report_JSON(&Root);

	assert_eq!(Report_JSON["shards"].as_array().map(Vec::len), Some(13));

	assert_eq!(Report_JSON["root_all"], Root_All);

	assert!(
		!Report_JSON["shard_outcomes"]
			.as_array()
			.expect("shard outcomes")
			.is_empty()
	);

	assert!(
		!Report_JSON["certificate_outcomes"]
			.as_array()
			.expect("certificate outcomes")
			.is_empty()
	);

	assert_eq!(Report_JSON["certificate_cache"]["Recorded"], 2);

	let Certificate_JSON =
		LibraryMaintain::Validate::Certificate::Outcomes_JSON(&Root);

	assert!(
		!Certificate_JSON["outcomes"]
			.as_array()
			.expect("certificate outcomes json")
			.is_empty()
	);

	assert_eq!(Certificate_JSON["collector"]["Recorded"], 2);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;
use TestSupport::Environment;

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Shard::Certificate_Outcomes::Fn as Certificate_Outcomes;
use crate::Support::Shard::Command_Row::Fn as Command_Row;
use crate::Support::Shard::Constant_Row::Fn as Constant_Row;
use crate::Support::Shard::Seed_Shard_Store::Fn as Seed_Shard_Store;
use crate::Support::Shard::Service_Row::Fn as Service_Row;
use crate::Support::Shard::Shard_Certificate::Fn as Shard_Certificate;
use crate::Support::Shard::Verified_Certificate::Fn as Verified_Certificate;
