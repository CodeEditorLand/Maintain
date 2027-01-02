//! # Test::Provenance::Shard::ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass: a valid provenance certificate check under a bypass scope records no outcome and the next normal check records one passing outcome.

/// A valid provenance certificate check under a bypass scope records no outcome and the next normal check records one passing outcome.
#[test]
fn ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = Scratch("provenance-certificate-bypass");

	let _Shared = Environment::Set::Fn(
		"LAND_SHARED_CACHE",
		Some(&Root.join("Target/build-reactor").to_string_lossy()),
	);

	let _Reactor = Environment::Set::Fn("LAND_REACTOR_BUILD", Some("1"));

	let mut Ledger = Ledger(&Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Test Producer",
		"1.0.0",
		"Test.Domain",
		"cargo run -q -p Maintain -- Test",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"provenance-certificate-bypass"]);

	let Certificate = Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Write(
		&Root.join("Element/Test/Certificate.json"),
		&Hosted::Provenance::Emit::JSON(&Certificate).expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	{
		let _Bypass =
			LibraryMaintain::Validate::Incremental::Bypass_Scope::Enter();

		let Findings =
			Provenance::Check::Fn_From(&Root, &Ledger).expect("bypass check");

		assert!(Findings.is_empty(), "{Findings:?}");
	}

	let Bypass_Outcomes =
		LibraryMaintain::Validate::Incremental::Outcomes(&Root);

	assert!(
		!Bypass_Outcomes
			.iter()
			.any(|Each| Each.Stage == "Maintain.Provenance.Certificate")
	);

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("cached check");

	assert!(Findings.is_empty(), "{Findings:?}");

	let Outcomes = LibraryMaintain::Validate::Incremental::Outcomes(&Root);

	assert_eq!(
		Outcomes
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Provenance.Certificate")
			.count(),
		1
	);

	assert!(Outcomes.iter().any(|Each| {
		Each.Stage == "Maintain.Provenance.Certificate"
			&& Each.Name == "Test.Generator"
			&& Each.Passed
	}));

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;
use TestSupport::Environment;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Rewrite_Ledger::Fn as Rewrite_Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
