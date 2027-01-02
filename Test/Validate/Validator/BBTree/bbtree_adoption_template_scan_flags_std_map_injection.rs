//! # Test::Validate::Validator::BBTree::bbtree_adoption_template_scan_flags_std_map_injection: BBTree adoption template scan flags std map injection.

/// BBTree adoption template scan flags std map injection.
#[test]
fn bbtree_adoption_template_scan_flags_std_map_injection() {

	use Check::BBTree_Adoption::Scan_Templates;

	let Source = "const A:&str = \"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\";\nconst B:&str = r#\"use std::collections::{BTreeMap, BTreeSet};\n\"#;\nconst C:&str = \"use bbtree::unsync::{BBTreeMap, BBTreeSet};\";\nconst D:&str = \"HashMap\";\n";

	let Hits = Scan_Templates(Source);

	assert!(
		Hits.iter().any(|Each| Each.Name == "BTreeMap" && Each.Line == 1),

		"{Hits:?}"
	);

	assert!(Hits.iter().any(|Each| Each.Name == "BTreeSet"), "{Hits:?}");

	assert!(!Hits.iter().any(|Each| Each.Name == "HashMap"), "{Hits:?}");

	assert!(!Hits.iter().any(|Each| Each.Name == "BBTreeMap"), "{Hits:?}");
}

use LibraryMaintain::Validate::Check;
