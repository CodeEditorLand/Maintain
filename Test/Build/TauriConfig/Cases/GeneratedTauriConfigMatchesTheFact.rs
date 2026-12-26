//! # Test::Build::TauriConfig::Cases::GeneratedTauriConfigMatchesTheFact: The generated module carries every selected fact row with its origin.

/// The generated module carries every selected fact row with its origin.
#[test]
fn Fn() {

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

	let FactAt = Root.join("Element/Rest/Generated/Fact/tauriConfig.json");

	let GenAt = Root
		.join("Element/Mountain/Configuration/Generated/Rest/TauriConfig.rs");

	let Text = match std::fs::read_to_string(&FactAt) {
		Ok(Text) => Text,

		Err(_) => {
			println!("NotEvaluated: {} missing", FactAt.display());

			return;
		},
	};

	let Rows:Vec<Common::TauriConfig::Row::Row> =
		serde_json::from_str(&Text).expect("the fact parses");

	assert!(!Rows.is_empty(), "the fact carries rows");

	let Generated =
		std::fs::read_to_string(&GenAt).expect("the generated module exists");

	for (Key, Name) in crate::Config::Selected::Const {
		let Row = Rows
			.iter()
			.find(|Each| Each.Key == *Key)
			.unwrap_or_else(|| panic!("{Key} missing from the fact"));

		assert_eq!(Row.Kind, "string", "{Key} is a string");

		let Decl = format!(
			"pub const {Name}: &str = {};",

			proc_macro2::Literal::string(&Row.Value)
		);

		assert!(
			Generated.contains(&Decl),

			"{Decl} missing from TauriConfig.rs"
		);

		assert!(
			Generated.contains(&Row.Origin),

			"origin for {Key} missing from TauriConfig.rs"
		);
	}
}

use std::path::PathBuf;
