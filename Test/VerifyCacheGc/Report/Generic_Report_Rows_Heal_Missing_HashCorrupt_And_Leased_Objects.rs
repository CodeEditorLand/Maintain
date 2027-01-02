//! # Test::VerifyCacheGc::Report::Generic_Report_Rows_Heal_Missing_HashCorrupt_And_Leased_Objects: generic report rows heal missing, hash-corrupt and leased objects.

/// Generic report rows heal missing, hash-corrupt and leased objects.
#[test]
fn Generic_Report_Rows_Heal_Missing_HashCorrupt_And_Leased_Objects() {
	let _Serial = Serial::Fn();

	let Temp = Temp("generic-report-heal");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Report_Identity = |Name: &str| {
		Identity(
			"maintain-validate",
			Incremental::Stage_Validate,
			Name,
			"gen-report",
		)
	};

	let Report_Marker = |Identity: &Hosted::Stage::Cache::Identity,

	                     Name: &str,

	                     Digest: &str| {
		let Outputs = vec![Hosted::Stage::Cache::Output {
			At: Incremental::Report_At(Incremental::Stage_Validate, Name),

			Digest: Digest.to_string(),
		}];

		Hosted::Stage::Cache::Marker::New(
			Incremental::Stage_Validate,
			Identity,
			&Hosted::Stage::Cache::Digest_Outputs(&Outputs),
			Outputs,
		)
	};

	let Add_Report = |Name: &str, Bytes: &[u8], Store: bool| {
		let Identity = Report_Identity(Name);

		let Digest = Hosted::Digest::Bytes::Fn(Bytes);

		if Store {
			assert!(Hosted::Stage::Cache::Store_Object(
				&Manager, &Digest, Bytes
			));
		}

		let Marker = Report_Marker(&Identity, Name, &Digest);

		assert!(Hosted::Stage::Cache::Record(
			&Manager, Root, &Identity, &Marker
		));

		(Identity, Digest)
	};

	let (_Valid_Identity, _Valid_Digest) =
		Add_Report("Report_Valid", b"valid generic report bytes", true);

	let (_Hash_Identity, Hash_Digest) =
		Add_Report("Report_HashCorrupt", b"original report bytes", true);

	let Hash_Path = Hosted::Stage::Cache::Object_Path(&Manager, &Hash_Digest)
		.expect("hash corrupt report object path");

	std::fs::write(&Hash_Path, b"tampered report bytes")
		.expect("tamper report object");

	let _ = Add_Report("Report_Missing", b"missing report bytes", false);

	let (_Leased_Identity, Leased_Digest) =
		Add_Report("Report_Leased", b"leased report bytes", true);

	let Leased_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-validate"
				&& Entry.Name == "Report_Leased"
		})
		.expect("leased report entry");

	let Leased_Key = Leased_Entry.Key().expect("leased report key");

	let Lease = Manager.Lease(&Leased_Key).expect("leased report lease");

	let Before_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_Valid" && Each.Passed)
	);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_Leased" && Each.Passed)
	);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_HashCorrupt" && !Each.Passed)
	);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_Missing" && !Each.Passed)
	);

	let Keep = vec![
		String::from("Report_Valid"),
		String::from("Report_HashCorrupt"),
		String::from("Report_Missing"),
	];

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Failed, 1);

	let Namespace_Row = Report
		.Namespaces
		.iter()
		.find(|Each| Each.Namespace == "maintain-validate")
		.expect("namespace row");

	assert_eq!(Namespace_Row.Scanned, 4);

	assert_eq!(Namespace_Row.Kept, 1);

	assert_eq!(Namespace_Row.Pruned, 1);

	assert_eq!(Namespace_Row.Corrupt, 2);

	assert_eq!(Namespace_Row.Failed, 1);

	assert!(Report.To_JSON()["namespaces"].as_array().is_some_and(|Rows| {
		Rows.iter().any(|Row| {
			Row["namespace"] == "maintain-validate" && Row["failed"] == 1
		})
	}));

	assert_eq!(
		Names(Root, "maintain-validate"),
		vec![String::from("Report_Leased"), String::from("Report_Valid")]
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Leased_Digest).is_some()
	);

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		Outcomes.iter().any(|Each| Each.Name == "Report_Valid" && Each.Passed)
	);

	assert!(
		Outcomes.iter().any(|Each| Each.Name == "Report_Leased" && Each.Passed)
	);

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Report_HashCorrupt"));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Report_Missing"));

	drop(Lease);

	let Retry =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Retry.Scanned, 2);

	assert_eq!(Retry.Kept, 1);

	assert_eq!(Retry.Pruned, 1);

	assert_eq!(Retry.Corrupt, 0);

	assert_eq!(Retry.Failed, 0);

	assert_eq!(
		Names(Root, "maintain-validate"),
		vec![String::from("Report_Valid")]
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,
			Incremental::Stage_Validate,
			"Report_Valid"
		),
		1
	);

	assert!(Names(Root, "maintain-validate").is_empty());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Report_Valid")
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
