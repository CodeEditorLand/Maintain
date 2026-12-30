//! # Test::Boundary::Scan::Scan_Text_Matches_Whole_Filename_Tokens: A token matches only as a whole file-name token while research tokens still hit.

/// A token matches only as a whole file-name token; product `Keys.rs` paths,
/// `EnvKeys.rs`, `StorageKeys.rs` and `*Policy.json` names are not hits, while
/// `Keys.json` and `Research/` remain refused.
#[test]
fn Fn() {
	let Text = "let a = \"Element/Mountain/Configuration/Generated/Fact/Keys.rs\";\nlet b = \"Substrate/Hosted/Source/Code/EnvKeys.rs\";\nlet c = \"StorageKeys.rs\";\nlet d = \"Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json\";\nlet e = \"Configuration/DisablePolicy.json\";\nlet f = \"Keys.json\";\nlet g = \"Research/Keys.rs\";\n";

	assert_eq!(
		Boundary::Scan::Scan_Text::Fn(Text),
		vec![(6, "Keys.json"), (7, "Research/")]
	);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
