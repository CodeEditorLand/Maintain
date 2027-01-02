//! # AssetTables::Tests: pure projection, render and domain contract tests
//!
//! ## Contract
//!
//! - `Fixture`: a small synthetic contribution fact (one extension with a
//!   localized color theme, a localized icon theme and an unresolved product
//!   icon theme; one extension with a literal icon theme; one extension with no
//!   themes) plus the matching label tables.
//! - Tests cover the MIME projection and its policy flags, label resolution and
//!   ordering, deterministic Rust/TypeScript rendering (including the compact
//!   Rust and TypeScript string-pool/tuple round-trips), and domain
//!   memory/persistent caching, certificate equality/verification and
//!   `Check`/`Emit` write-if-changed behavior under an OS temp directory only.
//!
//! ## Limits
//!
//! - Never writes under the repository root; no external tools or builds are
//!   invoked.

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{Cache, Domain as _, FileStore, Machine};
use ::AssetTables::{
	Compute,
	Facts::{self, ContributionFact, InputFacts},
	Model::Output_Schema,
};

use super::{
	Derive::{Domain, Input},
	Gate,
	Render,
};

fn Fact_Text() -> String {
	let Fact = serde_json::json!({
		"Extensions":[
			{
				"Directory":"theme-none",
				"ID":"acme.two",
				"Themes":[
					{
						"ID":"Plain Icons",
						"Kind":"iconTheme",
						"Label":"Plain Icons",
						"Path":"./icons/plain.json",
						"UITheme":"",
					},
				],
			},
			{
				"Directory":"theme-acme",
				"ID":"acme.one",
				"Themes":[
					{
						"ID":"Acme Dark",
						"Kind":"theme",
						"Label":"%darkLabel%",
						"Path":"./themes/dark.json",
						"UITheme":"vs-dark",
					},
					{
						"ID":"acme-icons",
						"Kind":"iconTheme",
						"Label":"%iconsLabel%",
						"Path":"./icons/acme.json",
						"UITheme":"",
					},
					{
						"ID":"acme-product",
						"Kind":"productIconTheme",
						"Label":"%missingLabel%",
						"Path":"./producticons/acme.json",
						"UITheme":"",
					},
				],
			},
			{
				"Directory":"no-themes",
				"ID":"acme.empty",
				"Themes":[],
			},
		],
		"Scanned":3,
		"Schema":"Land.VSCodeContributions/1",
		"Skipped":0,
	});

	serde_json::to_string_pretty(&Fact).expect("fact json")
}

fn NLS_Text() -> String {
	serde_json::json!({
		"darkLabel":"Acme Dark (Localized)",
		"iconsLabel":"Acme Icons",
	})
	.to_string()
}

fn Fixture() -> InputFacts {
	let Contributions: ContributionFact =
		serde_json::from_str(&Fact_Text()).expect("fixture fact");

	let mut NLS = BBTreeMap::new();

	NLS.insert(String::from("theme-acme"), Some(NLS_Text()));

	NLS.insert(String::from("theme-none"), None);

	let mut Assets = vec![
		Asset(
			"Element/Mountain/app-icon.svg",
			"icon-source",
			&["Icon::Variant::Source_File", "Icon::Workbench::Render"],
		),
		Asset(
			"Element/Mountain/app-icon-reactor.svg",
			"icon-source",
			&["Icon::Variant::Source_File", "Icon::Workbench::Render"],
		),
		Asset(
			Facts::Codicon_Library_Path,
			"codicon-definition",
			&["Sky::Bridge::InstallUIRequests"],
		),
		Asset(
			Facts::Codicon_Metadata_Path,
			"codicon-definition",
			&["Mountain::DebugREPL::Snapshot::Icons"],
		),
		Asset(
			Facts::Gallery_Product_Path,
			"gallery-product",
			&["Rest::Extension::Builtin::Gallery::Configured"],
		),
	];

	for Relative in [
		"theme-acme/themes/dark.json",
		"theme-acme/icons/acme.json",
		"theme-acme/producticons/acme.json",
		"theme-none/icons/plain.json",
	] {
		Assets.push(Asset(
			&format!("{}/{Relative}", Facts::Editor_Extensions_Path),
			"theme-file",
			&["Sky::Bridge::InstallIconThemes"],
		));
	}

	Assets.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	let Gallery = Facts::Gallery_Keys
		.iter()
		.map(|Key| {
			::AssetTables::Model::GalleryRow {
				Key: (*Key).to_string(),
				Value: String::from("https://example.invalid/gallery"),
				Consumer: String::from(
					"Rest::Extension::Builtin::Gallery::Configured",
				),
			}
		})
		.collect();

	InputFacts {
		Contributions,

		NLS,

		Absent_Optional_Inputs: Vec::new(),

		Assets,

		Gallery,

		Inputs: Vec::new(),
	}
}

fn Asset(
	Path: &str,

	Kind: &str,

	Consumers: &[&str],
) -> ::AssetTables::Model::AssetRow {
	::AssetTables::Model::AssetRow {
		Path: Path.to_string(),

		Kind: Kind.to_string(),

		Bytes: 1,

		SHA256: "0".repeat(64),

		Present: true,

		Consumers: Consumers.iter().map(|Each| (*Each).to_string()).collect(),
	}
}

fn Output() -> ::AssetTables::Model::Output {
	Compute::Fn(&Fixture()).expect("fixture compute")
}

/// Decode the compact TypeScript theme tables back into typed rows.
fn Decode_TypeScript_Themes(Text: &str) -> Vec<::AssetTables::Model::ThemeRow> {
	let Between = |Start: &str, End: &str| -> String {
		let From = Text.find(Start).expect("compact table start") + Start.len();

		let Rest = &Text[From..];

		let To = Rest.find(End).expect("compact table end");

		Rest[..To].to_string()
	};

	let Strings: Vec<String> =
		Between("const ThemeStrings: readonly string[] = [", "];")
			.lines()
			.map(str::trim)
			.filter(|Line| !Line.is_empty())
			.map(|Line| {
				serde_json::from_str::<String>(Line.trim_end_matches(','))
					.expect("pool string")
			})
			.collect();

	Between("const ThemeRowValues: readonly ThemeRowValues[] = [", "];")
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| {
			let Inner = Line
				.strip_prefix('[')
				.and_then(|Each| Each.strip_suffix("],"))
				.expect("theme row tuple");

			let Indices: Vec<usize> = Inner
				.split(',')
				.map(|Each| {
					Each.trim().parse::<usize>().expect("theme row index")
				})
				.collect();

			assert_eq!(Indices.len(), 10, "ten theme row columns");

			let Field = |Slot: usize| Strings[Indices[Slot]].clone();

			::AssetTables::Model::ThemeRow {
				ExtensionID: Field(0),
				Publisher: Field(1),
				Name: Field(2),
				Directory: Field(3),
				Kind: Field(4),
				ID: Field(5),
				Label: Field(6),
				RawLabel: Field(7),
				Path: Field(8),
				UITheme: Field(9),
			}
		})
		.collect()
}

/// Decode the compact Rust asset tables back into typed rows.
fn Decode_Rust_Tables(
	Text: &str,
) -> (
	Vec<::AssetTables::Model::MIMERow>,
	Vec<::AssetTables::Model::ThemeRow>,
	Vec<::AssetTables::Model::IconRow>,
	Vec<::AssetTables::Model::AssetRow>,
	Vec<::AssetTables::Model::GalleryRow>,
) {
	let Between = |Start: &str, End: &str| -> String {
		let From =
			Text.find(Start).expect("compact Rust table start") + Start.len();

		let Rest = &Text[From..];

		let To = Rest.find(End).expect("compact Rust table end");

		Rest[..To].to_string()
	};

	let Unquote = |Line: &str| -> String {
		let Inner = Line
			.trim()
			.trim_end_matches(',')
			.strip_prefix('"')
			.and_then(|Each| Each.strip_suffix('"'))
			.expect("rust string literal");

		let mut Out = String::new();

		let mut Escaped = false;

		for Character in Inner.chars() {
			if Escaped {
				Out.push(match Character {
					'n' => '\n',
					't' => '\t',
					'r' => '\r',
					'0' => '\0',
					Other => Other,
				});

				Escaped = false;
			} else if Character == '\\' {
				Escaped = true;
			} else {
				Out.push(Character);
			}
		}

		Out
	};

	let Strings: Vec<String> = Between("const STRINGS:&[&str] = &[", "];")
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| Unquote(Line))
		.collect();

	let Tuple_Fields = |Line: &str| -> Vec<String> {
		let Inner = Line
			.trim()
			.strip_prefix('(')
			.and_then(|Each| Each.strip_suffix("),"))
			.expect("tuple row");

		Inner.split(',').map(|Each| Each.trim().to_string()).collect()
	};

	let MIME: Vec<::AssetTables::Model::MIMERow> =
		Between("const MIME_COLUMNS:&[(u16, u16, u16, bool, bool)] = &[", "];")
			.lines()
			.map(str::trim)
			.filter(|Line| !Line.is_empty())
			.map(|Line| {
				let Fields = Tuple_Fields(Line);

				assert_eq!(Fields.len(), 5, "five MIME columns");

				::AssetTables::Model::MIMERow {
					Extension: Strings
						[Fields[0].parse::<usize>().expect("extension index")]
					.clone(),
					MediaType: Strings
						[Fields[1].parse::<usize>().expect("media type index")]
					.clone(),
					Bare: Strings
						[Fields[2].parse::<usize>().expect("bare index")]
					.clone(),
					Cacheable: Fields[3] == "true",
					AssetRequest: Fields[4] == "true",
				}
			})
			.collect();

	let Themes:Vec<::AssetTables::Model::ThemeRow> = Between(
		"const THEME_COLUMNS:&[(u16, u16, u16, u16, u16, u16, u16, u16, u16, u16)] = &[",

		"];",
	)
	.lines()
	.map(str::trim)
	.filter(|Line| !Line.is_empty())
	.map(|Line| {
		let Fields = Tuple_Fields(Line);

		assert_eq!(Fields.len(), 10, "ten theme columns");

		let Field = |Slot:usize| {
			Strings[Fields[Slot].parse::<usize>().expect("theme index")].clone()
		};

		::AssetTables::Model::ThemeRow {
			ExtensionID:Field(0),
			Publisher:Field(1),
			Name:Field(2),
			Directory:Field(3),
			Kind:Field(4),
			ID:Field(5),
			Label:Field(6),
			RawLabel:Field(7),
			Path:Field(8),
			UITheme:Field(9),
		}
	})
	.collect();

	let Icons: Vec<::AssetTables::Model::IconRow> = Between(
		"const ICON_COLUMNS:&[(u16, u16, u16, u16, u16, u16, u16, u16, u16)] = &[",
		"];",
	)
	.lines()
	.map(str::trim)
	.filter(|Line| !Line.is_empty())
	.map(|Line| {
		let Fields = Tuple_Fields(Line);

		assert_eq!(Fields.len(), 9, "nine icon columns");

		let Field = |Slot: usize| {
			Strings[Fields[Slot].parse::<usize>().expect("icon index")].clone()
		};

		::AssetTables::Model::IconRow {
			Key: Field(0),
			Label: Field(1),
			Source: Field(2),
			Accent: Field(3),
			MarkFill: Field(4),
			MarkOpacity: Field(5),
			CodeIcon: Field(6),
			TitlebarDark: Field(7),
			TitlebarLight: Field(8),
		}
	})
	.collect();

	let Consumer_Sets: Vec<Vec<String>> =
		Between("const ASSET_CONSUMER_SETS:&[&[&str]] = &[", "];")
			.lines()
			.map(str::trim)
			.filter(|Line| !Line.is_empty())
			.map(|Line| {
				let mut Out = Vec::new();

				let mut Rest = Line;

				while let Some(At) = Rest.find("STRINGS[") {
					let Tail = &Rest[At + "STRINGS[".len()..];

					let End = Tail.find(']').expect("consumer index end");

					Out.push(
						Strings[Tail[..End]
							.parse::<usize>()
							.expect("consumer index")]
						.clone(),
					);

					Rest = &Tail[End + 1..];
				}

				Out
			})
			.collect();

	let Assets: Vec<::AssetTables::Model::AssetRow> = Between(
		"const ASSET_COLUMNS:&[(u16, u16, u64, u16, bool, u16)] = &[",
		"];",
	)
	.lines()
	.map(str::trim)
	.filter(|Line| !Line.is_empty())
	.map(|Line| {
		let Fields = Tuple_Fields(Line);

		assert_eq!(Fields.len(), 6, "six asset columns");

		::AssetTables::Model::AssetRow {
			Path: Strings
				[Fields[0].parse::<usize>().expect("asset path index")]
			.clone(),
			Kind: Strings
				[Fields[1].parse::<usize>().expect("asset kind index")]
			.clone(),
			Bytes: Fields[2].parse::<u64>().expect("asset bytes"),
			SHA256: Strings
				[Fields[3].parse::<usize>().expect("asset digest index")]
			.clone(),
			Present: Fields[4] == "true",
			Consumers: Consumer_Sets
				[Fields[5].parse::<usize>().expect("consumer set index")]
			.clone(),
		}
	})
	.collect();

	let Gallery: Vec<::AssetTables::Model::GalleryRow> =
		Between("const GALLERY_COLUMNS:&[(u16, u16, u16)] = &[", "];")
			.lines()
			.map(str::trim)
			.filter(|Line| !Line.is_empty())
			.map(|Line| {
				let Fields = Tuple_Fields(Line);

				assert_eq!(Fields.len(), 3, "three gallery columns");

				::AssetTables::Model::GalleryRow {
					Key: Strings[Fields[0]
						.parse::<usize>()
						.expect("gallery key index")]
					.clone(),
					Value: Strings[Fields[1]
						.parse::<usize>()
						.expect("gallery value index")]
					.clone(),
					Consumer: Strings[Fields[2]
						.parse::<usize>()
						.expect("gallery consumer index")]
					.clone(),
				}
			})
			.collect();

	(MIME, Themes, Icons, Assets, Gallery)
}

#[test]
fn Projects_MIME_Rows_And_Policy_Flags() {
	let Computed = Output();

	assert_eq!(Computed.Schema, Output_Schema);

	assert_eq!(Computed.MIME.len(), Hosted::MIME::FromExtension::ROWS.len());

	assert_eq!(Computed.Counts.Cacheable, Compute::Cacheable_Extensions.len());

	assert_eq!(
		Computed.Counts.AssetRequest,
		Compute::Asset_Request_Extensions.len()
	);

	for (Row, Pair) in
		Computed.MIME.iter().zip(Hosted::MIME::FromExtension::ROWS.iter())
	{
		let (Extension, MediaType) = *Pair;

		assert_eq!(Row.Extension, Extension);

		assert_eq!(Row.MediaType, MediaType);

		assert_eq!(Row.Bare, Hosted::MIME::Bare::Fn(MediaType));
	}

	let Row = |Extension: &str| {
		Computed
			.MIME
			.iter()
			.find(|Row| Row.Extension == Extension)
			.expect("mime row")
	};

	assert!(Row("js").Cacheable && Row("js").AssetRequest);

	assert!(Row("css").Cacheable && Row("css").AssetRequest);

	assert!(Row("woff2").Cacheable && Row("woff2").AssetRequest);

	assert!(Row("json").AssetRequest && !Row("json").Cacheable);

	assert!(Row("map").AssetRequest && !Row("map").Cacheable);

	assert!(Row("wasm").AssetRequest && !Row("wasm").Cacheable);

	assert!(Row("ico").Cacheable && !Row("ico").AssetRequest);

	assert!(!Row("md").Cacheable && !Row("md").AssetRequest);

	assert_eq!(Row("js").Bare, "application/javascript");

	assert_eq!(Row("js").MediaType, "application/javascript; charset=utf-8");

	assert_eq!(Row("woff2").Bare, "font/woff2");
}

#[test]
fn Resolves_Theme_Labels_In_Extension_And_Manifest_Order() {
	let Computed = Output();

	assert_eq!(Computed.Counts.Themes, 4);

	assert_eq!(Computed.Counts.ThemeExtensions, 2);

	let Rows: Vec<(&str, &str, &str, &str)> = Computed
		.Themes
		.iter()
		.map(|Row| {
			(
				Row.Directory.as_str(),
				Row.Kind.as_str(),
				Row.ID.as_str(),
				Row.Label.as_str(),
			)
		})
		.collect();

	assert_eq!(
		Rows,
		vec![
			("theme-acme", "theme", "Acme Dark", "Acme Dark (Localized)"),
			("theme-acme", "iconTheme", "acme-icons", "Acme Icons"),
			("theme-acme", "productIconTheme", "acme-product", "acme-product"),
			("theme-none", "iconTheme", "Plain Icons", "Plain Icons"),
		]
	);

	assert_eq!(Computed.Themes[0].ExtensionID, "acme.one");

	assert_eq!(Computed.Themes[0].Publisher, "acme");

	assert_eq!(Computed.Themes[0].Name, "one");

	assert_eq!(Computed.Themes[0].RawLabel, "%darkLabel%");

	assert_eq!(Computed.Themes[0].UITheme, "vs-dark");

	assert_eq!(Computed.Themes[3].ExtensionID, "acme.two");

	assert_eq!(Computed.Themes[3].Publisher, "acme");

	assert_eq!(Computed.Themes[3].Name, "two");

	assert!(Computed.Findings.is_empty());
}

#[test]
fn Renders_Deterministic_Rust_And_TypeScript_Tables() {
	let Computed = Output();

	let Rust_First = Render::Rust(&Computed);

	assert_eq!(Rust_First, Render::Rust(&Computed));

	assert!(Rust_First.contains(&format!(
		"pub const DIGEST:&str = \"{}\";",
		Computed.Digest
	)));

	assert!(Rust_First.contains("const STRINGS:&[&str] = &["));

	assert!(
		Rust_First
			.contains("const MIME_COLUMNS:&[(u16, u16, u16, bool, bool)] = &[")
	);

	assert!(Rust_First.contains(&format!(
		"const fn Build_MIME_Rows() -> [MIMERow; {}]",
		Computed.MIME.len()
	)));

	assert!(
		Rust_First
			.contains("pub const MIME_ROWS:&[MIMERow] = &Build_MIME_Rows();")
	);

	assert!(Rust_First.contains(
		"const THEME_COLUMNS:&[(u16, u16, u16, u16, u16, u16, u16, u16, u16, u16)] = &["
	));

	assert!(Rust_First.contains(&format!(
		"const fn Build_Theme_Rows() -> [ThemeRow; {}]",
		Computed.Themes.len()
	)));

	assert!(
		Rust_First.contains(
			"pub const THEME_ROWS:&[ThemeRow] = &Build_Theme_Rows();"
		)
	);

	assert!(!Rust_First.contains("ThemeRow { ExtensionID:\"acme.one\""));

	assert!(Rust_First.contains("\t\"Acme Dark (Localized)\","));

	assert!(!Rust_First.contains("MIMERow { Extension:\"js\""));

	assert!(!Rust_First.contains("MIMERow { Extension:\"ico\""));

	assert_eq!(
		Rust_First
			.matches("\t\"application/javascript; charset=utf-8\",\n")
			.count(),
		1
	);

	let (MIME, Themes, Icons, Assets, Gallery) =
		Decode_Rust_Tables(&Rust_First);

	assert_eq!(MIME, Computed.MIME);

	assert_eq!(Themes, Computed.Themes);

	assert_eq!(Icons, Computed.Icons);

	assert_eq!(Assets, Computed.Assets);

	assert_eq!(Gallery, Computed.Gallery);

	let TypeScript_First = Render::TypeScript(&Computed);

	assert_eq!(TypeScript_First, Render::TypeScript(&Computed));

	assert!(TypeScript_First.contains(&format!(
		"export const THEME_DIGEST: string = \"{}\";",
		Computed.Digest
	)));

	assert!(TypeScript_First.contains("export const THEME_COUNT: number = 4;"));

	assert!(
		TypeScript_First.contains("const ThemeStrings: readonly string[] = [")
	);

	assert!(TypeScript_First.contains("type ThemeRowValues = readonly ["));

	assert!(TypeScript_First.contains(
		"export const THEME_ROWS: readonly ThemeRow[] = ThemeRowValues.map("
	));

	assert!(!TypeScript_First.contains("ExtensionID: \""));

	assert!(TypeScript_First.contains("\t\"Acme Dark (Localized)\","));

	assert!(TypeScript_First.contains("\t\"acme-product\","));

	assert_eq!(TypeScript_First.matches("\t\"acme\",\n").count(), 1);

	assert_eq!(Decode_TypeScript_Themes(&TypeScript_First), Computed.Themes);

	let Invariants = Render::Invariants(&Computed);

	assert!(
		Invariants.iter().all(|Each| Each.Ok),
		"invariants: {Invariants:?}"
	);
}

#[test]
fn Projects_Icon_Variants_And_Asset_Graph() {
	let Computed = Output();

	assert_eq!(Computed.Icons.len(), ::Icon::Variant::IconVariant::All.len());

	assert_eq!(Computed.Counts.Icons, Computed.Icons.len());

	assert_eq!(Computed.Counts.Assets, Computed.Assets.len());

	assert_eq!(Computed.Counts.Gallery, Computed.Gallery.len());

	for Variant in ::Icon::Variant::IconVariant::All {
		let Row = Computed
			.Icons
			.iter()
			.find(|Each| Each.Key == Variant.Key())
			.expect("icon row");

		assert_eq!(Row.Label, Variant.Label());

		assert_eq!(Row.Accent, Variant.Accent());

		assert_eq!(
			Row.Source,
			format!("Element/Mountain/{}", Variant.Source_File())
		);

		assert_eq!(Row.CodeIcon, ::Icon::Workbench::Code_Icon_File);
	}

	assert!(Computed.Findings.is_empty(), "{:?}", Computed.Findings);

	assert!(
		Computed
			.Assets
			.iter()
			.all(|Row| Row.Present && !Row.Consumers.is_empty())
	);

	let Rust_Text = Render::Rust(&Computed);

	assert!(Rust_Text.contains(
		"const ICON_COLUMNS:&[(u16, u16, u16, u16, u16, u16, u16, u16, u16)] = &["
	));

	assert!(Rust_Text.contains("const ASSET_CONSUMER_SETS:&[&[&str]] = &["));

	assert!(Rust_Text.contains(
		"const ASSET_COLUMNS:&[(u16, u16, u64, u16, bool, u16)] = &["
	));

	assert!(
		Rust_Text.contains("const GALLERY_COLUMNS:&[(u16, u16, u16)] = &[")
	);

	assert!(
		Rust_Text
			.contains("pub const ICON_ROWS:&[IconRow] = &Build_Icon_Rows();")
	);

	assert!(
		Rust_Text.contains(
			"pub const ASSET_ROWS:&[AssetRow] = &Build_Asset_Rows();"
		)
	);

	assert!(Rust_Text.contains(
		"pub const GALLERY_ROWS:&[GalleryRow] = &Build_Gallery_Rows();"
	));

	assert!(!Rust_Text.contains("IconRow { Key:\"reactor\""));

	assert!(
		!Rust_Text
			.contains("AssetRow { Path:\"Element/Mountain/app-icon.svg\"")
	);

	assert!(!Rust_Text.contains("GalleryRow { Key:\"serviceUrl\""));

	let (_, Themes, Icons, Assets, Gallery) = Decode_Rust_Tables(&Rust_Text);

	assert_eq!(Themes, Computed.Themes);

	assert_eq!(Icons, Computed.Icons);

	assert_eq!(Assets, Computed.Assets);

	assert_eq!(Gallery, Computed.Gallery);
}

#[test]
fn Detects_Missing_And_Unconsumed_Assets() {
	let Mutated = Fixture();

	let mut Changed = InputFacts {
		Contributions: Mutated.Contributions,

		NLS: Mutated.NLS,

		Absent_Optional_Inputs: Mutated.Absent_Optional_Inputs,

		Assets: Mutated.Assets,

		Gallery: Mutated.Gallery,

		Inputs: Vec::new(),
	};

	for Asset in &mut Changed.Assets {
		if Asset.Path == "Element/Mountain/app-icon.svg" {
			Asset.Present = false;

			Asset.SHA256 = String::new();
		}

		if Asset.Path == Facts::Codicon_Metadata_Path {
			Asset.Consumers.clear();
		}
	}

	let Computed = Compute::Fn(&Changed).expect("mutated compute");

	assert!(Computed.Findings.iter().any(|Each| {
		Each.Severity == "Error" && Each.Code == "MissingAsset"
	}));

	assert!(Computed.Findings.iter().any(|Each| {
		Each.Severity == "Error" && Each.Code == "UnconsumedAsset"
	}));

	assert!(Computed.Findings.iter().any(|Each| {
		Each.Severity == "Error" && Each.Code == "MissingVariantSource"
	}));

	assert!(
		Render::Invariants(&Computed)
			.iter()
			.any(|Each| Each.ID == "Graph" && !Each.Ok)
	);
}

#[test]
fn Domain_Derives_From_Fixture_Caches_And_Verifies_Certificate() {
	let Root = std::env::temp_dir()
		.join(format!("land-asset-tables-test-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Rest/Generated/Fact"))
		.expect("fact dir");

	std::fs::create_dir_all(Root.join("Substrate/Hosted/Source/MIME"))
		.expect("mime dir");

	std::fs::create_dir_all(
		Root.join(Facts::Editor_Extensions_Path).join("theme-acme"),
	)
	.expect("nls dir");

	std::fs::create_dir_all(
		Root.join(Facts::Editor_Extensions_Path).join("theme-none"),
	)
	.expect("empty nls dir");

	for Relative in [
		"Element/Mountain/app-icon.svg",
		"Element/Mountain/app-icon-reactor.svg",
		"Element/Sky/Public/product.json",
		Facts::Codicon_Library_Path,
		Facts::Codicon_Metadata_Path,
		"theme-acme/themes/dark.json",
		"theme-acme/icons/acme.json",
		"theme-acme/producticons/acme.json",
		"theme-none/icons/plain.json",
	] {
		let Target = if Relative.starts_with("theme-") {
			Root.join(Facts::Editor_Extensions_Path).join(Relative)
		} else {
			Root.join(Relative)
		};

		if let Some(Parent) = Target.parent() {
			std::fs::create_dir_all(Parent).expect("asset dir");
		}

		std::fs::write(
			Target,
			if Relative == Facts::Gallery_Product_Path {
				serde_json::json!({
					"extensionsGallery": {
						"itemUrl":"https://example.invalid/item",
						"resourceUrlTemplate":"https://example.invalid/file",
						"serviceUrl":"https://example.invalid/gallery",
					}
				})
				.to_string()
			} else {
				String::from("// fixture asset\n")
			},
		)
		.expect("write fixture asset");
	}

	std::fs::write(Root.join(Facts::MIME_Path), "// fixture MIME table\n")
		.expect("write mime source");

	std::fs::create_dir_all(Root.join("Target")).expect("store dir");

	Rest::Fact::Upstream::Contribution::Write::Fn(
		&Root.join(Facts::Contribution_Path),
		&{
			let Eliminated: serde_json::Value =
				serde_json::from_str(&Fact_Text()).expect("fixture fact value");

			Eliminated
		},
	)
	.expect("publish fact");

	std::fs::write(
		Root.join(Facts::Editor_Extensions_Path)
			.join("theme-acme/package.nls.json"),
		NLS_Text(),
	)
	.expect("write nls");

	let Input = Input::New(&Root);

	let Machine = Machine::New();

	let First = Machine.Derive::<Domain>(&Input).expect("first derive");

	assert_eq!(First.Cache, Cache::Computed);

	let Second = Machine.Derive::<Domain>(&Input).expect("second derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(First.Value, Second.Value);

	assert_eq!(First.Certificate, Second.Certificate);

	let Encoded = <Domain as Hosted::Derivation::Domain>::Encode(&First.Value)
		.expect("encode");

	assert_eq!(
		<Domain as Hosted::Derivation::Domain>::Decode(&Encoded)
			.expect("decode"),
		First.Value
	);

	let Rust_Text = Render::Rust(&First.Value);

	let TypeScript_Text = Render::TypeScript(&First.Value);

	let Certificate_Text = Render::Certificate_Text(
		&Input,
		&First.Value,
		&[
			(Render::Asset_Tables_Rust_Path, Rust_Text.as_str()),
			(Render::Asset_Tables_TypeScript_Path, TypeScript_Text.as_str()),
		],
	);

	assert_eq!(
		Hosted::Certificate::Parse(&Certificate_Text)
			.expect("parse certificate"),
		First.Certificate
	);

	assert!(
		Hosted::Certificate::Verify(&First.Certificate).is_empty(),
		"{:?}",
		Hosted::Certificate::Verify(&First.Certificate)
	);

	let Store_Root = Root.join("cache");

	assert_eq!(
		Machine::With_Store({
			let Eliminated: Arc<dyn Hosted::Derivation::Store> =
				Arc::new(FileStore::New(&Store_Root));

			Eliminated
		})
		.Derive::<Domain>(&Input)
		.expect("stored derive")
		.Cache,
		Cache::Computed
	);

	let Replayed = Machine::With_Store({
		let Eliminated: Arc<dyn Hosted::Derivation::Store> =
			Arc::new(FileStore::New(&Store_Root));

		Eliminated
	})
	.Derive::<Domain>(&Input)
	.expect("replayed derive");

	assert_eq!(Replayed.Cache, Cache::Persistent);

	assert_eq!(Replayed.Value, First.Value);

	let Emission = Machine.Emit::<Domain>(&Input).expect("emit");

	assert_eq!(Emission.Emitted.len(), 3);

	assert!(Emission.Emitted.iter().all(|Each| Each.Changed));

	assert!(
		Machine
			.Emit::<Domain>(&Input)
			.expect("no-op emit")
			.Emitted
			.iter()
			.all(|Each| !Each.Changed)
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join(Render::Asset_Tables_Certificate_Path)
		)
		.expect("committed certificate"),
		Certificate_Text
	);

	assert!(
		Machine
			.Check::<Domain>(&Input)
			.expect("check")
			.iter()
			.all(|Each| !Each.Changed)
	);

	assert!(
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
			&First.Certificate,
			&Root
		)
		.is_empty(),
		"{:?}",
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
			&First.Certificate,
			&Root
		)
	);

	Gate::Check(&Root).expect("gate check after emit");

	let Absent = format!(
		"{}/theme-none/package.nls.json",
		Facts::Editor_Extensions_Path
	);

	assert_eq!(First.Value.Absent_Optional_Inputs, vec![Absent.clone()]);

	assert!(
		First.Value.Inputs.iter().all(|Row| Row.Kind == "File"),
		"{:?}",
		First.Value.Inputs
	);

	assert!(
		First.Certificate.Inputs.iter().all(|Row| Row.Kind == "File"),
		"{:?}",
		First.Certificate.Inputs
	);

	assert_eq!(
		First.Certificate.Metadata.get("AbsentOptionalInputs"),
		Some(&serde_json::json!([Absent.clone()]))
	);

	// The optional label table is still part of the fingerprint: when the
	// pinned editor ships it, the derivation key changes and the absence
	// marker disappears instead of the certificate silently staying current.
	std::fs::write(
		Root.join(Facts::Editor_Extensions_Path)
			.join("theme-none/package.nls.json"),
		"{\"unusedLabel\":\"Unused\"}",
	)
	.expect("write optional nls");

	let Appeared = Machine::New()
		.Derive::<Domain>(&Input)
		.expect("derive after optional appears");

	assert_ne!(First.Certificate.Key, Appeared.Certificate.Key);

	assert!(Appeared.Value.Absent_Optional_Inputs.is_empty());

	assert!(Appeared.Value.Inputs.iter().any(|Row| {
		Row.Path == Absent && Row.Kind == "File" && !Row.SHA256.is_empty()
	}));

	assert!(
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
			&Appeared.Certificate,
			&Root
		)
		.is_empty(),
		"{:?}",
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
			&Appeared.Certificate,
			&Root
		)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Validate_Hooks_Refuse_Empty_And_Unknown_Theme_Kind() {
	let Computed = Output();

	assert!(::AssetTables::Model::Validate_Output(&Computed).is_ok());

	let mut Wrong = Computed.clone();

	Wrong.Counts.Themes += 1;

	assert!(::AssetTables::Model::Validate_Output(&Wrong).is_err());

	let mut Bad = Computed.clone();

	let Theme = Bad
		.Themes
		.first_mut()
		.expect("fixture must produce at least one theme row");

	Theme.Kind = String::from("bogus");

	assert!(::AssetTables::Model::Validate_Theme_Row(Theme).is_err());

	Theme.Kind = String::from("theme");

	Theme.ID = String::new();

	assert!(::AssetTables::Model::Validate_Theme_Row(Theme).is_err());

	let mut Bad = Computed.clone();

	Bad.Findings.push(::AssetTables::Model::Finding {
		Severity: String::from("Error"),

		Code: String::new(),

		Message: String::from("message"),

		Subject: None,
	});

	assert!(
		::AssetTables::Model::Validate_Finding(Bad.Findings.last().unwrap())
			.is_err()
	);
}
