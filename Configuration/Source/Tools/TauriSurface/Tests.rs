//! Unit tests for `Tools::TauriSurface`, replacing
//! `Script/Test/test/tauri-surface.test.mjs`.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	BuildCapability,
	CapabilityPolicy,
	ClassifyPermission,
	IndexTauriCommands,
	LoadPermissionCatalog,
	ParseGenerateHandler,
	ParseMIMERows,
	ParsePermissionReference,
	ParsePermissionsTOML,
	PermissionCatalog,
	RegisteredCommand,
	RenderPermissionsTOML,
	RenderTauriSecurityRust,
	ScanWebviewSource,
	ValidateCapabilityPermissions,
	ValidateCsp,
	ValidateMIMERows,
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

	assert_eq!(
		ParseGenerateHandler(&Source)
			.expect("parse handler block")
			.iter()
			.map(|Each| (Each.Fn_Name.clone(), Each.Cfg.clone()))
			.collect::<Vec<_>>(),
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

	std::fs::write(
		Directory.join("Commands.rs"),
		[
			"#[tauri::command(rename = \"MountainChannelFrame\")]",
			"pub(super) async fn MountainChannelFrameCommand() {}",
			"#[command]",
			"/// Doc comment between attribute and fn.",
			"pub fn TreeCommand() {}",
			"#[tauri::command(rename_all = \"camelCase\")]",
			"pub fn Plain() {}",
		]
		.join("\n"),
	)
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

	let First = RenderPermissionsTOML(&Commands);

	let mut Reversed = Commands.clone();

	Reversed.reverse();

	let Second = RenderPermissionsTOML(&Reversed);

	assert_eq!(First, Second);

	let Parsed = ParsePermissionsTOML(&First).expect("parse rendered TOML");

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
	let mut Permissions = BBTreeSet::new();

	let mut Add = |Permission:String, _Reason:String| {
		Permissions.insert(Permission);
	};

	ScanWebviewSource(
		&[
			"import { listen } from \"@tauri-apps/api/event\";",
			"const call = \"plugin:event|emit\";",
			"const drag = \"data-tauri-drag-region\";",
			"import { invoke } from \"@tauri-apps/api/core\";",
		]
		.join("\n"),
		"Fixture.ts",
		&mut Add,
	)
	.expect("scan fixture");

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

	assert!(
		ScanWebviewSource(
			"import \"@tauri-apps/api/window\";",
			"Fixture.ts",
			&mut Ignore,
		)
		.expect_err("unclassified module must be refused")
		.contains("unclassified Tauri API import")
	);
}

#[test]
fn BuildCapabilityMergesRequiredAndAppPermissionsInSortedOrder() {
	let Policy = CapabilityPolicy {
		Schema:Some("../gen/schemas/desktop-schema.json".to_string()),

		Windows:vec!["*".to_string()],

		Remote:Some(super::RemotePolicy {
			URLs:vec!["http://localhost:*".to_string()],
		}),

		App_Permissions:vec!["default".to_string()],
	};

	let Required =
		["core:window:allow-start-dragging", "core:event:allow-listen"]
			.into_iter()
			.map(String::from)
			.collect::<BBTreeSet<_>>();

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
		"connect-src": "'self' ipc: http://ipc.localhost https://tauri.localhost ws://127.0.0.1:* https:",
		"default-src": "'self' land:",
		"trusted-types": "dompurify WorkerApplication",
	});

	let (Errors, Warnings) = ValidateCsp(&Valid, "fixture");

	assert!(Errors.is_empty(), "{Errors:?}");

	assert!(Warnings.iter().any(|Each| Each.contains("https:")));

	let Invalid = serde_json::json!({
		"made-up-src": "'self'",
		"script-src": "'self' not a valid source!",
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
fn ValidateMIMERowsRequiresUniqueSortedCanonicalRows() {
	let Valid = vec![
		super::MIMERow {
			Extension:"css".to_string(),

			MediaType:"text/css; charset=utf-8".to_string(),
		},
		super::MIMERow {
			Extension:"js".to_string(),

			MediaType:"application/javascript; charset=utf-8".to_string(),
		},
		super::MIMERow {
			Extension:"woff2".to_string(),

			MediaType:"font/woff2".to_string(),
		},
	];

	assert!(ValidateMIMERows(&Valid).is_empty());

	let Swapped = vec![Valid[1].clone(), Valid[0].clone()];

	assert_eq!(ValidateMIMERows(&Swapped).len(), 1);

	let Duplicate = vec![
		super::MIMERow {
			Extension:"css".to_string(),

			MediaType:"text/css".to_string(),
		},
		super::MIMERow {
			Extension:"css".to_string(),

			MediaType:"not a mime type".to_string(),
		},
	];

	assert_eq!(ValidateMIMERows(&Duplicate).len(), 2);
}

#[test]
fn ParseMIMERowsReadsTheHostedMIMERowsDeclaration() {
	assert_eq!(
		ParseMIMERows(
		"pub const ROWS:&[(&str, &str)] = &[\n\t(\"css\", \"text/css; charset=utf-8\"),\n\t(\"js\", \"application/javascript; charset=utf-8\"),\n];",
	)
	.expect("parse ROWS"),

		vec![
			super::MIMERow {
				Extension:"css".to_string(),

				MediaType:"text/css; charset=utf-8".to_string(),
			},

			super::MIMERow {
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

	assert!(Validated.MIMERows > 0);

	assert!(!LoadPermissionCatalog(&Root).Namespaces.is_empty());

	let _:BBTreeMap<String, Vec<super::CommandDefinition>> = BBTreeMap::new();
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

	let Empty:BBTreeSet<String> = BBTreeSet::new();

	assert_eq!(super::CommandsForFeatures(&Commands, &Empty), vec!["Always"]);

	let Debug =
		["DebugREPL"].into_iter().map(String::from).collect::<BBTreeSet<_>>();

	assert_eq!(
		super::CommandsForFeatures(&Commands, &Debug),
		vec!["Always", "Gated"]
	);

	let Both =
		["A", "B"].into_iter().map(String::from).collect::<BBTreeSet<_>>();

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

	assert!(Manifest.Artifacts.iter().all(|Each| Each.SHA256.len() == 64));

	assert!(Manifest.Artifacts.iter().all(|Each| {
		Each.Path
			!= "Element/Mountain/Configuration/Generated/Tauri/Manifest.json"
			&& !Each.Path.starts_with(
				"Element/Mountain/Configuration/Generated/Tauri/Profiles/",
			)
	}));

	assert!(
		super::ManifestJSON(&Root)
			.expect("render manifest JSON")
			.contains("\"Schema\": \"land.tauri-surface.manifest/1\"")
	);
}

#[test]
fn RenderArtifactsOmitsDuplicateProfileJSONAndManifest() {
	let Root = RepoRoot();

	let Rendered = super::RenderArtifacts(&Root).expect("render artifacts");

	assert!(Rendered.Files.iter().all(|(Path, _)| {
		Path != "Element/Mountain/Configuration/Generated/Tauri/Manifest.json"
			&& !Path.starts_with(
				"Element/Mountain/Configuration/Generated/Tauri/Profiles/",
			)
	}));

	assert!(Rendered.Files.iter().any(|(Path, _)| {
		Path == "Element/Mountain/Configuration/Generated/Tauri/Security.rs"
	}));

	assert!(
		Rendered
			.Files
			.iter()
			.any(|(Path, _)| Path == super::GENERATED_SECURITY_PROFILES)
	);

	assert!(Rendered.Files.iter().any(|(Path, _)| {
		Path == "Element/Mountain/permissions/profiles/production.toml"
	}));

	assert!(Rendered.Files.iter().any(|(Path, _)| Path == super::CERTIFICATE));

	assert!(!Rendered.Profiles.is_empty());

	for Projection in &Rendered.Profiles {
		assert!(
			!Projection.CapabilityJSON.is_empty(),
			"profile {} keeps its in-memory capability document",
			Projection.Profile
		);
	}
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
		::Generator::Provenance::Digest::Fresh_Certificate(&Certificate, &Root)
			.is_empty(),
		"canonical certificate digests match disk: {:?}",
		::Generator::Provenance::Digest::Fresh_Certificate(&Certificate, &Root)
	);

	assert!(Certificate.Metadata.contains_key("Surface"));

	assert!(Certificate.Outputs.iter().all(|Each| {
		Each.Path
			!= "Element/Mountain/Configuration/Generated/Tauri/Manifest.json"
			&& !Each.Path.starts_with(
				"Element/Mountain/Configuration/Generated/Tauri/Profiles/",
			)
	}));

	assert_eq!(
		std::fs::read_to_string(Root.join(super::CERTIFICATE))
			.expect("committed certificate exists"),
		Text,
		"committed certificate equals the fresh derivation"
	);
}

fn ProfileFixturePolicy() -> CapabilityPolicy {
	CapabilityPolicy {
		Schema:Some("../gen/schemas/desktop-schema.json".to_string()),

		Windows:vec!["*".to_string()],

		Remote:Some(super::RemotePolicy {
			URLs:vec!["http://localhost:*".to_string()],
		}),

		App_Permissions:vec!["default".to_string()],
	}
}

fn ProfileFixtureRequired() -> BBTreeMap<String, BBTreeSet<String>> {
	let mut Required = BBTreeMap::new();

	Required.insert(
		"core:event:allow-listen".to_string(),
		["Fixture.ts: @tauri-apps/api/event"]
			.into_iter()
			.map(String::from)
			.collect::<BBTreeSet<_>>(),
	);

	Required
}

fn ProfileFixtureCommands() -> Vec<RegisteredCommand> {
	let Mut = |Wire:&str, Cfg:Vec<&str>| {
		RegisteredCommand {
			Fn_Name:Wire.to_string(),

			Wire:Wire.to_string(),

			Cfg:Cfg.into_iter().map(String::from).collect(),

			Path:format!("crate::{Wire}"),
		}
	};

	vec![
		Mut("Always", vec![]),
		Mut("DebugOnly", vec!["DebugREPL"]),
		Mut("DNSOnly", vec!["MistDNS"]),
		Mut("Either", vec!["DebugREPL", "MistDNS"]),
	]
}

fn ProfileFixtureResolved() -> Vec<(String, String, Vec<String>)> {
	vec![
		("debug".to_string(), "dev".to_string(), vec!["DebugREPL".to_string()]),
		(
			"production".to_string(),
			"release".to_string(),
			vec!["RouteWindow".to_string()],
		),
		(
			"production-reactor".to_string(),
			"release".to_string(),
			vec!["ReactorBackend".to_string(), "RouteWindow".to_string()],
		),
		(
			"research".to_string(),
			"dev".to_string(),
			vec!["DebugREPL".to_string(), "MistDNS".to_string()],
		),
	]
}

fn ProfileFixtureProjections() -> Vec<super::ProfileProjection> {
	super::ProjectProfiles(
		&ProfileFixtureResolved(),
		&ProfileFixtureCommands(),
		&ProfileFixtureRequired(),
		&ProfileFixturePolicy(),
		&[("default-src".to_string(), "'self'".to_string())],
		Some(&[(
			"default-src".to_string(),
			"'self' https://tauri.localhost".to_string(),
		)]),
	)
	.expect("project fixture profiles")
}

#[test]
fn ProfileProjectionMapsFeaturesToExactCommandsAndCsp() {
	let Projections = ProfileFixtureProjections();

	let Find = |Name:&str| {
		Projections
			.iter()
			.find(|Each| Each.Profile == Name)
			.expect("profile row")
			.clone()
	};

	let Production = Find("production");

	assert_eq!(Production.AllowedCommands, vec!["Always"]);

	assert_eq!(Production.CapabilityIdentifier, "land-profile-production");

	assert_eq!(
		Production.PermissionIdentifier,
		"allow-mountain-commands-production"
	);

	assert_eq!(
		Production.Permissions,
		vec!["allow-mountain-commands-production", "core:event:allow-listen",]
	);

	assert_eq!(Production.Csp[0].1, "'self' https://tauri.localhost");

	let Debug = Find("debug");

	assert_eq!(Debug.AllowedCommands, vec!["Always", "DebugOnly", "Either"]);

	assert_eq!(Debug.Csp[0].1, "'self'");

	assert_eq!(
		Find("research").AllowedCommands,
		vec!["Always", "DNSOnly", "DebugOnly", "Either"]
	);

	// Every projection is sorted, unique and a subset of the registered wires.
	let Registered = ProfileFixtureCommands()
		.into_iter()
		.map(|Each| Each.Wire)
		.collect::<BBTreeSet<_>>();

	for Projection in &Projections {
		assert!(
			Projection.AllowedCommands.windows(2).all(|Pair| Pair[0] < Pair[1])
		);

		assert!(
			Projection
				.AllowedCommands
				.iter()
				.all(|Wire| Registered.contains(Wire))
		);
	}
}

#[test]
fn ProfileProjectionIsDeterministicAndDeduplicatesSurfaces() {
	let First = ProfileFixtureProjections();

	let mut Reversed = ProfileFixtureResolved();

	Reversed.reverse();

	let Second = super::ProjectProfiles(
		&Reversed,
		&ProfileFixtureCommands(),
		&ProfileFixtureRequired(),
		&ProfileFixturePolicy(),
		&[("default-src".to_string(), "'self'".to_string())],
		Some(&[(
			"default-src".to_string(),
			"'self' https://tauri.localhost".to_string(),
		)]),
	)
	.expect("project reversed fixture profiles");

	for Projection in &First {
		let Mirror = Second
			.iter()
			.find(|Each| Each.Profile == Projection.Profile)
			.expect("mirror row");

		assert_eq!(Projection, Mirror);
	}

	let Again = ProfileFixtureProjections();

	assert_eq!(
		super::RenderSecurityProfilesRust(&First),
		super::RenderSecurityProfilesRust(&Again)
	);

	let (Surfaces, Indices) = super::DedupeProfileSurfaces(&First);

	assert_eq!(Indices.len(), First.len());

	// debug differs from production; production and production-reactor share
	// one surface; research differs from both.
	let ProductionIndex = First
		.iter()
		.position(|Each| Each.Profile == "production")
		.expect("production projection index");

	let ReactorIndex = First
		.iter()
		.position(|Each| Each.Profile == "production-reactor")
		.expect("production-reactor projection index");

	assert_eq!(Surfaces.len(), 3);

	assert_ne!(Indices[0], Indices[ProductionIndex]);

	assert_eq!(Indices[ProductionIndex], Indices[ReactorIndex]);

	assert_ne!(Indices[0], Indices[ReactorIndex]);

	// The profile-scoped command permission stays on the projection (and in
	// the capability/TOML) but is excluded from the deduplicated surface
	// equality; the shared surface carries only the required permissions.
	for Surface in &Surfaces {
		assert!(
			Surface.Permissions.iter().all(|Permission| {
				!Permission.starts_with(super::PROFILE_PERMISSION_PREFIX)
			}),
			"shared surface must not carry a profile-scoped permission: {:?}",
			Surface.Permissions
		);

		assert_eq!(
			Surface.Permissions,
			vec!["core:event:allow-listen".to_string()]
		);
	}

	assert!(
		First
			.iter()
			.find(|Each| Each.Profile == "production")
			.expect("production projection")
			.Permissions
			.contains(&"allow-mountain-commands-production".to_string())
	);

	assert!(
		!Surfaces[Indices[ProductionIndex]]
			.Permissions
			.contains(&"allow-mountain-commands-production".to_string())
	);

	let Rust = super::RenderSecurityProfilesRust(&First);

	assert!(Rust.contains("pub const PROFILE_COUNT: usize = 4;"));

	assert!(Rust.contains("pub const SURFACE_COUNT: usize = 3;"));

	assert!(Rust.contains("const SURFACE_PERMISSIONS_0: &[&str] = &["));

	assert!(Rust.contains("const SURFACE_CSP_0: &[(&str, &str)] = &["));

	assert!(Rust.contains("const SURFACE_COMMAND_STRINGS: &[&str] = &["));

	assert!(Rust.contains("const SURFACE_COMMAND_COLUMNS_0: &[u16] = &["));

	assert!(Rust.contains(
		"const fn Build_Surface_Commands_0() -> [&'static str;"
	));

	assert!(Rust.contains("Permissions: SURFACE_PERMISSIONS_0,"));

	assert!(Rust.contains("AllowedCommands: &SURFACE_COMMANDS_0,"));

	assert!(Rust.contains("Csp: SURFACE_CSP_0,"));

	assert!(Rust.contains("\"production-reactor\" => "));

	assert!(Rust.contains(
		"CapabilityIdentifier: concat!(\"land-profile-\", $Profile),"
	));

	assert!(Rust.contains(
		"PermissionIdentifier: concat!(\"allow-mountain-commands-\", $Profile),"
	));

	assert!(Rust.contains(
		"pub const PROFILES: &[ProfileSecurity] = ProfileSecurityTable!["
	));

	assert!(Rust.contains("pub fn For_Profile(Name: &str)"));
}

#[test]
fn ProfilePermissionTOMLAndCapabilityAreProfileScoped() {
	let Projections = ProfileFixtureProjections();

	let Production = Projections
		.iter()
		.find(|Each| Each.Profile == "production")
		.expect("production row");

	let Parsed = ParsePermissionsTOML(&Production.PermissionTOML)
		.expect("parse profile permission TOML");

	assert_eq!(Parsed.Identifiers, vec!["allow-mountain-commands-production"]);

	assert_eq!(Parsed.Allow, Production.AllowedCommands);

	assert!(Parsed.AggregatePermissions.is_empty());

	assert!(!Production.PermissionTOML.contains("[default]"));

	assert!(!Production.PermissionTOML.contains("\"DebugOnly\""));

	let Capability:serde_json::Value =
		serde_json::from_str(&Production.CapabilityJSON)
			.expect("parse profile capability JSON");

	assert_eq!(
		Capability["identifier"].as_str(),
		Some("land-profile-production")
	);

	assert_eq!(Capability["windows"], serde_json::json!(["*"]));

	assert_eq!(
		Capability["remote"]["urls"],
		serde_json::json!(["http://localhost:*"])
	);

	assert_eq!(
		Capability["permissions"],
		serde_json::json!([
			"allow-mountain-commands-production",
			"core:event:allow-listen",
		])
	);
}

#[test]
fn AggregateDefaultArtifactsStillListEveryRegisteredCommand() {
	let Commands = ProfileFixtureCommands();

	let TOML = RenderPermissionsTOML(&Commands);

	let Parsed = ParsePermissionsTOML(&TOML).expect("parse aggregate TOML");

	assert_eq!(Parsed.Allow, vec!["Always", "DNSOnly", "DebugOnly", "Either"]);

	assert_eq!(Parsed.Identifiers, vec!["allow-mountain-commands"]);

	assert_eq!(Parsed.AggregatePermissions, vec!["allow-mountain-commands"]);

	// The aggregate is intentionally feature-agnostic; the profile projection
	// is the least-privilege view.
	assert!(
		super::CommandsForFeatures(&Commands, &BBTreeSet::new())
			== vec!["Always"]
	);
}

#[test]
fn RenderedCertificateCarriesProfileFactsAndDomainVersion() {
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

	assert_eq!(
		Certificate.Version,

		<super::super::Derive::TauriSurfaceDomain as Hosted::Derivation::Domain>::VERSION
	);

	let Surface =
		Certificate.Metadata.get("Surface").expect("surface metadata");

	assert_eq!(
		Surface["ProfileCount"].as_u64(),
		Some(Rendered.Profiles.len() as u64)
	);

	assert_eq!(
		Surface["Profiles"].as_array().map(Vec::len),
		Some(Rendered.Profiles.len())
	);

	assert!(
		Rendered
			.Files
			.iter()
			.any(|(Path, _)| { Path == super::GENERATED_SECURITY_PROFILES })
	);

	assert!(Rendered.Files.iter().any(|(Path, _)| {
		Path == "Element/Mountain/permissions/profiles/production.toml"
	}));
}

#[test]
fn ProfileProjectionCoversResolvedProfilesAndIsSubsetOfAggregate() {
	let Root = RepoRoot();

	let Rendered = super::RenderArtifacts(&Root).expect("render artifacts");

	let Resolved = super::ResolvedProfileFeatures(&Root)
		.expect("resolve canonical profile features");

	assert_eq!(Rendered.Profiles.len(), Resolved.len());

	assert!(Rendered.Profiles.len() >= 96);

	let Aggregate = Rendered
		.Commands
		.iter()
		.map(|Each| Each.Wire.clone())
		.collect::<BBTreeSet<_>>();

	for Projection in &Rendered.Profiles {
		assert!(
			Projection
				.AllowedCommands
				.iter()
				.all(|Wire| Aggregate.contains(Wire)),
			"profile {} grants a command outside the aggregate surface",
			Projection.Profile
		);

		assert!(
			Projection.AllowedCommands.len() <= Aggregate.len(),
			"profile {} is not leaner than or equal to the aggregate",
			Projection.Profile
		);

		for Command in &Rendered.Commands {
			if Command.Cfg.is_empty() {
				continue;
			}

			let Active = Command
				.Cfg
				.iter()
				.any(|Feature| Projection.Features.contains(Feature));

			assert_eq!(
				Projection.AllowedCommands.contains(&Command.Wire),
				Active,
				"profile {} gated command {} disagrees with its feature set",
				Projection.Profile,
				Command.Wire
			);
		}
	}
}
