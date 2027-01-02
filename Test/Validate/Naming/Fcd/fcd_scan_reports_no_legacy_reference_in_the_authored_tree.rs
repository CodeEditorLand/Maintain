//! # Test::Validate::Naming::Fcd::fcd_scan_reports_no_legacy_reference_in_the_authored_tree: FCD scan reports no legacy reference in the authored tree.

/// FCD scan reports no legacy reference in the authored tree.
#[test]
fn fcd_scan_reports_no_legacy_reference_in_the_authored_tree() {

	let Found = Check::Shared_Framework::Fcd_Hits(&Root());

	assert!(Found.is_empty(), ".fcd reintroduced:\n{}", Found.join("\n"));
}

use LibraryMaintain::Validate::Check;

use crate::Support::Core::Root::Fn as Root;
