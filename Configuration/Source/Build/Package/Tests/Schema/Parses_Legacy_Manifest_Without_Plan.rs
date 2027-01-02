//! # Build::Package::Tests::Schema::Parses_Legacy_Manifest_Without_Plan: the manifest schema parses a legacy manifest without a plan block

/// The manifest schema parses a legacy manifest without a plan block.
#[test]
fn Parses_Legacy_Manifest_Without_Plan() {
	let Parsed: Package_Manifest = serde_json::from_str(
		r#"{
		"schema": "land.portable-package/v1",
		"createdAt": "2026-12-28T14:45:18.9434755+02:00",
		"buildKind": "product",
		"source": "Tauri",
		"variant": "Bundled",
		"flavor": "Bundled",
		"profile": "debug-bundled",
		"target": "debug",
		"commit": "0123456789abcdef0123456789abcdef01234567",
		"command": "Executing: Legacy -- pnpm tauri build --no-bundle",
		"host": "win-x64",
		"packageRoot": "C:/package",
		"appRoot": "C:/package/app",
		"targetDir": "C:/target",
		"mapKind": "tauriResources",
		"map": {},
		"destinations": [],
		"counts": { "files": 0, "directories": 0, "bytes": 0 },
		"exe": null,
		"exeSha256": null,
		"node": {
			"name": "node.exe",
			"source": "C:/node/node.exe",
			"sourceVersionDirectory": "C:/node",
			"version": "v24.24.0",
			"sha256": "48D1892809AC34D21AED7B21B3FBF6D6A4273B34A6637215E02F2D8FCEFCB38E"
		},
		"httpEntrypoint": null,
		"httpEntrypointPresent": false,
		"test": null,
		"testBuild": null,
		"notes": []
	}"#,
	)
	.expect("parse legacy manifest");

	assert!(Parsed.Plan.is_none());

	assert!(Parsed.Features.is_empty());

	assert_eq!(Parsed.Profile, "debug-bundled");

	assert_eq!(Parsed.Executable, None);
}

use crate::Build::Package::Schema::Package_Manifest;
