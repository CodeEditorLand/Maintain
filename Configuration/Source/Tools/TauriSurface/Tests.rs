//! Unit tests for `Tools::TauriSurface`, replacing
//! `Script/Test/test/tauri-surface.test.mjs`.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use super::{
	BuildCapability,
	CapabilityPolicy,
	ClassifyPermission,
	IndexTauriCommands,
	LoadPermissionCatalog,
	ParseGenerateHandler,
	ParseMimeRows,
	ParsePermissionReference,
	ParsePermissionsToml,
	PermissionCatalog,
	RegisteredCommand,
	RenderPermissionsToml,
	RenderTauriSecurityRust,
	ScanWebviewSource,
	ValidateCapabilityPermissions,
	ValidateCsp,
	ValidateMimeRows,
	ValidateRepository,
};

fn TempDirectory(Name:&str) -> PathBuf {
	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Directory = std::env::temp_dir().join(format!(
		"land-tauri-surface-{Name}-{}-{Stamp}",
		std::process::id()
	));

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	Directory
}

fn RepoRoot() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf()
}

fn Command(Wire:&str) -> RegisteredCommand {
	RegisteredCommand {
		Fn_Name:Wire.to_string(),

		Wire:Wire.to_string(),

		Cfg:Vec::new(),

		Path:format!("crate::{Wire}"),
	}
}

#[test]
fn ParseGenerateHandlerKeepsCfgGatedEntriesAndSkipsComments() {
	let Source = [
		"Builder.invoke_handler(tauri::generate_handler![",
		"\tcrate::A::First,",
		"\t// a comment",
		"\t#[cfg(feature = \"DebugREPL\")]",
		"\tcrate::B::DebugREPLResult,",
		"\tsuper::Frame::FrameCommand,",
		"]).build(ctx);",
	]
	.join("\n");

	let Commands = ParseGenerateHandler(&Source).expect("parse handler block");

	let Pairs = Commands
		.iter()
		.map(|Each| (Each.Fn_Name.clone(), Each.Cfg.clone()))
		.collect::<Vec<_>>();

	assert_eq!(
		Pairs,
		vec![
			("First".to_string(), vec![]),
			("DebugREPLResult".to_string(), vec!["DebugREPL".to_string()]),
			("FrameCommand".to_string(), vec![]),
		]
	);
}

#[test]
fn IndexTauriCommandsResolvesRenameAndCommandAliases() {
	let Directory = TempDirectory("index");

	let Commands = [
		"#[tauri::command(rename = \"MountainChannelFrame\")]",
		"pub(super) async fn MountainChannelFrameCommand() {}",
		"#[command]",
		"/// Doc comment between attribute and fn.",
		"pub fn TreeCommand() {}",
		"#[tauri::command(rename_all = \"camelCase\")]",
		"pub fn Plain() {}",
	]
	.join("\n");

	std::fs::write(Directory.join("Commands.rs"), Commands)
		.expect("write fixture");

	let Index =
		IndexTauriCommands(&Directory, &Directory).expect("index commands");

	assert_eq!(
		Index.get("MountainChannelFrameCommand").expect("renamed command")[0]
			.Wire,
		"MountainChannelFrame"
	);

	assert_eq!(
		Index.get("TreeCommand").expect("bare command")[0].Wire,
		"TreeCommand"
	);

	assert_eq!(
		Index.get("Plain").expect("rename_all command")[0].Wire,
		"Plain"
	);

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn PermissionsRenderIsDeterministicAndRoundTrips() {
	let Commands = vec![
		Command("Zeta"),
		Command("Alpha"),
		Command("DebugREPLResult"),
		Command("Alpha"),
	];

	let First = RenderPermissionsToml(&Commands);

	let mut Reversed = Commands.clone();

	Reversed.reverse();

	let Second = RenderPermissionsToml(&Reversed);

	assert_eq!(First, Second);

	let Parsed = ParsePermissionsToml(&First).expect("parse rendered TOML");

	assert_eq!(
		Parsed.Allow,
		vec!["Alpha", "DebugREPLResult", "Zeta"]
			.into_iter()
			.map(String::from)
			.collect::<Vec<_>>()
	);

	assert_eq!(Parsed.Identifiers, vec!["allow-mountain-commands"]);

	assert_eq!(Parsed.AggregatePermissions, vec!["allow-mountain-commands"]);
}

#[test]
fn CapabilityPermissionsRejectUnknownAndRedundantGrants() {
	let Reference = [
		"## Default Permission",
		"",
		"#### This default permission set includes the following:",
		"",
		"- `allow-listen`",
		"- `allow-emit`",
		"",
		"## Permission Table",
		"",
		"`core:event:allow-listen`",
		"`core:event:allow-emit`",
		"`core:event:allow-emit-to`",
	]
	.join("\n");

	let Event = ParsePermissionReference(&Reference, "core:event");

	let mut Catalog = PermissionCatalog::default();

	Catalog.Namespaces.insert("core:event".to_string(), Event);

	Catalog.App.insert("default".to_string());

	Catalog.App.insert("allow-mountain-commands".to_string());

	let Permissions = [
		"core:event:default",
		"core:event:allow-listen",
		"core:event:allow-nope",
		"missing",
	]
	.into_iter()
	.map(String::from)
	.collect::<Vec<_>>();

	let Result = ValidateCapabilityPermissions(&Permissions, &Catalog);

	assert_eq!(
		Result.Redundant,
		vec![super::RedundantGrant {
			Permission:"core:event:allow-listen".to_string(),

			Aggregate:"core:event:default".to_string(),
		}]
	);

	assert_eq!(
		Result.Errors,
		vec![
			"unknown permission \"core:event:allow-nope\"".to_string(),
			"unknown app permission \"missing\"".to_string(),
		]
	);

	assert_eq!(
		ClassifyPermission("core:event:allow-listen"),
		Some(super::ClassifiedPermission {
			Namespace:Some("core:event".to_string()),

			Local:"allow-listen".to_string(),

			Core:true,
		})
	);
}

#[test]
fn ScanWebviewSourceDerivesEventLiteralPluginAndDragPermissions() {
	let Source = [
		"import { listen } from \"@tauri-apps/api/event\";",
		"const call = \"plugin:event|emit\";",
		"const drag = \"data-tauri-drag-region\";",
		"import { invoke } from \"@tauri-apps/api/core\";",
	]
	.join("\n");

	let mut Permissions = BTreeSet::new();

	let mut Add = |Permission:String, _Reason:String| {
		Permissions.insert(Permission);
	};

	ScanWebviewSource(&Source, "Fixture.ts", &mut Add).expect("scan fixture");

	assert_eq!(
		Permissions.into_iter().collect::<Vec<_>>(),
		vec![
			"core:event:allow-emit",
			"core:event:allow-listen",
			"core:event:allow-unlisten",
			"core:window:allow-internal-toggle-maximize",
			"core:window:allow-start-dragging",
		]
	);

	let mut Ignore = |_Permission:String, _Reason:String| {};

	let Error = ScanWebviewSource(
		"import \"@tauri-apps/api/window\";",
		"Fixture.ts",
		&mut Ignore,
	)
	.expect_err("unclassified module must be refused");

	assert!(Error.contains("unclassified Tauri API import"));
}

#[test]
fn BuildCapabilityMergesRequiredAndAppPermissionsInSortedOrder() {
	let Policy = CapabilityPolicy {
		Schema:Some("../gen/schemas/desktop-schema.json".to_string()),

		Windows:vec!["*".to_string()],

		Remote:Some(super::RemotePolicy {
			Urls:vec!["http://localhost:*".to_string()],
		}),

		App_Permissions:vec!["default".to_string()],
	};

	let Required =
		["core:window:allow-start-dragging", "core:event:allow-listen"]
			.into_iter()
			.map(String::from)
			.collect::<BTreeSet<_>>();

	let Capability = BuildCapability("default", &Policy, &Required);

	assert_eq!(
		Capability.Permissions,
		vec![
			"core:event:allow-listen",
			"core:window:allow-start-dragging",
			"default",
		]
	);

	assert_eq!(Capability.Identifier, "default");

	assert_eq!(Capability.Windows, vec!["*"]);
}

#[test]
fn RenderTauriSecurityRustEmitsTypedConstsWithEscapedStrings() {
	let Capability = super::Capability {
		Schema:None,

		Identifier:"default".to_string(),

		Windows:vec!["*".to_string()],

		Remote:None,

		Permissions:vec![
			"core:event:allow-listen".to_string(),
			"default".to_string(),
		],
	};

	let Rust = RenderTauriSecurityRust(
		&Capability,
		&["Alpha".to_string(), "Beta".to_string()],
		&[
			("default-src".to_string(), "'self' land:".to_string()),
			("script-src".to_string(), "'self' 'unsafe-inline'".to_string()),
		],
	);

	assert!(
		Rust.contains("pub const CAPABILITY_IDENTIFIER: &str = \"default\";")
	);

	assert!(Rust.contains("\"core:event:allow-listen\",\n\t\"default\","));

	assert!(Rust.contains("\"Alpha\",\n\t\"Beta\","));

	assert!(Rust.contains("\t(\"script-src\", \"'self' 'unsafe-inline'\"),"));
}

#[test]
fn ValidateCspRejectsUnknownDirectivesAndMalformedSources() {
	let Valid = serde_json::json!({
		"block-all-mixed-content": "",
		"default-src": "'self' land:",
		"connect-src": "'self' ipc: http://ipc.localhost https://tauri.localhost ws://127.0.0.1:* https:",
		"trusted-types": "dompurify WorkerApplication",
	});

	let (Errors, Warnings) = ValidateCsp(&Valid, "fixture");

	assert!(Errors.is_empty(), "{Errors:?}");

	assert!(Warnings.iter().any(|Each| Each.contains("https:")));

	let Invalid = serde_json::json!({
		"script-src": "'self' not a valid source!",
		"made-up-src": "'self'",
	});

	let (Errors, _) = ValidateCsp(&Invalid, "fixture");

	assert_eq!(Errors.len(), 2, "{Errors:?}");

	assert!(
		Errors
			.iter()
			.any(|Each| Each.contains("unrecognised source \"source!\""))
	);

	assert!(
		Errors
			.iter()
			.any(|Each| Each.contains("unknown CSP directive \"made-up-src\""))
	);
}

#[test]
fn ValidateMimeRowsRequiresUniqueSortedCanonicalRows() {
	let Valid = vec![
		super::MimeRow {
			Extension:"css".to_string(),

			MediaType:"text/css; charset=utf-8".to_string(),
		},
		super::MimeRow {
			Extension:"js".to_string(),

			MediaType:"application/javascript; charset=utf-8".to_string(),
		},
		super::MimeRow {
			Extension:"woff2".to_string(),

			MediaType:"font/woff2".to_string(),
		},
	];

	assert!(ValidateMimeRows(&Valid).is_empty());

	let Swapped = vec![Valid[1].clone(), Valid[0].clone()];

	assert_eq!(ValidateMimeRows(&Swapped).len(), 1);

	let Duplicate = vec![
		super::MimeRow {
			Extension:"css".to_string(),

			MediaType:"text/css".to_string(),
		},
		super::MimeRow {
			Extension:"css".to_string(),

			MediaType:"not a mime type".to_string(),
		},
	];

	assert_eq!(ValidateMimeRows(&Duplicate).len(), 2);
}

#[test]
fn ParseMimeRowsReadsTheHostedMimeRowsDeclaration() {
	let Rows = ParseMimeRows(
		"pub const ROWS:&[(&str, &str)] = &[\n\t(\"css\", \"text/css; charset=utf-8\"),\n\t(\"js\", \"application/javascript; charset=utf-8\"),\n];",
	)
	.expect("parse ROWS");

	assert_eq!(
		Rows,
		vec![
			super::MimeRow {
				Extension:"css".to_string(),

				MediaType:"text/css; charset=utf-8".to_string(),
			},
			super::MimeRow {
				Extension:"js".to_string(),

				MediaType:"application/javascript; charset=utf-8".to_string(),
			},
		]
	);
}

#[test]
fn TheRepositoryTauriSecuritySurfaceIsFreshAndValid() {
	let Root = RepoRoot();

	let Validated = ValidateRepository(&Root);

	assert!(
		Validated.Errors.is_empty(),
		"Tauri surface validation errors: {}",
		Validated.Errors.join(" | ")
	);

	assert!(Validated.RegisteredCommands > 0);

	assert!(Validated.MimeRows > 0);

	let Catalog = LoadPermissionCatalog(&Root);

	assert!(!Catalog.Namespaces.is_empty());

	let _:BTreeMap<String, Vec<super::CommandDefinition>> = BTreeMap::new();
}

#[test]
fn CommandsForFeaturesProjectsGatedHandlersByFeature() {
	let Mut = |Wire:&str, Cfg:Vec<&str>| {
		RegisteredCommand {
			Fn_Name:Wire.to_string(),

			Wire:Wire.to_string(),

			Cfg:Cfg.into_iter().map(String::from).collect(),

			Path:format!("crate::{Wire}"),
		}
	};

	let Commands = vec![
		Mut("Always", vec![]),
		Mut("Gated", vec!["DebugREPL"]),
		Mut("Multi", vec!["A", "B"]),
	];

	let None = BTreeSet::new();

	assert_eq!(super::CommandsForFeatures(&Commands, &None), vec!["Always"]);

	let Debug =
		["DebugREPL"].into_iter().map(String::from).collect::<BTreeSet<_>>();

	assert_eq!(
		super::CommandsForFeatures(&Commands, &Debug),
		vec!["Always", "Gated"]
	);

	let Both =
		["A", "B"].into_iter().map(String::from).collect::<BTreeSet<_>>();

	assert_eq!(
		super::CommandsForFeatures(&Commands, &Both),
		vec!["Always", "Multi"]
	);
}

#[test]
fn ManifestRecordsTypedFactsAndArtefactDigests() {
	let Root = RepoRoot();

	let Manifest = super::Manifest(&Root).expect("derive manifest");

	assert_eq!(Manifest.Schema, "land.tauri-surface.manifest/1");

	assert!(Manifest.RegisteredCommands > 0);

	assert!(Manifest.UniqueWireNames > 0);

	assert!(Manifest.Artifacts.iter().any(|Each| {
		Each.Path
			== "Element/Mountain/Configuration/Generated/Tauri/Security.rs"
	}));

	assert!(Manifest.Artifacts.iter().all(|Each| Each.Sha256.len() == 64));

	let Json = super::ManifestJson(&Root).expect("render manifest JSON");

	assert!(Json.contains("\"Schema\": \"land.tauri-surface.manifest/1\""));
}

#[test]
fn CertificateIsCanonicalAndFresh() {
	let Root = RepoRoot();

	let Rendered = super::RenderArtifacts(&Root).expect("render artifacts");

	let Text = Rendered
		.Files
		.iter()
		.find(|(Path, _)| Path == super::CERTIFICATE)
		.map(|(_, Text)| Text.clone())
		.expect("canonical certificate is rendered");

	let Certificate =
		Hosted::Certificate::Parse(&Text).expect("canonical certificate");

	assert_eq!(Certificate.Schema, "Land.Certificate/1");

	assert_eq!(Certificate.Domain, "tools.tauri-surface");

	assert_eq!(Certificate.Generator, "Maintain Tools TauriSurface");

	assert_eq!(Certificate.Key, Certificate.Input);

	assert!(
		Hosted::Certificate::Verify(&Certificate).is_empty(),
		"canonical certificate verifies: {:?}",
		Hosted::Certificate::Verify(&Certificate)
	);

	assert!(
		Hosted::Certificate::Fresh(&Certificate, &Root).is_empty(),
		"canonical certificate digests match disk: {:?}",
		Hosted::Certificate::Fresh(&Certificate, &Root)
	);

	assert!(Certificate.Metadata.contains_key("Surface"));

	let On_Disk = std::fs::read_to_string(Root.join(super::CERTIFICATE))
		.expect("committed certificate exists");

	assert_eq!(
		On_Disk, Text,
		"committed certificate equals the fresh derivation"
	);
}
