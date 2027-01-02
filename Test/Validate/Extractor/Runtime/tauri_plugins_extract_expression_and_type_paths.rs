//! # Test::Validate::Extractor::Runtime::tauri_plugins_extract_expression_and_type_paths: Tauri plugins extract expression and type paths.

/// Tauri plugins extract expression and type paths.
#[test]
fn tauri_plugins_extract_expression_and_type_paths() {
	assert_eq!(
		Parse::Rust::Tauri::Extract_Tauri_Plugins::Fn(
			r#"fn Sample() {
	let _ = tauri_plugin_fs::read();
	let _: Option<tauri_plugin_shell::Shell> = None;
	tauri_plugin_dialog::Dialog::new();
}
"#
		)
		.expect("syn parses tauri plugin source")
		.into_iter()
		.collect::<Vec<String>>(),
		vec![
			String::from("tauri-plugin-dialog"),
			String::from("tauri-plugin-fs"),
			String::from("tauri-plugin-shell"),
		]
	);
}

use ::ValidateModel::Parse;
