//! # Test::TestImpact::Prune::Maintenance::Prune_Maintenance_Except_Certificate_Predicate_Prunes_Retired_And_Keeps_Active: Prune maintenance except certificate predicate prunes retired and keeps active rows.

/// Prune maintenance except certificate predicate prunes retired and keeps
/// active rows.
#[test]
fn Prune_Maintenance_Except_Certificate_Predicate_Prunes_Retired_And_Keeps_Active()
 {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("certificate-maintenance-predicate");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Active_Certificates =
		LibraryMaintain::Validate::Certificate::Active_Paths();

	if let Some(Active_Certificate) = Active_Certificates.first() {
		assert!(Record("Maintain.Validate.Certificate", Active_Certificate));

		assert!(Record("Maintain.Validate.Certificate", "retired-certificate"));

		assert!(Record("Maintain.Validate", "Validator_A"));

		let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
			Root,
			Incremental::Gate_Owned_Namespaces,
			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

		assert_eq!(Report.Failed, 0);

		assert!(Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Pruned >= 1
				&& Each.Kept >= 1
		}));

		assert!(Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-validate" && Each.Kept >= 1
		}));

		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		assert!(!Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Name == "retired-certificate"
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Name == Active_Certificate.as_str()
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
		}));

		assert!(Record(
			"Maintain.Validate.Certificate",
			"retired-certificate-2"
		));

		let Generic = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
			Root,
			Incremental::Generic_Prune_Excluded_Namespaces,
			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

		assert!(Generic.Namespaces.iter().all(|Each| {
			Each.Namespace != "maintain-validate-certificate"
				&& Each.Namespace != "maintain-validate"
		}));

		assert!(Manager.Entries().iter().any(|Each| {
			Each.Namespace == "maintain-validate-certificate"
				&& Each.Name == "retired-certificate-2"
		}));
	}

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Temp::Fn as Temp;
