//! # LibraryMaintain::Test::FactKeys: FactKeys derivation, rendering and freshness
//!
//! ## Contract
//!
//! - `SCM_Methods_Strip_Merge_Sort_Dedupe`: both protocol channels contribute,
//!   `$` is stripped, names are sorted and deduplicated.
//! - `SCM_Methods_Refuse_Missing_Protocol_Or_Channel`: a missing protocol
//!   channel is refused, never skipped.
//! - `Language_Feature_Channels_Keep_First_Appearance_Order`: comments, block
//!   comments and doc attributes do not contribute; duplicates keep the first
//!   position.
//! - `Render_Emits_Both_Tables_And_Empty_Tables`: the generated banner names
//!   `Maintain FactKeys`, both modules render, and empty tables have no
//!   dangling row.
//! - `Committed_Keys_And_Certificate_Are_Fresh`: the committed `Keys.rs` and
//!   `Keys.certificate.json` equal a fresh derivation (21 SCM methods, 71
//!   language channels).
//! - `Write_Is_If_Changed_And_Check_Detects_Stale`: a temp tree is written
//!   once, a second write changes nothing, and a tampered `Keys.rs` fails the
//!   freshness check.
//! - `MUST` fail on any missing channel, stale artifact or malformed input.
//!
//! ## Limits
//!
//! - The write test works only under a temp directory; it never writes the
//!   repository artifacts.
//! - No Node process is started; every case calls the Rust library directly.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryMaintain::Derive::FactKeys;

/// A typed protocol fact carrying only the given channels.
fn Protocol_Fact(
	Channels:Vec<Store::Upstream::VSCodeProtocolChannel::Type>,
) -> Store::Upstream::VSCodeProtocol::Fact {
	Store::Upstream::VSCodeProtocol::Fact {
		Channels,

		Shapes:Vec::new(),

		Methods:Vec::new(),

		Aliases:Vec::new(),

		ProxyOrder:Vec::new(),

		Proxies:Vec::new(),

		Inventory:Store::Upstream::VSCodeProtocolInventory::Type {
			Key:"protocol".to_string(),

			Shapes:0,

			ShapeNames:Vec::new(),

			ShapeMethods:std::collections::BTreeMap::new(),

			DollarMethods:0,

			RegisterMethods:0,

			ProxyIdentifiers:0,
		},
	}
}

#[test]
fn SCM_Methods_Strip_Merge_Sort_Dedupe() {
	let Protocol = Protocol_Fact(vec![
		Store::Upstream::VSCodeProtocolChannel::Type {
			Name:"MainThreadQuickDiff".to_string(),

			ContextKey:"MainThreadQuickDiff".to_string(),

			Shape:"MainThreadQuickDiffShape".to_string(),

			Methods:vec![
				"$registerQuickDiffProvider".to_string(),
				"$updateGroup".to_string(),
			],
		},
		Store::Upstream::VSCodeProtocolChannel::Type {
			Name:"MainThreadSCM".to_string(),

			ContextKey:"MainThreadSCM".to_string(),

			Shape:"MainThreadSCMShape".to_string(),

			Methods:vec![
				"$registerSourceControl".to_string(),
				"$updateGroup".to_string(),
			],
		},
	]);

	let Methods =
		FactKeys::SCMMethods::Fn(&Protocol).expect("collects both channels");

	assert_eq!(
		Methods,
		vec![
			"registerQuickDiffProvider",
			"registerSourceControl",
			"updateGroup"
		]
	);
}

#[test]
fn SCM_Methods_Refuse_Missing_Protocol_Or_Channel() {
	let MissingProtocol = FactKeys::SCMMethods::Fn(&Protocol_Fact(Vec::new()))
		.expect_err("missing protocol channels are refused");

	assert!(
		MissingProtocol
			.contains("protocol fact is missing channel `MainThreadSCM`"),
		"{MissingProtocol}"
	);

	let MissingChannel = FactKeys::SCMMethods::Fn(&Protocol_Fact(vec![
		Store::Upstream::VSCodeProtocolChannel::Type {
			Name:"MainThreadSCM".to_string(),

			ContextKey:"MainThreadSCM".to_string(),

			Shape:"MainThreadSCMShape".to_string(),

			Methods:Vec::new(),
		},
	]))
	.expect_err("missing MainThreadQuickDiff is refused");

	assert!(MissingChannel.contains("MainThreadQuickDiff"));
}

#[test]
fn Language_Feature_Channels_Keep_First_Appearance_Order() {
	let Source = r#"
/// "language:docOnly" is documentation, not a channel.
fn Route(Command:&str) -> i32 {
	match Command {
		"language:provideHover" => 1,
		// "language:commentedOut" => 2,
		"language:provideDefinition" | "language:provideTypeDefinition" => 3,
		/* "language:blockCommented" => 4, */
		/* outer /* "language:nestedBlockCommented" */ still a comment */
		"language:provideHover" => 5,
		"not-a-channel" => 6,
		_ => 0,
	}
}
"#;

	let Channels =
		FactKeys::LanguageFeatureChannels::Fn(Source).expect("parses Route.rs");

	assert_eq!(
		Channels,
		vec![
			"language:provideHover",
			"language:provideDefinition",
			"language:provideTypeDefinition"
		]
	);
}

#[test]
fn Language_Feature_Channels_Refuse_Unparseable_Source() {
	assert!(FactKeys::LanguageFeatureChannels::Fn("fn broken( {").is_err());
}

#[test]
fn Render_Emits_Both_Tables_And_Empty_Tables() {
	let Text = FactKeys::Render::Fn(
		&[String::from("updateGroup")],
		&[String::from("language:provideHover")],
	);

	assert!(Text.contains("Generated by `Maintain FactKeys`"));

	assert!(Text.contains("pub mod SCMMethods {"));

	assert!(Text.contains("pub mod LanguageFeatureChannels {"));

	assert!(Text.contains("\"updateGroup\","));

	assert!(Text.contains("\"language:provideHover\","));

	assert!(Text.ends_with('\n'));

	let Empty = FactKeys::Render::Fn(&[], &[]);

	assert_eq!(Empty.matches("pub const Const:&[&str] = &[];").count(), 2);
}

#[test]
fn Committed_Keys_And_Certificate_Are_Fresh() {
	let Root = LibraryMaintain::Runtime::Root::Fn::Fn()
		.expect("Land root is above the test working directory");

	let Artifacts = FactKeys::Compute::Fn(&Root).expect("derives both tables");

	assert_eq!(Artifacts.SCM.len(), 21);

	assert_eq!(Artifacts.Language.len(), 71);

	let Keys =
		std::fs::read_to_string(Root.join(FactKeys::Constants::KeysRust))
			.expect("Keys.rs exists");

	let Certificate =
		std::fs::read_to_string(Root.join(FactKeys::Constants::Certificate))
			.expect("Keys.certificate.json exists");

	assert_eq!(Keys, Artifacts.Keys);

	assert_eq!(Certificate, Artifacts.Certificate);

	let Parsed = Hosted::Certificate::Parse(&Certificate)
		.expect("certificate is canonical JSON");

	assert_eq!(Parsed.Generator, FactKeys::Constants::Generator);

	assert_eq!(Parsed.Schema, FactKeys::Constants::Schema);

	assert_eq!(Parsed.Domain, FactKeys::Constants::Domain_ID);

	assert_eq!(Parsed.Machine, Hosted::Derivation::MachineVersion);

	assert_eq!(
		Parsed.Metadata.get("OutputSchema").and_then(serde_json::Value::as_str),
		Some(FactKeys::Constants::Output_Schema)
	);

	assert_eq!(
		Parsed
			.Metadata
			.get("Counts")
			.and_then(|Each| Each.get("SCMMethods"))
			.and_then(serde_json::Value::as_u64),
		Some(21)
	);

	assert_eq!(
		Parsed
			.Metadata
			.get("Counts")
			.and_then(|Each| Each.get("LanguageFeatureChannels"))
			.and_then(serde_json::Value::as_u64),
		Some(71)
	);

	assert_eq!(Parsed.Key, Parsed.Input);

	assert!(
		Hosted::Certificate::Verify(&Parsed).is_empty(),
		"canonical certificate verifies: {:?}",
		Hosted::Certificate::Verify(&Parsed)
	);

	assert!(
		Hosted::Certificate::Fresh(&Parsed, &Root).is_empty(),
		"canonical certificate digests match disk"
	);

	FactKeys::Check::Fn()
		.expect("committed key artifacts match a fresh derivation");
}

fn Temp_Root(Tag:&str) -> std::path::PathBuf {
	let Path = std::env::temp_dir()
		.join(format!("land-factkeys-{Tag}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Path);

	std::fs::create_dir_all(Path.join("Target"))
		.expect("creates target directory");

	std::fs::create_dir_all(Path.join(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing",
	))
	.expect("creates route directory");

	let Store_Path = Path.join("Target").join("Knowledge.redb");

	Store::Upstream::VSCodeProtocolInventory::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeProtocolInventory::Type {
			Key:"protocol".to_string(),

			Shapes:0,

			ShapeNames:Vec::new(),

			ShapeMethods:std::collections::BTreeMap::new(),

			DollarMethods:0,

			RegisterMethods:0,

			ProxyIdentifiers:0,
		}],
	)
	.expect("writes protocol inventory");

	Store::Upstream::VSCodeProtocolChannel::Write(
		&Store_Path,
		&[
			Store::Upstream::VSCodeProtocolChannel::Type {
				Name:"MainThreadSCM".to_string(),

				ContextKey:"MainThreadSCM".to_string(),

				Shape:"MainThreadSCMShape".to_string(),

				Methods:vec!["$updateGroup".to_string()],
			},
			Store::Upstream::VSCodeProtocolChannel::Type {
				Name:"MainThreadQuickDiff".to_string(),

				ContextKey:"MainThreadQuickDiff".to_string(),

				Shape:"MainThreadQuickDiffShape".to_string(),

				Methods:vec!["$registerQuickDiffProvider".to_string()],
			},
		],
	)
	.expect("writes protocol channels");

	std::fs::write(
		Path.join(FactKeys::Constants::LanguageRouteSource),
		r#"
fn Route(Command:&str) -> i32 {
	match Command {
		"language:provideHover" => 1,
		_ => 0,
	}
}
"#,
	)
	.expect("writes Route.rs");

	Path
}

#[test]
fn Write_Is_If_Changed_And_Check_Detects_Stale() {
	let Root = Temp_Root("write");

	let First = FactKeys::Write::Fn(&Root).expect("writes both artifacts");

	assert_eq!(First, 2);

	let Second = FactKeys::Write::Fn(&Root).expect("second write is a no-op");

	assert_eq!(Second, 0);

	FactKeys::Check::At::Fn(&Root).expect("temp artifacts are fresh");

	let KeysPath = Root.join(FactKeys::Constants::KeysRust);

	let Text = std::fs::read_to_string(&KeysPath).expect("Keys.rs exists");

	assert!(Text.contains("Maintain FactKeys"));

	let Certificate =
		std::fs::read_to_string(Root.join(FactKeys::Constants::Certificate))
			.expect("certificate exists");

	let Parsed = Hosted::Certificate::Parse(&Certificate)
		.expect("certificate is canonical JSON");

	assert_eq!(Parsed.Generator, FactKeys::Constants::Generator);

	assert_eq!(Parsed.Schema, FactKeys::Constants::Schema);

	assert_eq!(Parsed.Domain, FactKeys::Constants::Domain_ID);

	assert!(
		Hosted::Certificate::Verify(&Parsed).is_empty(),
		"canonical certificate verifies"
	);

	std::fs::write(&KeysPath, format!("{Text}// stale\n"))
		.expect("tampers Keys.rs");

	assert!(FactKeys::Check::At::Fn(&Root).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Write_Refuses_Missing_Input() {
	let Root = std::env::temp_dir()
		.join(format!("land-factkeys-missing-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("creates temp root");

	assert!(FactKeys::Write::Fn(&Root).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}
