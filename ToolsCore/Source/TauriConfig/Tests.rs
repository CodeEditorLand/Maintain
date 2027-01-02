//! # ToolsCore::TauriConfig::Tests: unit tests for the typed Tauri config read model
//!
//! Unit tests for `ToolsCore::TauriConfig`.

use std::path::PathBuf;

use super::{BASE, Configs, ReadBase, Validate_Configs};

fn TempDirectory(Name: &str) -> PathBuf {
	static Next: std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-tauri-config",
		&format!(
			"{Name}-{}",
			Next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		),
	)
}

#[test]
fn ReadBaseAndAccessorsExposeOneTypedModel() {
	let Root = TempDirectory("model");

	let Base = Root.join(BASE);

	std::fs::create_dir_all(Base.parent().expect("parent")).expect("mkdir");

	std::fs::write(
		&Base,

		r#"{"app":{"withGlobalTauri":false,"security":{"csp":{"default-src":"'self'"}}},"build":{"beforeBuildCommand":"pnpm build"}}"#,
	)
	.expect("write base");

	let Configs = Configs::Read(&Root);

	assert!(Configs.Errors.is_empty(), "{:?}", Configs.Errors);

	assert!(Configs.Csp().is_some());

	assert_eq!(Configs.BeforeBuildCommand(), Some("pnpm build"));

	assert_eq!(
		Configs.WithGlobalTauri(),
		Some(&serde_json::Value::Bool(false))
	);

	assert!(Configs.Prod.is_none());

	assert!(Configs.Store.is_none());

	assert!(ReadBase(&Root).is_ok());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ConfigsValidateRefusesEmptyRecordedErrorMessagesAndAcceptsTypedRows() {
	assert!(Validate_Configs(&Configs::default()).is_ok());

	let Empty =
		Configs { Errors: vec![String::from("   ")], ..Configs::default() };

	assert!(Validate_Configs(&Empty).is_err());

	let Parse_Error = Configs {
		Errors: vec![String::from("parse failed")],
		..Configs::default()
	};

	assert!(Validate_Configs(&Parse_Error).is_ok());
}

#[test]
fn InvalidOptionalConfigIsRecordedNotDroppedSilently() {
	let Root = TempDirectory("invalid");

	std::fs::create_dir_all(Root.join("Element/Mountain/Configuration"))
		.expect("mkdir");

	std::fs::write(Root.join(BASE), "{ not json").expect("write invalid base");

	let Configs = Configs::Read(&Root);

	assert!(Configs.Base.is_none());

	assert_eq!(Configs.Errors.len(), 1);

	assert!(ReadBase(&Root).is_err());

	TestSupport::Scratch::Clean::Fn(&Root);
}
