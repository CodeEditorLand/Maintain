//! # Test::Scenario::ProductionParity::Resolves_Versioned_Prettier_Manifest: the versioned Prettier extension manifest resolves from a versioned directory.

/// The versioned Prettier extension manifest resolves from a versioned directory.
#[test]
fn Resolves_Versioned_Prettier_Manifest() {
	use ::Scenario::ProductionParity::Read_Extension_Directory;

	let Root = TestSupport::Scratch::Dir::Fn("land-parity-extensions", "tree");

	let Versioned = Root.join("esbenp.prettier-vscode-12.4.0");

	std::fs::create_dir_all(&Versioned)
		.expect("create versioned extension dir");

	std::fs::write(
		Versioned.join("package.json"),
		r#"{"name":"prettier-vscode","publisher":"esbenp","version":"12.4.0"}"#,
	)
	.expect("write versioned manifest");

	let Invalid = Root.join("esbenp.prettier-vscode-9.0.0");

	std::fs::create_dir_all(&Invalid).expect("create invalid extension dir");

	std::fs::write(
		Invalid.join("package.json"),
		r#"{"name":"other","publisher":"x","version":"9.0.0"}"#,
	)
	.expect("write invalid manifest");

	let Evidence = Read_Extension_Directory(&Root);

	assert_eq!(Evidence["prettierExtensionPresent"], true);

	assert_eq!(Evidence["prettierExtensionValid"], true);

	assert_eq!(Evidence["prettierExtensionVersion"], "12.4.0");

	assert_eq!(Evidence["prettierMultipleValid"], false);

	let _ = std::fs::remove_dir_all(&Root);
}
