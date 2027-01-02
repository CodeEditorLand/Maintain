//! # Test::Validate::Validator::BBTree::bbtree_adoption_scan_text_ignores_comments_and_literals: BBTree adoption scan text ignores comments and literals.

/// BBTree adoption scan text ignores comments and literals.
#[test]
fn bbtree_adoption_scan_text_ignores_comments_and_literals() {

	use Check::BBTree_Adoption::Scan_Text;

	let Source = "// HashMap<BTreeMap>\n/* BTreeSet /* HashSet */ */\nconst Text:&str = \"BTreeMap HashMap\";\nconst Raw:&str = r#\"BTreeSet HashSet\"#;\nconst Quote:char = '\"';\nfn Fn<'a>(Value:&'a str) -> &'a str {\n\tlet _ = MyHashMap;\n\tlet _ = bbtree::unsync::BBTreeMap::new();\n\tlet _ = std::collections::HashMap::<String, String>::new();\n\tValue\n}\n";

	let Hits = Scan_Text(Source);

	assert_eq!(Hits.len(), 1, "{Hits:?}");

	assert_eq!(Hits[0].Line, 9);

	assert_eq!(Hits[0].Name, "HashMap");
}

use LibraryMaintain::Validate::Check;
