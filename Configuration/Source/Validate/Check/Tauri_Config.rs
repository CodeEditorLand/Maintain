//! # Validate::Check::Tauri_Config: Tauri config, feature and plugin wiring
//!
//! ## Contract
//!
//! - Read-only static validation for the parts of the Tauri stack NOT covered
//!   by the Tauri tooling checks (ACL/permissions/capabilities/CSP/
//!   command-registry/MIME):
//!   1. `Element/Mountain/tauri.conf*.json` parse; icons, license, entitlements
//!      and external binaries exist; build features are declared; the
//!      production frontendDist is reported when not built yet.
//!   2. Feature wiring: every `tauri` feature enabled in
//!      `Element/Mountain/Cargo.toml` exists in the vendored tauri manifest;
//!      `default-features = false` (explicit on the member or inherited from
//!      `[workspace.dependencies] tauri`); `custom-protocol`, `wry`,
//!      `tray-icon`, `image-png`, `common-controls-v6` stay enabled;
//!      release-DCE candidates (`devtools`, `rustls-tls`, `dynamic-acl`, …) are
//!      reported as warnings; every `tauri/<feature>` reference resolves.
//!   3. Plugin wiring: every `tauri-plugin-*` crate referenced in Mountain
//!      source is declared; every declared plugin is referenced (warning).
//!   4. Root `[patch.crates-io]` tauri paths exist.
//! - `MUST` read manifests with the `toml` crate, the three Tauri configs
//!   through the shared `ToolsCore::TauriConfig::Configs::Read` read model (the
//!   same parser `Tools::TauriSurface`, `ToolsCore::BuildConfig` and
//!   `ToolsCore::TauriGlobalAPI` use), and plugin references through `syn`
//!   (mechanism: `Parse::TOML::TOML::Fn`, `ToolsCore::TauriConfig`,
//!   `Parse::Rust::Tauri::Extract_Tauri_Plugins::Fn`).
//! - `MUST NOT` write; default mode fails on hard errors and reports tracked
//!   DCE debt as warnings (`--Strict` makes warnings fail).
//!
//! ## Limits
//!
//! - Deliberately does not repeat ACL/CSP/MIME/command-ACL checks owned by the
//!   Tauri surface tooling.
//! - A Mountain Rust source file that `syn` cannot parse is skipped for plugin
//!   discovery; the manifest checks still run.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{
	Options,
	Parse,
	Report,
	Repository::{
		Exists,
		Is_Directory,
		Is_File,
		List_Directory,
		Read_Text,
		Resolve,
		Walk,
		Walk_Options,
	},
};

/// Features that must remain enabled in every Mountain build.
const Required_Tauri_Features: &[&str] =
	&["common-controls-v6", "custom-protocol", "image-png", "tray-icon", "wry"];

/// Features that pull unused runtime weight into product builds.
const Forbidden_In_Product: &[&str] = &[
	"config-json5",
	"config-toml",
	"devtools",
	"dynamic-acl",
	"isolation",
	"protocol-asset",
	"rustls-tls",
];

fn Read_TOML(
	Report: &mut Report::Report,

	Label: &str,

	Path: &std::path::Path,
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

	match Parse::TOML::TOML::Fn(&Text, Label) {
		Ok(Value) => Some(Value),

		Err(Error) => {
			Report.Error(&format!("parse {Label}"), &Error);

			None
		},
	}
}

/// Run the Tauri configuration checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("tauri-config");

	let Mountain = Root.join("Element/Mountain");

	let Tauri_Crate =
		Root.join("Dependency/Tauri/Dependency/Tauri/crates/tauri");

	// ---- 1. Mountain manifest and vendored Tauri features ----------------

	let Mountain_Manifest = Read_TOML(
		&mut Report,
		"Element/Mountain/Cargo.toml",
		&Mountain.join("Cargo.toml"),
	);

	let Mountain_Features = match &Mountain_Manifest {
		Some(Manifest) => Parse::TOML::Feature_Table::Fn(Manifest),

		None => BBTreeMap::new(),
	};

	let Dependencies = Mountain_Manifest
		.as_ref()
		.and_then(|Manifest| Manifest.get("dependencies"))
		.and_then(toml::Value::as_table);

	let Tauri_Dep = Dependencies
		.and_then(|Each| Each.get("tauri"))
		.and_then(toml::Value::as_table);

	let Enabled_Tauri_Features: Vec<String> = Tauri_Dep
		.and_then(|Each| Each.get("features"))
		.and_then(toml::Value::as_array)
		.map(|Array| {
			Array
				.iter()
				.filter_map(toml::Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	let Vendored_Manifest = Read_TOML(
		&mut Report,
		"Dependency/Tauri/.../crates/tauri/Cargo.toml",
		&Tauri_Crate.join("Cargo.toml"),
	);

	let Vendored_Features = match &Vendored_Manifest {
		Some(Manifest) => Parse::TOML::Feature_Table::Fn(Manifest),

		None => BBTreeMap::new(),
	};

	if !Vendored_Features.is_empty() {
		let Unknown: Vec<String> = Enabled_Tauri_Features
			.iter()
			.filter(|Feature| !Vendored_Features.contains_key(Feature.as_str()))
			.cloned()
			.collect();

		let Unknown_Detail = match Unknown.is_empty() {
			true => String::new(),

			false => format!("unknown: {}", Unknown.join(", ")),
		};

		Report.Check(
			"every tauri feature enabled in Element/Mountain/Cargo.toml exists in vendored tauri",

			Unknown.is_empty(),

			&Unknown_Detail,
		);

		let Missing_Required: Vec<&str> = Required_Tauri_Features
			.iter()
			.copied()
			.filter(|Feature| {
				!Enabled_Tauri_Features.iter().any(|Each| Each == Feature)
			})
			.collect();

		Report.Check(
			"required Tauri features stay enabled (custom-protocol, wry, tray-icon, image-png, common-controls-v6)",

			Missing_Required.is_empty(),

			match Missing_Required.is_empty() {
				true => String::new(),

				false => format!("missing: {}", Missing_Required.join(", ")),
			}
			.as_str(),
		);

		let Forbidden: Vec<&String> = Enabled_Tauri_Features
			.iter()
			.filter(|Feature| Forbidden_In_Product.contains(&Feature.as_str()))
			.collect();

		if Forbidden.is_empty() {
			Report.Pass(
				"no release-DCE-forbidden tauri features are enabled",
				"",
			);
		} else {
			for Feature in Forbidden {
				Report.Warn(
					"tauri feature DCE",

					&format!(
						"'{Feature}' is enabled on Mountain's tauri dependency; product builds should not carry it (tauri-dce-integration owns removal)"
					),
				);
			}
		}

		// `tauri/<feature>` references in Mountain's own feature table.
		for (Feature_Name, Items) in &Mountain_Features {
			for Item in Items {
				let Some(Target) = Item.strip_prefix("tauri/") else {
					continue;
				};

				if !Vendored_Features.contains_key(Target) {
					Report.Error(
						"Mountain feature references unknown tauri feature",
						&format!("{Feature_Name} -> {Item}"),
					);
				}
			}
		}
	} else {
		Report.Warn(
			"vendored tauri manifest",
			&format!(
				"{} missing or has no [features]; feature checks skipped",
				Tauri_Crate.join("Cargo.toml").display()
			),
		);
	}

	// Plugin crates: declared vs used in Mountain source.
	let Declared_Plugins: Vec<String> = Dependencies
		.map(|Each| {
			Each.keys()
				.filter(|Key| Key.starts_with("tauri-plugin-"))
				.cloned()
				.collect()
		})
		.unwrap_or_default();

	let mut Used_Plugins: BBTreeSet<String> = BBTreeSet::new();

	let Walk_Options = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories: Hosted::Scan::Policies::Policy::Generated_Source.Skip_Directories(),

		Ignore_File: None,

		Max_Bytes: None,
	};

	// Each Mountain Rust source is parsed independently; extract plugins
	// concurrently on the shared Maintain pool and fold into the set below.
	let Rust_Files: Vec<std::path::PathBuf> =
		Walk(&Mountain.join("Configuration/Source"), &Walk_Options)
			.into_iter()
			.filter(|File| {
				!::Boundary::Test_Path::Fn(
					&::Hosted::Path::Relative_Or::Fn(&Root, File),
				)
			})
			.collect();

	let Plugins_By_File: Vec<Vec<String>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Rust_Files, |File| {
			let Plugins: Vec<String> = match Read_Text(File) {
				Ok(Text) => {
					match Parse::Rust::Tauri::Extract_Tauri_Plugins::Fn(&Text) {
						Ok(Plugins) => Plugins.into_iter().collect(),

						Err(_) => Vec::new(),
					}
				},

				Err(_) => Vec::new(),
			};

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Plugins)
		})
		.unwrap_or_else(|_| {
			Rust_Files
				.iter()
				.map(|File| {
					match Read_Text(File) {
						Ok(Text) => {
							match Parse::Rust::Tauri::Extract_Tauri_Plugins::Fn(&Text) {
								Ok(Plugins) => {
									Plugins.into_iter().collect::<Vec<String>>()
								},

								Err(_) => Vec::new(),
							}
						},

						Err(_) => Vec::new(),
					}
				})
				.collect()
		});

	for Plugins in Plugins_By_File {
		Used_Plugins.extend(Plugins);
	}

	for Plugin in &Used_Plugins {
		if !Declared_Plugins.contains(Plugin) {
			Report.Error(
				"plugin used in Mountain source is not declared",

				&format!(
					"{Plugin} is referenced via tauri_plugin_*:: but absent from [dependencies]"
				),
			);
		}
	}

	for Plugin in &Declared_Plugins {
		if !Used_Plugins.contains(Plugin) {
			Report.Warn(
				"declared tauri-plugin crate is not referenced in Mountain source",
				Plugin,
			);
		}
	}

	let Used_List =
		Used_Plugins.iter().cloned().collect::<Vec<String>>().join(", ");

	let mut Declared_Sorted = Declared_Plugins.clone();

	Declared_Sorted.sort();

	Report.Check(
		"every used tauri-plugin crate is declared in Element/Mountain/Cargo.toml",
		Used_Plugins.iter().all(|Plugin| Declared_Plugins.contains(Plugin)),
		&format!(
			"used=[{Used_List}] declared=[{}]",
			Declared_Sorted.join(", ")
		),
	);

	// Root [patch.crates-io] tauri paths exist.
	let Root_Cargo =
		Read_TOML(&mut Report, "Cargo.toml", &Root.join("Cargo.toml"));

	// A workspace-injected dependency inherits `default-features` from
	// `[workspace.dependencies]`; only an explicit member value overrides it.
	let Workspace_Default_Features = Root_Cargo
		.as_ref()
		.and_then(|Manifest| Manifest.get("workspace"))
		.and_then(|Workspace| Workspace.get("dependencies"))
		.and_then(|Each| Each.get("tauri"))
		.and_then(toml::Value::as_table)
		.and_then(|Each| Each.get("default-features"))
		.and_then(toml::Value::as_bool);

	let Tauri_Uses_Workspace = Tauri_Dep
		.and_then(|Each| Each.get("workspace"))
		.and_then(toml::Value::as_bool)
		.unwrap_or(false);

	let Explicit_Default_Features = Tauri_Dep
		.and_then(|Each| Each.get("default-features"))
		.and_then(toml::Value::as_bool);

	let Default_Features = match Explicit_Default_Features {
		Some(Value) => Some(Value),

		None if Tauri_Uses_Workspace => Workspace_Default_Features,

		None => None,
	};

	let Inherited = Tauri_Uses_Workspace && Explicit_Default_Features.is_none();

	Report.Check(
		"Mountain's tauri dependency disables default features (keeps dynamic-acl out)",

		Default_Features == Some(false),

		&format!(
			"default-features={}{}",

			match Default_Features {
				Some(Value) => Value.to_string(),

				None => String::from("undefined"),
			},

			match Inherited {
				true => " (inherited from workspace.dependencies.tauri)",

				false => "",
			}
		),
	);

	let mut Patch_Checked: usize = 0;

	if let Some(Patches) = Root_Cargo
		.as_ref()
		.and_then(|Manifest| Manifest.get("patch"))
		.and_then(|Patch| Patch.get("crates-io"))
		.and_then(toml::Value::as_table)
	{
		for (Crate, Spec) in Patches {
			if !Crate.starts_with("tauri") {
				continue;
			}

			if let Some(Path) = Spec.get("path").and_then(toml::Value::as_str) {
				Patch_Checked += 1;

				if !Exists(&Root.join(Path)) {
					Report.Error(
						"root Cargo.toml [patch.crates-io] tauri path exists",
						&format!("{Crate} -> {Path}"),
					);
				}
			}
		}
	}

	Report.Info(
		"root tauri patches",
		&format!("{Patch_Checked} vendored tauri patch path(s) checked"),
	);

	// ---- 2. Tauri configs and assets --------------------------------------

	let Full_Configs: &[&str] = &["tauri.conf.json", "tauri.conf.prod.json"];

	let Config_Files: &[&str] = &[
		"tauri.conf.json",
		"tauri.conf.prod.json",
		"tauri.microsoftstore.conf.json",
	];

	// One shared read model for the three Tauri configs
	// (`ToolsCore::TauriConfig::Configs`), the same parser
	// `Tools::TauriSurface`, `BuildConfig` and `TauriGlobalAPI` read. It reads
	// each config once and records existing-invalid-JSON errors in `Errors`;
	// a missing file is `None` without an error.
	let Shared_Configs = ::ToolsCore::TauriConfig::Configs::Read(&Root);

	for File in Config_Files {
		let Config_Option = match *File {
			"tauri.conf.json" => Shared_Configs.Base.as_ref(),

			"tauri.conf.prod.json" => Shared_Configs.Prod.as_ref(),

			"tauri.microsoftstore.conf.json" => Shared_Configs.Store.as_ref(),

			_ => None,
		};

		let Some(Config) = Config_Option else {
			if let Some(Error) =
				Shared_Configs.Errors.iter().find(|Each| Each.contains(File))
			{
				Report.Error(&format!("parse {File}"), Error);
			} else {
				Report.Error(&format!("read {File}"), "missing");
			}

			continue;
		};

		Report.Pass(&format!("parse {File}"), "");

		if Full_Configs.contains(File) {
			let Missing: Vec<&str> = [
				"app",
				"build",
				"bundle",
				"identifier",
				"productName",
				"version",
			]
			.iter()
			.copied()
			.filter(|Key| {
				match Config.get(*Key) {
					None | Some(serde_json::Value::Null) => true,

					Some(serde_json::Value::String(Text)) => Text.is_empty(),

					_ => false,
				}
			})
			.collect();

			Report.Check(
				&format!("{File} carries the full Tauri config shape"),
				Missing.is_empty(),
				match Missing.is_empty() {
					true => String::new(),

					false => format!("missing: {}", Missing.join(", ")),
				}
				.as_str(),
			);
		}

		let Bundle = Config.get("bundle");

		let Icons: Vec<&str> = Bundle
			.and_then(|Each| Each.get("icon"))
			.and_then(serde_json::Value::as_array)
			.map(|Array| {
				Array.iter().filter_map(serde_json::Value::as_str).collect()
			})
			.unwrap_or_default();

		for Icon in Icons {
			Report.Check(
				&format!("{File} icon Element/Mountain/{Icon} exists"),
				Is_File(&Mountain.join(Icon)),
				"",
			);
		}

		let External_Bins: Vec<&str> = Bundle
			.and_then(|Each| Each.get("externalBin"))
			.and_then(serde_json::Value::as_array)
			.map(|Array| {
				Array.iter().filter_map(serde_json::Value::as_str).collect()
			})
			.unwrap_or_default();

		for Entry in External_Bins {
			let Full = Mountain.join(Entry);

			let Directory = Full
				.parent()
				.map(std::path::Path::to_path_buf)
				.unwrap_or_default();

			let Base = Entry.rsplit('/').next().unwrap_or(Entry);

			let Siblings: Vec<String> = List_Directory(&Directory)
				.into_iter()
				.map(|(Name, ..)| Name)
				.collect();

			let Present = Siblings.iter().any(|Each| {
				Each == Base
					|| *Each == format!("{Base}.exe")
					|| Each.starts_with(&format!("{Base}-"))
			});

			Report.Check(
				&format!("{File} externalBin '{Entry}' has a staged binary"),
				Present,
				match Present {
					true => String::new(),

					false => {
						format!(
							"no {Base}, {Base}.exe or {Base}-* in {}",
							Directory.display()
						)
					},
				}
				.as_str(),
			);
		}

		if let Some(License) = Bundle
			.and_then(|Each| Each.get("licenseFile"))
			.and_then(serde_json::Value::as_str)
			.filter(|Each| !Each.is_empty())
		{
			Report.Check(
				&format!("{File} licenseFile '{License}' exists"),
				Is_File(&Mountain.join(License)),
				"",
			);
		}

		if let Some(Entitlements) = Bundle
			.and_then(|Each| Each.get("macOS"))
			.and_then(|Each| Each.get("entitlements"))
			.and_then(serde_json::Value::as_str)
			.filter(|Each| !Each.is_empty())
		{
			Report.Check(
				&format!("{File} macOS entitlements '{Entitlements}' exists"),
				Is_File(&Resolve(&Mountain, Entitlements)),
				"",
			);
		}

		if let Some(Frontend_Dist) = Config
			.get("build")
			.and_then(|Each| Each.get("frontendDist"))
			.and_then(serde_json::Value::as_str)
			.filter(|Each| !Each.is_empty())
		{
			let Target = Resolve(&Mountain, Frontend_Dist);

			if Is_Directory(&Target) {
				Report.Pass(
					&format!("{File} frontendDist exists ({Frontend_Dist})"),
					"",
				);
			} else {
				Report.Warn(
					&format!("{File} frontendDist"),
					&format!(
						"{Frontend_Dist} ({}) is not built yet",
						Target.display()
					),
				);
			}
		}

		for Feature in {
			let Eliminated: Vec<&str> = Config
				.get("build")
				.and_then(|Each| Each.get("features"))
				.and_then(serde_json::Value::as_array)
				.map(|Array| {
					Array.iter().filter_map(serde_json::Value::as_str).collect()
				})
				.unwrap_or_default();

			Eliminated
		} {
			Report.Check(
				&format!(
					"{File} build.features '{Feature}' is declared in Mountain Cargo.toml"
				),
				Mountain_Features.contains_key(Feature),
				"",
			);
		}
	}

	Report
}
