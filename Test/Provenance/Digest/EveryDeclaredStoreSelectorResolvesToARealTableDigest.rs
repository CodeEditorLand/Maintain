//! # Test::Provenance::Digest::EveryDeclaredStoreSelectorResolvesToARealTableDigest: every declared Target/Knowledge.redb section selector resolves to a real 64-hex table digest instead of Missing.

/// Every declared Target/Knowledge.redb section selector resolves to a real 64-hex table digest instead of Missing.
#[test]
fn EveryDeclaredStoreSelectorResolvesToARealTableDigest() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	let mut Declared: Vec<String> = Vec::new();

	for Each in Manifest.Generators.iter().chain(Manifest.Artifacts.iter()) {
		for Row in &Each.Inputs {
			if !Row.Path.starts_with("Target/Knowledge.redb#") {
				continue;
			}

			assert_ne!(
				Row.Kind, "Missing",
				"{} declares unresolved store selector {}",
				Each.ID, Row.Path
			);

			assert_eq!(
				Row.SHA256.len(),
				64,
				"{} {} has a real table digest",
				Each.ID,
				Row.Path
			);

			Declared.push(Row.Path.clone());
		}
	}

	for Expected in [
		"Target/Knowledge.redb#Contract.Service",
		"Target/Knowledge.redb#Contract.Schema",
		"Target/Knowledge.redb#Contract.Channel",
		"Target/Knowledge.redb#Contract.Command",
		"Target/Knowledge.redb#Contract.Proxy",
		"Target/Knowledge.redb#Contract.Selection",
		"Target/Knowledge.redb#Inventory.Surface",
		"Target/Knowledge.redb#Inventory.Menu",
		"Target/Knowledge.redb#Inventory.Keybinding",
		"Target/Knowledge.redb#Lifecycle.Event",
		"Target/Knowledge.redb#Interface.ExtensionPoint",
		"Target/Knowledge.redb#Projection.Consumer",
		"Target/Knowledge.redb#Build.Plan.Editor",
		"Target/Knowledge.redb#Upstream.PromptLocation",
		"Target/Knowledge.redb#Upstream.Constant",
		"Target/Knowledge.redb#Upstream.LifecyclePhase",
		"Target/Knowledge.redb#Upstream.EffectClaim",
		"Target/Knowledge.redb#Upstream.VSCodeSchema",
		"Target/Knowledge.redb#Upstream.VSCodeDTSSurface",
		"Target/Knowledge.redb#Upstream.FactScan",
		"Target/Knowledge.redb#Upstream.FactSnapshot",
		"Target/Knowledge.redb#Upstream.VSCodeAPI",
		"Target/Knowledge.redb#Upstream.VSCodeDTS",
	] {
		assert!(
			Declared.iter().any(|Each| Each.as_str() == Expected),
			"declared ledger selector {Expected} resolves"
		);
	}
}

use std::path::Path;

use LibraryMaintain::Provenance;
