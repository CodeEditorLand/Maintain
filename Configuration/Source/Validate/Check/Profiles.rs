//! # Validate::Check::Profiles: generated profile family consistency
//!
//! ## Contract
//!
//! - Cross-checks the authored `.config/land/profiles.toml` pairs against every
//!   generated artifact derived from them:
//!   - `.config/land/generated/profiles/<name>.toml` (`[build].profile`,
//!     `[env]`)
//!   - `.config/land/generated/pairings.toml`
//!   - `.config/land/generated/aliases.toml` (`land-<name>` /
//!     `land-check-<name>`)
//!   - `.config/land/generated/Profile_Descriptors.rs`
//!   - `Element/Common/Configuration/Source/Domain/Route/Presets.rs` (23
//!     presets)
//!   - `Element/Maintain/Configuration/Source/Icon/Variant.rs` (icon keys/art)
//! - This is the external, read-only counterpart to Maintain's
//!   `Gate::Check::Surface::Profile_Matrix_Check` and
//!   `Template::Profiles::Validate` (which check buildability from the Rust
//!   side); it catches drift between the generated artifacts without a build.
//! - `MUST` read TOML with the `toml` crate and the generated Rust tables with
//!   `syn` (mechanism: `Parse::TOML`, `Parse::Extract_Descriptor_Entries`,
//!   `Parse::Extract_Preset_Rows`, `Parse::Extract_Icon_Keys`).
//! - `MUST` collect every per-profile disagreement before failing (first 80
//!   findings individually, then a count) and never stop at the first.
//! - `MUST NOT` write or regenerate; the generator owns `Template::Profiles`.
//!
//! ## Limits
//!
//! - Counts (48 source pairs → 96 profiles, 23 presets, 7 icon keys) are
//!   derived from the sources, not hardcoded; only the required icon key set
//!   and the 23-preset expectation are policy literals.
//! - Generated-header checks use the first line only.
//! - Reuse: the feature matrix could be read from the shared Deriver's typed
//!   profile/feature derivation once its API is available; today this reads the
//!   generated pairings/descriptors directly.

use crate::Validate::{
	Options,
	Parse,
	Report,
	Repository::{Diff_Sets, Is_Directory, Is_File, List_Directory, Read_Text},
};

fn Show<'a>(Value:Option<&'a str>) -> &'a str { Value.unwrap_or("undefined") }

fn Show_Bool(Value:Option<bool>) -> String {

	match Value {
		Some(Value) => Value.to_string(),

		None => String::from("undefined"),
	}
}

fn TStr<'a>(Value:Option<&'a toml::Value>) -> Option<&'a str> {

	Value.and_then(toml::Value::as_str)
}

fn Read_TOML(
	Report:&mut Report::Report,

	Label:&str,

	Path:&std::path::Path,
) -> Option<toml::Value> {

	if !Is_File(Path) {
		Report.Error(
			&format!("read {Label}"),

			&format!("{} is missing", Path.display()),
		);

		return None;
	}

	let Text = match Read_Text(Path) {
		Ok(Text) => Text,

		Err(Error) => {
			Report.Error(&format!("parse {Label}"), &Error);

			return None;
		},
	};

	match Parse::TOML(&Text, Label) {
		Ok(Value) => Some(Value),

		Err(Error) => {
			Report.Error(&format!("parse {Label}"), &Error);

			None
		},
	}
}

fn Read_Source(
	Report:&mut Report::Report,

	Label:&str,

	Path:&std::path::Path,
) -> Option<String> {

	if !Is_File(Path) {
		Report.Error(
			&format!("read {Label}"),

			&format!("{} is missing", Path.display()),
		);

		return None;
	}

	match Read_Text(Path) {
		Ok(Text) => Some(Text),

		Err(Error) => {
			Report.Error(&format!("read {Label}"), &Error);

			None
		},
	}
}

/// Derive the icon variant key from a profile environment.
///
/// Delegates to the one runtime resolver `Icon::Variant::Of_Environment` so
/// this validator cannot drift from the icon selection a build performs. The
/// second argument is kept for callers that already carry the declared icon
/// key set; `Of_Environment::From_Key` is the same membership test.
pub fn Derive_Icon(
	Environment:&toml::value::Table,

	_Keys:&std::collections::BTreeSet<String>,
) -> String {

	let mut Shared:std::collections::HashMap<String, String> =
		std::collections::HashMap::new();

	for Key in ["IconVariant", "CargoFeatures", "LandPreset", "Variant", "Pack"]
	{
		if let Some(Value) = TStr(Environment.get(Key)) {
			let _ = Shared.insert(Key.to_string(), Value.to_string());
		}
	}

	crate::Icon::Variant::Enum::Of_Environment(&Shared).Key().to_string()
}

/// Run the profile consistency checks; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("profiles");

	let Generated = Root.join(Common::Profile::Layout::Build::GeneratedDirectory::Const);

	let Source = Read_TOML(
		&mut Report,

		".config/land/profiles.toml",

		&Root.join(".config/land/profiles.toml"),
	);

	let Pairings = Read_TOML(
		&mut Report,

		"generated/pairings.toml",

		&Generated.join("pairings.toml"),
	);

	let Aliases = Read_TOML(
		&mut Report,

		"generated/aliases.toml",

		&Generated.join("aliases.toml"),
	);

	let Descriptor_Source = Read_Source(
		&mut Report,

		"generated/Profile_Descriptors.rs",

		&Generated.join("Profile_Descriptors.rs"),
	);

	let Preset_Source = Read_Source(
		&mut Report,

		"Route/Table/Presets.rs",

		&Root.join(
			"Element/Common/Configuration/Source/Domain/Route/Presets.rs",
		),
	);

	let Variant_Source = Read_Source(
		&mut Report,

		"Icon/Variant.rs",

		&Root.join("Element/Maintain/Configuration/Source/Icon/Variant.rs"),
	);

	let Root_Cargo =
		Read_TOML(&mut Report, "Cargo.toml", &Root.join("Cargo.toml"));

	let Rest_Cargo = Read_TOML(
		&mut Report,

		"Element/Rest/Cargo.toml",

		&Root.join("Element/Rest/Cargo.toml"),
	);

	let Empty_Table = toml::value::Table::new();

	let Pairs:&toml::value::Table = Source
		.as_ref()
		.and_then(|Each| Each.get("pair"))
		.and_then(toml::Value::as_table)
		.unwrap_or(&Empty_Table);

	let Pair_Names:Vec<String> = {
		let mut Names:Vec<String> = Pairs.keys().cloned().collect();

		Names.sort();

		Names
	};

	let Expected:Vec<String> = {
		let mut Names:Vec<String> = Pair_Names
			.iter()
			.flat_map(|Each| [Each.clone(), format!("{Each}-reactor")])
			.collect();

		Names.sort();

		Names
	};

	let Profiles_Directory = Generated.join("profiles");

	let mut Profile_Files:Vec<String> = Vec::new();

	if !Is_Directory(&Profiles_Directory) {
		Report.Error(
			"list generated profiles",

			&format!("{}: not a directory", Profiles_Directory.display()),
		);
	} else {
		Profile_Files = List_Directory(&Profiles_Directory)
			.into_iter()
			.filter(|(Name, _, Is_File_Entry)| {
				*Is_File_Entry && Name.ends_with(".toml")
			})
			.map(|(Name, ..)| Name)
			.collect();
	}

	let Profile_Names:Vec<String> = Profile_Files
		.iter()
		.map(|Each| Each.trim_end_matches(".toml").to_string())
		.collect();

	let mut Profile_Texts:std::collections::BTreeMap<
		String,

		(toml::Value, String),

	> = std::collections::BTreeMap::new();

	for File in &Profile_Files {
		let Name = File.trim_end_matches(".toml").to_string();

		let Text = match Read_Text(&Profiles_Directory.join(File)) {
			Ok(Text) => Text,

			Err(Error) => {
				Report.Error(&format!("read profiles/{File}"), &Error);

				continue;
			},
		};

		match Parse::TOML(&Text, &format!("profiles/{File}")) {
			Ok(Parsed) => {
				Profile_Texts.insert(Name, (Parsed, Text));
			},

			Err(Error) => {
				Report.Error(&format!("parse profiles/{File}"), &Error)
			},
		}
	}

	let Pairing_Rows = Pairings
		.as_ref()
		.and_then(|Each| Each.get("pair"))
		.and_then(toml::Value::as_table);

	let Alias_Rows = Aliases
		.as_ref()
		.and_then(|Each| Each.get("alias"))
		.and_then(toml::Value::as_table);

	// ---- 1. Coverage: exactly the base + -reactor names exist everywhere ----

	let Profile_Diff = Diff_Sets(&Expected, &Profile_Names);

	Report.Check(
		"profiles directory has exactly one file per source pair (base + -reactor)",

		Profile_Diff.Missing.is_empty() && Profile_Diff.Extra.is_empty(),

		&format!(
			"missing=[{}] extra=[{}]",

			Profile_Diff.Missing.join(", "),

			Profile_Diff.Extra.join(", ")
		),
	);

	let Pairing_Keys:Vec<String> = Pairing_Rows
		.map(|Each| Each.keys().cloned().collect())
		.unwrap_or_default();

	let Pairing_Diff = Diff_Sets(&Expected, &Pairing_Keys);

	Report.Check(
		"pairings.toml has exactly one [pair] per generated profile",

		Pairing_Diff.Missing.is_empty() && Pairing_Diff.Extra.is_empty(),

		&format!(
			"missing=[{}] extra=[{}]",

			Pairing_Diff.Missing.join(", "),

			Pairing_Diff.Extra.join(", ")
		),
	);

	let Expected_Aliases:Vec<String> = Expected
		.iter()
		.flat_map(|Each| [format!("land-{Each}"), format!("land-check-{Each}")])
		.collect();

	let Alias_Keys:Vec<String> = Alias_Rows
		.map(|Each| Each.keys().cloned().collect())
		.unwrap_or_default();

	let Alias_Diff = Diff_Sets(&Expected_Aliases, &Alias_Keys);

	Report.Check(
		"aliases.toml has land-<name> build and land-check-<name> check for every profile",

		Alias_Diff.Missing.is_empty() && Alias_Diff.Extra.is_empty(),

		&format!(
			"missing=[{}] extra=[{}]",

			Alias_Diff.Missing.join(", "),

			Alias_Diff.Extra.join(", ")
		),
	);

	// ---- 2. Descriptors, presets, icons ----

	let Descriptors:Vec<Parse::Descriptor> = match &Descriptor_Source {
		Some(Source) => {
			match Parse::Extract_Descriptor_Entries(Source) {
				Ok(Entries) => Entries,

				Err(Error) => {
					Report.Error(
						"parse generated/Profile_Descriptors.rs",

						&Error,
					);

					Vec::new()
				},
			}
		},

		None => Vec::new(),
	};

	let mut Descriptor_Map:std::collections::BTreeMap<
		String,

		Parse::Descriptor,

	> = std::collections::BTreeMap::new();

	let mut Duplicate_Descriptors:Vec<String> = Vec::new();

	for Descriptor in Descriptors {
		if Descriptor_Map.contains_key(&Descriptor.Name) {
			Duplicate_Descriptors.push(Descriptor.Name.clone());
		}

		Descriptor_Map.insert(Descriptor.Name.clone(), Descriptor);
	}

	let Descriptor_Keys:Vec<String> = Descriptor_Map.keys().cloned().collect();

	let Descriptor_Diff = Diff_Sets(&Expected, &Descriptor_Keys);

	Report.Check(
		"Profile_Descriptors.rs has exactly one descriptor per generated profile",

		Descriptor_Diff.Missing.is_empty()
			&& Descriptor_Diff.Extra.is_empty()
			&& Duplicate_Descriptors.is_empty(),

		&format!(
			"missing=[{}] extra=[{}] duplicates=[{}]",

			Descriptor_Diff.Missing.join(", "),

			Descriptor_Diff.Extra.join(", "),

			Duplicate_Descriptors.join(", ")
		),
	);

	let Presets:std::collections::BTreeMap<String, Parse::Preset_Row> =
		match &Preset_Source {
			Some(Source) => {
				match Parse::Extract_Preset_Rows(Source) {
					Ok(Rows) => Rows,

					Err(Error) => {
						Report.Error("parse Route/Table/Presets.rs", &Error);

						std::collections::BTreeMap::new()
					},
				}
			},

			None => std::collections::BTreeMap::new(),
		};

	let Icon_Keys:std::collections::BTreeSet<String> = match &Variant_Source {
		Some(Source) => {
			match Parse::Extract_Icon_Keys(Source) {
				Ok(Keys) => Keys,

				Err(Error) => {
					Report.Error("parse Icon/Variant.rs", &Error);

					std::collections::BTreeSet::new()
				},
			}
		},

		None => std::collections::BTreeSet::new(),
	};

	let Cargo_Profiles:std::collections::BTreeSet<String> = Root_Cargo
		.as_ref()
		.and_then(|Each| Each.get("profile"))
		.and_then(toml::Value::as_table)
		.map(|Each| Each.keys().cloned().collect())
		.unwrap_or_default();

	let Rest_Features_Declared:std::collections::BTreeSet<String> = Rest_Cargo
		.as_ref()
		.and_then(|Each| Each.get("features"))
		.and_then(toml::Value::as_table)
		.map(|Each| Each.keys().cloned().collect())
		.unwrap_or_default();

	Report.Check(
		"Presets.rs exposes the 23 named route presets",

		Presets.len() == 23,

		&format!("found {}", Presets.len()),
	);

	Report.Check(
		"Icon/Variant.rs exposes the stable icon keys",

		[
			"bundled",

			"default",

			"embedded",

			"full",

			"nodefirst",

			"reactor",

			"rustonly",
		]
		.iter()
		.all(|Key| Icon_Keys.contains(*Key)),

		&format!(
			"found [{}]",

			Icon_Keys.iter().cloned().collect::<Vec<String>>().join(", ")
		),
	);

	// ---- 3. Per-profile agreement ----

	let mut Findings:Vec<String> = Vec::new();

	let mut Icon_Art:std::collections::BTreeMap<String, bool> =
		std::collections::BTreeMap::new();

	for Profile in &Expected {
		let Base = Profile.strip_suffix("-reactor").unwrap_or(Profile);

		let Reactor = Profile.ends_with("-reactor");

		let Source_Row = Pairs.get(Base);

		let Pair = Pairing_Rows.and_then(|Each| Each.get(Profile));

		let Entry = Profile_Texts.get(Profile);

		let Descriptor = Descriptor_Map.get(Profile);

		let mut Fail =
			|Message:String| Findings.push(format!("{Profile}: {Message}"));

		if Source_Row.is_none() {
			Fail(format!("no [pair.{Base}] in .config/land/profiles.toml"));
		}

		if Pair.is_none() {
			Fail(String::from("missing [pair] entry in pairings.toml"));
		}

		if Entry.is_none() {
			Fail(String::from("missing generated profile file"));
		}

		if Descriptor.is_none() {
			Fail(String::from("missing descriptor entry"));
		}

		let (Some(Pair), Some(Entry), Some(Descriptor)) =
			(Pair, Entry, Descriptor)

		else {
			continue;
		};

		let Empty_Env = toml::value::Table::new();

		let Env:&toml::value::Table = Entry
			.0
			.get("env")
			.and_then(toml::Value::as_table)
			.unwrap_or(&Empty_Env);

		let Build_Profile = Entry
			.0
			.get("build")
			.and_then(|Each| Each.get("profile"))
			.and_then(toml::Value::as_str);

		let Expected_Config =
			format!(".config/land/generated/profiles/{Profile}.toml");

		let Features:Vec<String> = TStr(Pair.get("features"))
			.map(Parse::Split_Csv)
			.unwrap_or_default();

		let Features_Joined = Features.join(",");

		// A Rest-kind (Browser/Node) profile builds Rest, not Mountain. Its
		// generated alias targets `-p Rest` with only the Rest-declared
		// features, and its Reactor variation selects RestReactorBuild.
		let Rest_Kind = Descriptor
			.Shell
			.as_deref()
			.is_some_and(|Shell| matches!(Shell, "Browser" | "Node"));

		let Rest_Reactor = Reactor && Rest_Kind;

		let Expected_Package = match Rest_Kind {
			true => "Rest",

			false => "Mountain",
		};

		let Expected_Alias_Features:Vec<String> = match Rest_Kind {
			true => {
				Features
					.iter()
					.filter(|Feature| {
						Feature.as_str() != "default"
							&& Rest_Features_Declared.contains(*Feature)
					})
					.cloned()
					.collect()
			},

			false => Features.clone(),
		};

		let Expected_Alias_Joined = Expected_Alias_Features.join(",");

		let Pair_Package = TStr(Pair.get("package"));

		if Pair_Package != Some(Expected_Package) {
			Fail(format!(
				"pairings package '{}' != '{Expected_Package}'",

				Show(Pair_Package)
			));
		}

		let Pair_Alias_Features =
			TStr(Pair.get("alias_features")).unwrap_or("");

		if Parse::Split_Csv(Pair_Alias_Features).join(",")

			!= Expected_Alias_Joined
		{
			Fail(format!(
				"pairings alias_features '{}' != derived '[{Expected_Alias_Joined}]'",

				Pair_Alias_Features
			));
		}

		let First_Line = Entry.1.lines().next().unwrap_or("");

		if !First_Line.contains("Generated by Maintain Template")

			|| !First_Line.to_lowercase().contains("do not edit")

		{
			Fail(format!(
				"profile file lacks the generated header marker: {First_Line}"
			));
		}

		let Pair_Cargo_Profile = TStr(Pair.get("cargo_profile"));

		let Source_Cargo_Profile =
			Source_Row.and_then(|Each| TStr(Each.get("cargo_profile")));

		// Cargo profile agreement across source, pairings, profile, descriptor.
		if Pair_Cargo_Profile != Source_Cargo_Profile {
			Fail(format!(
				"pairings cargo_profile '{}' != source '{}'",

				Show(Pair_Cargo_Profile),

				Show(Source_Cargo_Profile)
			));
		}

		if Build_Profile != Pair_Cargo_Profile {
			Fail(format!(
				"[build].profile '{}' != pairings cargo_profile '{}'",

				Show(Build_Profile),

				Show(Pair_Cargo_Profile)
			));
		}

		if Descriptor.Cargo_Profile.as_deref() != Pair_Cargo_Profile {
			Fail(format!(
				"descriptor Cargo_Profile '{}' != pairings '{}'",

				Show(Descriptor.Cargo_Profile.as_deref()),

				Show(Pair_Cargo_Profile)
			));
		}

		if !Pair_Cargo_Profile
			.map(|Each| Cargo_Profiles.contains(Each))
			.unwrap_or(false)

		{
			Fail(format!(
				"cargo profile '{}' is not declared in root Cargo.toml [profile.*]",

				Show(Pair_Cargo_Profile)
			));
		}

		// Pairing identity fields.
		let Pair_Config = TStr(Pair.get("config"));

		if Pair_Config != Some(Expected_Config.as_str()) {
			Fail(format!(
				"pairings config '{}' != '{Expected_Config}'",

				Show(Pair_Config)
			));
		}

		let Pair_Alias = TStr(Pair.get("alias"));

		let Expected_Alias = format!("land-{Profile}");

		if Pair_Alias != Some(Expected_Alias.as_str()) {
			Fail(format!(
				"pairings alias '{}' != '{Expected_Alias}'",

				Show(Pair_Alias)
			));
		}

		let Pair_Check_Alias = TStr(Pair.get("check_alias"));

		let Expected_Check_Alias = format!("land-check-{Profile}");

		if Pair_Check_Alias != Some(Expected_Check_Alias.as_str()) {
			Fail(format!(
				"pairings check_alias '{}' != '{Expected_Check_Alias}'",

				Show(Pair_Check_Alias)
			));
		}

		// Aliases: exact command shape and feature parity.
		let Build_Alias_Key = format!("land-{Profile}");

		let Check_Alias_Key = format!("land-check-{Profile}");

		let Build_Alias_Raw =
			Alias_Rows.and_then(|Each| TStr(Each.get(&Build_Alias_Key)));

		let Check_Alias_Raw =
			Alias_Rows.and_then(|Each| TStr(Each.get(&Check_Alias_Key)));

		match Build_Alias_Raw {
			None => Fail(format!("missing alias {Build_Alias_Key}")),

			Some(Raw) => {
				match Parse::Parse_Alias(Raw) {
					None => {
						Fail(format!(
							"malformed alias {Build_Alias_Key}: {Raw}"
						))
					},

					Some(Alias) => {
						if Alias.Verb != "build" {
							Fail(format!(
								"alias {Build_Alias_Key} verb '{}' != build",

								Alias.Verb
							));
						}

						if Alias.Config != Expected_Config {
							Fail(format!(
								"alias {Build_Alias_Key} config '{}' != '{Expected_Config}'",

								Alias.Config
							));
						}

						if Alias.Package != Expected_Package {
							Fail(format!(
								"alias {Build_Alias_Key} package '{}' != '{Expected_Package}'",

								Alias.Package
							));
						}

						if Alias.Features.join(",") != Expected_Alias_Joined {
							Fail(format!(
								"alias {Build_Alias_Key} features [{}] != derived [{Expected_Alias_Joined}]",

								Alias.Features.join(",")
							));
						}
					},
				}
			},
		}

		match Check_Alias_Raw {
			None => Fail(format!("missing alias {Check_Alias_Key}")),

			Some(Raw) => {
				match Parse::Parse_Alias(Raw) {
					None => {
						Fail(format!(
							"malformed alias {Check_Alias_Key}: {Raw}"
						))
					},

					Some(Alias) => {
						if Alias.Verb != "check" {
							Fail(format!(
								"alias {Check_Alias_Key} verb '{}' != check",

								Alias.Verb
							));
						}

						if Alias.Config != Expected_Config {
							Fail(format!(
								"alias {Check_Alias_Key} config '{}' != '{Expected_Config}'",

								Alias.Config
							));
						}

						if Alias.Package != Expected_Package {
							Fail(format!(
								"alias {Check_Alias_Key} package '{}' != '{Expected_Package}'",

								Alias.Package
							));
						}

						if Alias.Features.join(",") != Expected_Alias_Joined {
							Fail(format!(
								"alias {Check_Alias_Key} features [{}] != derived [{Expected_Alias_Joined}]",

								Alias.Features.join(",")
							));
						}
					},
				}
			},
		}

		// Pairings vs generated [env] and descriptor.
		let Pair_Preset = TStr(Pair.get("preset"));

		let Env_Land_Preset = TStr(Env.get("LandPreset"));

		if Pair_Preset != Env_Land_Preset {
			Fail(format!(
				"pairings preset '{}' != env LandPreset '{}'",

				Show(Pair_Preset),

				Show(Env_Land_Preset)
			));
		}

		let Pair_Variant = TStr(Pair.get("variant"));

		let Env_Variant = TStr(Env.get("Variant"));

		if Pair_Variant != Env_Variant {
			Fail(format!(
				"pairings variant '{}' != env Variant '{}'",

				Show(Pair_Variant),

				Show(Env_Variant)
			));
		}

		if Descriptor.Preset.as_deref() != Pair_Preset {
			Fail(format!(
				"descriptor Preset '{}' != pairings '{}'",

				Show(Descriptor.Preset.as_deref()),

				Show(Pair_Preset)
			));
		}

		if Descriptor.Variant.as_deref() != Pair_Variant {
			Fail(format!(
				"descriptor Variant '{}' != pairings '{}'",

				Show(Descriptor.Variant.as_deref()),

				Show(Pair_Variant)
			));
		}

		// Descriptor fields sourced from the generated environment.
		let Env_Fields:&[(&str, Option<&str>, Option<&str>)] = &[
			(
				"LandRoute",

				Descriptor.LandRoute.as_deref(),

				TStr(Env.get("LandRoute")),
			),

			("Pack", Descriptor.Pack.as_deref(), TStr(Env.get("Pack"))),

			(
				"Product",

				Descriptor.Product.as_deref(),

				TStr(Env.get("Product")),
			),

			(
				"Flavor",

				Descriptor.Flavor.as_deref(),

				TStr(Env.get("ProductFlavor")),
			),
		];

		for (Field, Descriptor_Value, Env_Value) in Env_Fields {
			if Descriptor_Value != Env_Value {
				Fail(format!(
					"descriptor {Field} '{}' != env '{}'",

					Show(*Descriptor_Value),

					Show(*Env_Value)
				));
			}
		}

		let Env_Boot = TStr(Env.get("Boot"));

		if Descriptor.Boot != Some(Env_Boot == Some("true")) {
			Fail(format!(
				"descriptor Boot {} != env Boot '{}'",

				Show_Bool(Descriptor.Boot),

				Show(Env_Boot)
			));
		}

		// Preset-derived descriptor fields.
		match Pair_Preset.and_then(|Each| Presets.get(Each)) {
			None => {
				Fail(format!(
					"preset '{}' is not in Presets.rs",

					Show(Pair_Preset)
				))
			},

			Some(Row) => {
				let Preset_Fields:&[(&str, Option<&str>, &str)] = &[
					("Shell", Descriptor.Shell.as_deref(), Row.Shell.as_str()),

					(
						"Workbench",

						Descriptor.Workbench.as_deref(),

						Row.Workbench.as_str(),
					),

					(
						"ExtensionHost",

						Descriptor.Extension_Host.as_deref(),

						Row.Extension_Host.as_str(),
					),

					(
						"Transport",

						Descriptor.Transport.as_deref(),

						Row.Transport.as_str(),
					),

					(
						"Preset_Compile",

						Descriptor.Preset_Compile.as_deref(),

						Row.Preset_Compile.as_str(),
					),
				];

				for (Field, Descriptor_Value, Preset_Value) in Preset_Fields {
					if *Descriptor_Value != Some(*Preset_Value) {
						Fail(format!(
							"descriptor {Field} '{}' != preset {} '{}'",

							Show(*Descriptor_Value),

							Show(Pair_Preset),

							Preset_Value
						));
					}
				}
			},
		}

		// Reactor identity and unified-core feature derivation.
		if Descriptor.Base.as_deref() != Some(Base) {
			Fail(format!(
				"descriptor Base '{}' != '{Base}'",

				Show(Descriptor.Base.as_deref())
			));
		}

		if Descriptor.Reactor != Some(Reactor) {
			Fail(format!(
				"descriptor Reactor {} != name suffix {Reactor}",

				Show_Bool(Descriptor.Reactor)
			));
		}

		let Core_Feature =
			crate::Build::Resolution::Route::Output::Features::Core_Feature;

		if Features.first().map(String::as_str) != Some(Core_Feature) {
			Fail(format!(
				"every profile's features must start with the unified core `{Core_Feature}`, found [{Features_Joined}]"
			));
		}

		if Reactor
			&& Features.get(1).map(String::as_str) != Some("ReactorBackend")

		{
			Fail(format!(
				"-reactor features must place ReactorBackend after {Core_Feature}, found [{Features_Joined}]"
			));
		}

		if !Reactor && Features.iter().any(|Each| Each == "ReactorBackend") {
			Fail(String::from("base profile must not enable ReactorBackend"));
		}

		if Descriptor.Features.join(",") != Features_Joined {
			Fail(format!(
				"descriptor Features [{}] != pairings [{Features_Joined}]",

				Descriptor.Features.join(",")
			));
		}

		let DevLog = Features.iter().any(|Each| Each == "DevLog");

		let Debug_REPL = Features.iter().any(|Each| Each == "DebugREPL");

		// Runtime-probe gate: every Mountain debug profile is driven through
		// the Rust DebugREPL control plane, so a Mountain debug profile that
		// omits the gate is rejected here (and at compile time by the
		// generated descriptor invariant). `DebugREPL` is Mountain-only:
		// Element/Rest/Cargo.toml declares no DebugREPL feature and Rest
		// compiles no DebugREPL code, so a Rest-kind (Browser/Node) debug
		// profile must not claim it. Release profiles never carry it.
		let Is_Debug_Profile =
			crate::Configuration::Profile::Kind::Is_Debug(Base);

		if Is_Debug_Profile && !Rest_Kind && !Debug_REPL {
			Fail(format!(
				"Mountain debug profile `{Profile}` must select DebugREPL so the REPL probes can drive it (found [{Features_Joined}])"
			));
		}

		if Is_Debug_Profile && Rest_Kind && Debug_REPL {
			Fail(format!(
				"Rest-kind debug profile `{Profile}` must not claim Mountain-only DebugREPL; Element/Rest/Cargo.toml does not declare it (found [{Features_Joined}])"
			));
		}

		if !Is_Debug_Profile && Debug_REPL {
			Fail(format!(
				"non-debug profile `{Profile}` must not select DebugREPL (found [{Features_Joined}])"
			));
		}

		if Debug_REPL && !DevLog {
			Fail(format!(
				"profile `{Profile}` selects DebugREPL without DevLog; Mountain debug profiles select both"
			));
		}

		let Has_Rest_Gate =
			Features.iter().any(|Each| Each == "RestReactorBuild");

		if Has_Rest_Gate && !Rest_Reactor {
			Fail(String::from(
				"only Rest-kind (Browser/Node) -reactor profiles may select RestReactorBuild",
			));
		}

		if Rest_Reactor && !Has_Rest_Gate {
			Fail(String::from(
				"Rest-kind -reactor profile must select RestReactorBuild",
			));
		}

		if Has_Rest_Gate && !Rest_Features_Declared.contains("RestReactorBuild")

		{
			Fail(String::from(
				"RestReactorBuild is not declared in Element/Rest/Cargo.toml [features]",
			));
		}

		// The generated `Route_Features` field is the runtime flavor adapter:
		// the route branches the preset activates, derived from its dimensions.
		let Expected_Route_Features:Vec<String> =
			match Descriptor.Preset.as_deref() {
				Some(Preset_Name) => {
					crate::Build::Resolution::Route::Output::Features::Fn(
						&Root,

						Some(Preset_Name),
					)
					.map(|Each| {
						Each.into_iter()
							.map(str::to_string)
							.collect::<Vec<String>>()
					})
					.unwrap_or_default()
				},

				None => Vec::new(),
			};

		if Descriptor.Route_Features != Expected_Route_Features {
			Fail(format!(
				"descriptor Route_Features [{}] != preset-active runtime branches [{}]",

				Descriptor.Route_Features.join(","),

				Expected_Route_Features.join(",")
			));
		}

		let mut Expected_Features:Vec<String> = vec![Core_Feature.to_string()];

		if Reactor {
			Expected_Features.push(String::from("ReactorBackend"));
		}

		if Rest_Reactor {
			Expected_Features.push(String::from("RestReactorBuild"));
		}

		if Is_Debug_Profile && !Rest_Kind {
			Expected_Features.push(String::from("DebugREPL"));
		}

		if DevLog {
			Expected_Features.push(String::from("DevLog"));
		}

		if Descriptor.DevLog != Some(DevLog) {
			Fail(format!(
				"descriptor DevLog {} != features DevLog {DevLog}",

				Show_Bool(Descriptor.DevLog)
			));
		}

		if Descriptor.Features.join(",") != Expected_Features.join(",") {
			Fail(format!(
				"descriptor Features [{}] != derived unified-core [{}]",

				Descriptor.Features.join(","),

				Expected_Features.join(",")
			));
		}

		// [env] publishing rules: only -reactor variations publish overrides.
		if Reactor {
			let Env_Cargo_Features = TStr(Env.get("CargoFeatures"));

			if Parse::Split_Csv(Env_Cargo_Features.unwrap_or("")).join(",")

				!= Features_Joined
			{
				Fail(format!(
					"env CargoFeatures '{}' != pairings features [{Features_Joined}]",

					Show(Env_Cargo_Features)
				));
			}

			if TStr(Env.get("IconVariant")) != Some("reactor") {
				Fail(format!(
					"-reactor env IconVariant '{}' != 'reactor'",

					Show(TStr(Env.get("IconVariant")))
				));
			}
		} else {
			if Env.contains_key("CargoFeatures") {
				Fail(String::from(
					"base profile must not publish env CargoFeatures",
				));
			}

			if Env.contains_key("IconVariant") {
				Fail(String::from(
					"base profile must not publish env IconVariant",
				));
			}
		}

		// Release detection in the build/export stages reads the descriptor's
		// Cargo_Profile first and falls back to NODE_ENV only for custom
		// profiles. A generated profile must therefore publish the NODE_ENV
		// that agrees with its descriptor, or a stage without the descriptor
		// would treat a release profile as development (or vice versa).
		let Expected_Node_Env = match Pair_Cargo_Profile {
			Some("release") => Some("production"),

			Some(_) => Some("development"),

			None => None,
		};

		if let Some(Expected_Env) = Expected_Node_Env {
			let Actual_Env = TStr(Env.get("NODE_ENV"));

			if Actual_Env != Some(Expected_Env) {
				Fail(format!(
					"env NODE_ENV '{}' != Cargo_Profile '{}' (expected '{Expected_Env}')",

					Show(Actual_Env),

					Show(Pair_Cargo_Profile)
				));
			}
		}

		// Icon variant identity and authored art.
		let Expected_Icon = Derive_Icon(Env, &Icon_Keys);

		if Descriptor.Icon.as_deref() != Some(Expected_Icon.as_str()) {
			Fail(format!(
				"descriptor Icon '{}' != derived '{Expected_Icon}'",

				Show(Descriptor.Icon.as_deref())
			));
		}

		if !Icon_Keys
			.contains(&Descriptor.Icon.as_deref().unwrap_or("").to_lowercase())

		{
			Fail(format!(
				"descriptor Icon '{}' is not a known icon variant key",

				Show(Descriptor.Icon.as_deref())
			));
		}

		let Art = match Descriptor.Icon.as_deref() {
			Some("reactor") => "app-icon-reactor.svg",

			_ => "app-icon.svg",
		};

		Icon_Art.insert(
			Art.to_string(),

			Is_File(&Root.join("Element/Mountain").join(Art)),
		);
	}

	// Generated headers of the table files.
	let Alias_Text = Aliases
		.as_ref()
		.and_then(|_| Read_Text(&Generated.join("aliases.toml")).ok())
		.unwrap_or_default();

	let Pairing_Text = Pairings
		.as_ref()
		.and_then(|_| Read_Text(&Generated.join("pairings.toml")).ok())
		.unwrap_or_default();

	for (Label, Text) in [
		("aliases.toml", Alias_Text),

		("pairings.toml", Pairing_Text),

		(
			"Profile_Descriptors.rs",

			Descriptor_Source.clone().unwrap_or_default(),
		),
	] {
		let First_Line = Text.lines().next().unwrap_or("");

		Report.Check(
			&format!("{Label} carries the generated header marker"),

			First_Line.contains("Generated by Maintain Template")
				&& First_Line.to_lowercase().contains("do not edit"),

			First_Line,
		);
	}

	for (Art, Present) in &Icon_Art {
		Report.Check(
			&format!("authored icon art Element/Mountain/{Art} exists"),

			*Present,
			"",
		);
	}

	Report.Info(
		"inventory",

		&format!(
			"{} source pairs -> {} profiles; {} presets; {} icon keys",

			Pair_Names.len(),

			Expected.len(),

			Presets.len(),

			Icon_Keys.len()
		),
	);

	if Findings.is_empty() {
		Report.Pass(
			"every generated profile agrees with its source pair, aliases, pairings, preset and descriptor",

			"",
		);
	} else {
		for Finding in Findings.iter().take(80) {
			Report.Error("profile consistency", Finding);
		}

		if Findings.len() > 80 {
			Report.Error(
				"profile consistency",

				&format!("… +{} more finding(s)", Findings.len() - 80),
			);
		}
	}

	// Reuse the one shared profile-invariant module owned by
	// `Build::Resolution::Profile_Descriptor::Invariants` (the same pure
	// predicates `Gate::Check::Surface::Profile_Matrix_Check` runs); no
	// duplicate invariant logic lives in this validator.
	let Invariant_Findings =
		crate::Build::Resolution::Profile_Descriptor::Invariants::Check_All(
			crate::Build::Resolution::Profile_Descriptor::All(),
		);

	if Invariant_Findings.is_empty() {
		Report.Pass(
			"shared profile invariants hold for every declared descriptor",

			&format!(
				"{} descriptor(s) checked",

				crate::Build::Resolution::Profile_Descriptor::All().len()
			),
		);
	} else {
		for Finding in &Invariant_Findings {
			Report.Error("profile invariants", Finding);
		}
	}

	Report
}
