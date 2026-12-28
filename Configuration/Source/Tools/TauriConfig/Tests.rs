//! Unit tests for `Tools::TauriConfig`.

use std::path::PathBuf;

use super::{BASE, Configs, ReadBase};

fn TempDirectory(Name:&str) -> PathBuf {

	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Directory = std::env::temp_dir().join(format!(
		"land-tauri-config-{Name}-{}-{Stamp}",

		std::process::id()
	));

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	Directory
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

	let _ = std::fs::remove_dir_all(&Root);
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

	let _ = std::fs::remove_dir_all(&Root);
}
