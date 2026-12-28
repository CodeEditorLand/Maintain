//! # Dependency::Drift: compare the typed manifest with every pin target
//!
//! ## Contract
//!
//! - `Fn(Root) -> Summary`: validate `Manifest::Static()`, project every
//!   target with `Project::Fn`, and compare both directions:
//!   - every manifest crate pin must exist in `Cargo.toml` at the same
//!     version, and every versioned Cargo entry must be in the manifest;
//!   - the `packageManager` pnpm version and integrity, the `@tauri-apps/cli`
//!     version, `.nvmrc`, and the `Element/Rest/package.json` Node engine must
//!     agree with the manifest;
//!   - the pnpm `overrides`, `packageExtensions` and `lockfileVersion` must
//!     agree with the manifest, both directions;
//!   - the upstream `builtInExtensions` name, version and SHA-256 must agree
//!     with the manifest, both directions;
//!   - the upstream Editor version, Electron version and Electron MSBuild ID
//!     must agree with the manifest; the upstream Node.js and pnpm pins
//!     differing from Land's pins are `Warning`s;
//!   - each root gitlink's recorded commit, `.gitmodules` URL and branch must
//!     agree with the manifest; a checked-out submodule differing from its
//!     recorded gitlink is a `Warning`;
//!   - the recorded `Dependency -> Microsoft -> Dependency -> Editor` gitlink
//!     chain must resolve to `Upstream.VSCodeRevision`; a checked-out Editor
//!     differing from the manifest revision is a `Warning`.
//! - `Severity::Error` is a real pin drift; `Severity::Warning` is a
//!   checkout/upstream difference that needs an explicit re-pin decision;
//!   `Severity::Info` is reserved for non-failing notes.
//! - MUST NOT write anything.
//!
//! ## Limits
//!
//! - Gitlinks are read through `git`; when git or a submodule is unavailable
//!   the projection is an `Error` and the remaining targets are still checked.
//! - The manifest cannot rewrite the targets; it reports the exact mismatch.

use std::{collections::{BTreeMap, BTreeSet}, path::Path};

/// Severity of one drift finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
	/// A real pin mismatch that fails the validator.
	Error,

	/// A checked-out or upstream difference that needs an explicit decision.
	Warning,

	/// A non-failing note.
	Info,
}

/// One drift finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
	/// The severity.
	pub Severity:Severity,

	/// The short check name.
	pub Check:String,

	/// The concrete mismatch.
	pub Detail:String,
}

/// The drift summary: counts and findings.
#[derive(Debug, Clone, Default)]
pub struct Summary {
	/// Crate pins in the manifest.
	pub Crate_Pins:usize,

	/// Extension pins in the manifest.
	pub Extensions:usize,

	/// Root gitlink pins in the manifest.
	pub Gitlinks:usize,

	/// The findings in check order.
	pub Findings:Vec<Finding>,
}

fn Push(Findings:&mut Vec<Finding>, Severity:Severity, Check:&str, Detail:String) {
	Findings.push(Finding {
		Severity,

		Check:Check.to_string(),

		Detail,
	});
}

/// Compare the manifest with the projection under `Root`.
pub fn Fn(Root:&Path) -> Summary {
	let Manifest = Manifest::Static();

	let mut Summary = Summary {
		Crate_Pins:Manifest.Crates.len(),

		Extensions:Manifest.Extensions.len(),

		Gitlinks:Manifest.Gitlinks.len(),

		Findings:Vec::new(),
	};

	if let Err(Error) = Manifest::Validate(&Manifest) {
		Push(&mut Summary.Findings, Severity::Error, "manifest", Error);

		return Summary;
	}

	let Projection = Project::Fn(Root);

	Compare_Cargo(&Manifest, &Projection, &mut Summary.Findings);

	Compare_Package(&Manifest, &Projection, &mut Summary.Findings);

	Compare_Pnpm(&Manifest, &Projection, &mut Summary.Findings);

	Compare_Product(&Manifest, &Projection, &mut Summary.Findings);

	Compare_Upstream(&Manifest, &Projection, &mut Summary.Findings);

	Compare_Gitlinks(&Manifest, &Projection, &mut Summary.Findings);

	Summary
}

fn Compare_Cargo(
	Manifest:&Manifest::Struct,
	Projection:&Project::Struct,
	Findings:&mut Vec<Finding>,
) {
	let Cargo = match &Projection.Cargo {
		Err(Error) => {
			Push(Findings, Severity::Error, "Cargo projection", Error.clone());

			return;
		},

		Ok(Cargo) => Cargo,
	};

	let mut Seen:BTreeSet<(String, String)> = BTreeSet::new();

	for Pin in Manifest.Crates {
		let Key = (Pin.Name.to_string(), Pin.Section.As_Str().to_string());

		Seen.insert(Key);

		let Found = Cargo.Entries.iter().find(|Each| {
			Each.Name == Pin.Name && Each.Section == Pin.Section.As_Str()
		});

		match Found {
			None => Push(
				Findings,
				Severity::Error,
				"crate pin",
				format!(
					"{} `{}` is missing from Cargo.toml",
					Pin.Section.As_Str(),
					Pin.Name
				),
			),

			Some(Entry) if Entry.Version != Pin.Version => Push(
				Findings,
				Severity::Error,
				"crate pin",
				format!(
					"{} `{}` is {} in Cargo.toml but {} in the manifest",
					Pin.Section.As_Str(),
					Pin.Name,
					Entry.Version,
					Pin.Version
				),
			),

			Some(_) => {},
		}
	}

	for Entry in &Cargo.Entries {
		if !Seen.contains(&(Entry.Name.clone(), Entry.Section.clone())) {
			Push(
				Findings,
				Severity::Error,
				"unregistered Cargo pin",
				format!(
					"{} `{}` = {} is not in the manifest",
					Entry.Section, Entry.Name, Entry.Version
				),
			);
		}
	}
}

fn Compare_Package(
	Manifest:&Manifest::Struct,
	Projection:&Project::Struct,
	Findings:&mut Vec<Finding>,
) {
	let Package = match &Projection.Package {
		Err(Error) => {
			Push(Findings, Severity::Error, "package projection", Error.clone());

			return;
		},

		Ok(Package) => Package,
	};

	match Package
		.Package_Manager
		.as_deref()
		.and_then(Project::Parse_Package_Manager)
	{
		None => Push(
			Findings,
			Severity::Error,
			"pnpm packageManager",
			String::from(
				"package.json has no `packageManager: pnpm@<version>+<integrity>`",
			),
		),

		Some((Version, Integrity)) => {
			if Version != Manifest.Package_Manager.PnpmVersion {
				Push(
					Findings,
					Severity::Error,
					"pnpm version",
					format!(
						"package.json packageManager pins pnpm {Version}, manifest pins {}",
						Manifest.Package_Manager.PnpmVersion
					),
				);
			}

			if Integrity != Manifest.Package_Manager.PnpmIntegrity {
				Push(
					Findings,
					Severity::Error,
					"pnpm integrity",
					String::from(
						"package.json packageManager integrity differs from the manifest",
					),
				);
			}
		},
	}

	match Package.Tauri_CLI.as_deref() {
		None => Push(
			Findings,
			Severity::Error,
			"Tauri CLI pin",
			String::from("package.json devDependencies.@tauri-apps/cli is missing"),
		),

		Some(Version) if Version != Manifest.Upstream.TauriVersion => Push(
			Findings,
			Severity::Error,
			"Tauri CLI pin",
			format!(
				"package.json @tauri-apps/cli is {Version}, manifest Tauri pin is {}",
				Manifest.Upstream.TauriVersion
			),
		),

		Some(_) => {},
	}

	match Package.Node_Version.as_deref() {
		None => Push(
			Findings,
			Severity::Error,
			"Node pin",
			String::from(".nvmrc is missing"),
		),

		Some(Version) if Version != Manifest.Upstream.NodeVersion => Push(
			Findings,
			Severity::Error,
			"Node pin",
			format!(
				".nvmrc is {Version}, manifest Node pin is {}",
				Manifest.Upstream.NodeVersion
			),
		),

		Some(_) => {},
	}

	match Package.Node_Engine.as_deref() {
		None => Push(
			Findings,
			Severity::Error,
			"Node engine",
			String::from("Element/Rest/package.json engines.node is missing"),
		),

		Some(Engine) => {
			let Minimum = Engine.trim().trim_start_matches(">=").trim();

			if Minimum != Manifest.Upstream.NodeVersion {
				Push(
					Findings,
					Severity::Error,
					"Node engine",
					format!(
						"Element/Rest/package.json engines.node is `{Engine}`, manifest Node pin is {}",
						Manifest.Upstream.NodeVersion
					),
				);
			}
		},
	}
}

fn Compare_Pnpm(
	Manifest:&Manifest::Struct,
	Projection:&Project::Struct,
	Findings:&mut Vec<Finding>,
) {
	let Pnpm = match &Projection.Pnpm {
		Err(Error) => {
			Push(Findings, Severity::Error, "pnpm projection", Error.clone());

			return;
		},

		Ok(Pnpm) => Pnpm,
	};

	let mut Overrides:BTreeMap<String, String> = BTreeMap::new();

	for Entry in &Pnpm.Overrides {
		Overrides.insert(Entry.Name.clone(), Entry.Version.clone());
	}

	let mut Expected_Overrides:BTreeSet<String> = BTreeSet::new();

	for Pin in Manifest.Package_Manager.Overrides {
		Expected_Overrides.insert(Pin.Name.to_string());

		match Overrides.get(Pin.Name) {
			None => Push(
				Findings,
				Severity::Error,
				"pnpm override",
				format!(
					"pnpm-workspace.yaml overrides `{}` is missing",
					Pin.Name
				),
			),

			Some(Version) if Version != Pin.Version => Push(
				Findings,
				Severity::Error,
				"pnpm override",
				format!(
					"pnpm-workspace.yaml overrides `{}` is {Version}, manifest pins {}",
					Pin.Name, Pin.Version
				),
			),

			Some(_) => {},
		}
	}

	for Entry in &Pnpm.Overrides {
		if !Expected_Overrides.contains(&Entry.Name) {
			Push(
				Findings,
				Severity::Error,
				"unregistered pnpm override",
				format!(
					"pnpm-workspace.yaml overrides `{}` = {} is not in the manifest",
					Entry.Name, Entry.Version
				),
			);
		}
	}

	let mut Extensions:BTreeMap<(String, String), String> = BTreeMap::new();

	for Entry in &Pnpm.Package_Extensions {
		Extensions.insert(
			(Entry.Name.clone(), Entry.Dependency.clone()),
			Entry.Version.clone(),
		);
	}

	let mut Expected_Extensions:BTreeSet<(String, String)> = BTreeSet::new();

	for Pin in Manifest.Package_Manager.Package_Extensions {
		let Key = (Pin.Name.to_string(), Pin.Dependency.to_string());

		Expected_Extensions.insert(Key.clone());

		match Extensions.get(&Key) {
			None => Push(
				Findings,
				Severity::Error,
				"pnpm package extension",
				format!(
					"pnpm-workspace.yaml packageExtensions `{}` -> `{}` is missing",
					Pin.Name, Pin.Dependency
				),
			),

			Some(Version) if Version != Pin.Version => Push(
				Findings,
				Severity::Error,
				"pnpm package extension",
				format!(
					"pnpm-workspace.yaml packageExtensions `{}` -> `{}` is {Version}, manifest pins {}",
					Pin.Name, Pin.Dependency, Pin.Version
				),
			),

			Some(_) => {},
		}
	}

	for Entry in &Pnpm.Package_Extensions {
		if !Expected_Extensions
			.contains(&(Entry.Name.clone(), Entry.Dependency.clone()))
		{
			Push(
				Findings,
				Severity::Error,
				"unregistered pnpm package extension",
				format!(
					"pnpm-workspace.yaml packageExtensions `{}` -> `{}` = {} is not in the manifest",
					Entry.Name, Entry.Dependency, Entry.Version
				),
			);
		}
	}

	match Pnpm.Lockfile_Version.as_deref() {
		None => Push(
			Findings,
			Severity::Error,
			"pnpm lockfile",
			String::from("pnpm-lock.yaml has no lockfileVersion"),
		),

		Some(Version) if Version != Manifest.Package_Manager.LockfileVersion => {
			Push(
				Findings,
				Severity::Error,
				"pnpm lockfile",
				format!(
					"pnpm-lock.yaml lockfileVersion is {Version}, manifest pins {}",
					Manifest.Package_Manager.LockfileVersion
				),
			);
		},

		Some(_) => {},
	}
}

fn Compare_Product(
	Manifest:&Manifest::Struct,
	Projection:&Project::Struct,
	Findings:&mut Vec<Finding>,
) {
	let Product = match &Projection.Product {
		Err(Error) => {
			Push(Findings, Severity::Error, "product projection", Error.clone());

			return;
		},

		Ok(Product) => Product,
	};

	let mut Actual:BTreeMap<String, (String, String)> = BTreeMap::new();

	for Entry in &Product.Extensions {
		Actual.insert(
			Entry.Name.clone(),
			(Entry.Version.clone(), Entry.SHA256.clone()),
		);
	}

	let mut Expected:BTreeSet<String> = BTreeSet::new();

	for Pin in Manifest.Extensions {
		Expected.insert(Pin.Name.to_string());

		match Actual.get(Pin.Name) {
			None => Push(
				Findings,
				Severity::Error,
				"product extension pin",
				format!(
					"upstream product.json builtInExtensions `{}` is missing",
					Pin.Name
				),
			),

			Some((Version, SHA256))
				if Version != Pin.Version || SHA256 != Pin.SHA256 =>
			{
				Push(
					Findings,
					Severity::Error,
					"product extension pin",
					format!(
						"upstream product.json builtInExtensions `{}` is {Version}@{SHA256}, manifest pins {}@{}",
						Pin.Name, Pin.Version, Pin.SHA256
					),
				);
			},

			Some(_) => {},
		}
	}

	for Entry in &Product.Extensions {
		if !Expected.contains(&Entry.Name) {
			Push(
				Findings,
				Severity::Error,
				"unregistered product extension pin",
				format!(
					"upstream product.json builtInExtensions `{}` = {}@{} is not in the manifest",
					Entry.Name, Entry.Version, Entry.SHA256
				),
			);
		}
	}
}

fn Compare_Upstream(
	Manifest:&Manifest::Struct,
	Projection:&Project::Struct,
	Findings:&mut Vec<Finding>,
) {
	let Upstream = match &Projection.Upstream {
		Err(Error) => {
			Push(Findings, Severity::Error, "upstream projection", Error.clone());

			return;
		},

		Ok(Upstream) => Upstream,
	};

	match Upstream.Version.as_deref() {
		Some(Version) if Version == Manifest.Upstream.VSCodeVersion => {},

		Some(Version) => Push(
			Findings,
			Severity::Error,
			"upstream version",
			format!(
				"upstream Editor package.json version is {Version}, manifest pins {}",
				Manifest.Upstream.VSCodeVersion
			),
		),

		None => Push(
			Findings,
			Severity::Error,
			"upstream version",
			String::from("upstream Editor package.json has no version"),
		),
	}

	match Upstream.Electron_Version.as_deref() {
		Some(Version) if Version == Manifest.Upstream.ElectronVersion => {},

		Some(Version) => Push(
			Findings,
			Severity::Error,
			"upstream Electron version",
			format!(
				"upstream Editor nativeBuild.target is {Version}, manifest pins {}",
				Manifest.Upstream.ElectronVersion
			),
		),

		None => Push(
			Findings,
			Severity::Error,
			"upstream Electron version",
			String::from("upstream Editor package.json has no nativeBuild.target"),
		),
	}

	match Upstream.Electron_MSBuild_ID.as_deref() {
		Some(Value) if Value == Manifest.Upstream.ElectronMSBuildID => {},

		Some(Value) => Push(
			Findings,
			Severity::Error,
			"upstream Electron MSBuild ID",
			format!(
				"upstream Editor nativeBuild.msBuildId is {Value}, manifest pins {}",
				Manifest.Upstream.ElectronMSBuildID
			),
		),

		None => Push(
			Findings,
			Severity::Error,
			"upstream Electron MSBuild ID",
			String::from("upstream Editor package.json has no nativeBuild.msBuildId"),
		),
	}

	match Upstream.Node_Version.as_deref() {
		Some(Version) if Version == Manifest.Upstream.NodeVersion => {},

		Some(Version) => Push(
			Findings,
			Severity::Warning,
			"upstream Node pin",
			format!(
				"upstream Editor .nvmrc is {Version}, Land pins {}",
				Manifest.Upstream.NodeVersion
			),
		),

		None => Push(
			Findings,
			Severity::Warning,
			"upstream Node pin",
			String::from("upstream Editor .nvmrc is missing"),
		),
	}

	match Upstream.Pnpm_Version.as_deref() {
		Some(Version) if Version == Manifest.Package_Manager.PnpmVersion => {},

		Some(Version) => Push(
			Findings,
			Severity::Warning,
			"upstream pnpm pin",
			format!(
				"upstream Editor packageManager is pnpm {Version}, Land pins {}",
				Manifest.Package_Manager.PnpmVersion
			),
		),

		None => Push(
			Findings,
			Severity::Warning,
			"upstream pnpm pin",
			String::from("upstream Editor packageManager has no pnpm version"),
		),
	}
}

fn Compare_Gitlinks(
	Manifest:&Manifest::Struct,
	Projection:&Project::Struct,
	Findings:&mut Vec<Finding>,
) {
	let Gitlinks = match &Projection.Gitlinks {
		Err(Error) => {
			Push(Findings, Severity::Error, "gitlink projection", Error.clone());

			return;
		},

		Ok(Gitlinks) => Gitlinks,
	};

	for Pin in Manifest.Gitlinks {
		let Found = Gitlinks.Rows.iter().find(|Each| Each.Path == Pin.Path);

		let Some(Row) = Found else {
			Push(
				Findings,
				Severity::Error,
				"gitlink",
				format!(".gitmodules has no `{}` entry", Pin.Path),
			);

			continue;
		};

		match Row.Recorded.as_deref() {
			None => Push(
				Findings,
				Severity::Error,
				"gitlink",
				format!("{}: no recorded gitlink", Pin.Path),
			),

			Some(Recorded) if Recorded != Pin.Revision => Push(
				Findings,
				Severity::Error,
				"gitlink",
				format!(
					"{}: recorded gitlink is {Recorded}, manifest pins {}",
					Pin.Path, Pin.Revision
				),
			),

			Some(_) => {},
		}

		if Row.URL.as_deref() != Some(Pin.URL) {
			Push(
				Findings,
				Severity::Error,
				"gitlink URL",
				format!(
					"{}: .gitmodules url is `{}`, manifest pins `{}`",
					Pin.Path,
					Row.URL.as_deref().unwrap_or(""),
					Pin.URL
				),
			);
		}

		if Row.Branch.as_deref() != Some(Pin.Branch) {
			Push(
				Findings,
				Severity::Error,
				"gitlink branch",
				format!(
					"{}: .gitmodules branch is `{}`, manifest pins `{}`",
					Pin.Path,
					Row.Branch.as_deref().unwrap_or(""),
					Pin.Branch
				),
			);
		}
	}

	for Row in &Gitlinks.Rows {
		if let (Some(Recorded), Some(Head)) =
			(Row.Recorded.as_deref(), Row.Checked_Out.as_deref())
		{
			if Recorded != Head {
				Push(
					Findings,
					Severity::Warning,
					"gitlink checkout",
					format!(
						"{}: checked-out {Head} differs from recorded gitlink {Recorded}; re-pin after integration",
						Row.Path
					),
				);
			}
		}
	}

	match Gitlinks.VSCode_Revision.as_deref() {
		None => Push(
			Findings,
			Severity::Error,
			"VS Code revision",
			String::from(
				"recorded gitlink chain does not resolve Dependency/Microsoft/Dependency/Editor",
			),
		),

		Some(Resolved) if Resolved != Manifest.Upstream.VSCodeRevision => Push(
			Findings,
			Severity::Error,
			"VS Code revision",
			format!(
				"recorded gitlink chain pins Editor {Resolved}, manifest pins {}; update the Microsoft gitlink in Dependency and re-pin Dependency in the root",
				Manifest.Upstream.VSCodeRevision
			),
		),

		Some(_) => {},
	}

	match Gitlinks.Editor_Checked_Out.as_deref() {
		Some(Head) if Head != Manifest.Upstream.VSCodeRevision => Push(
			Findings,
			Severity::Warning,
			"VS Code checkout",
			format!(
				"checked-out Editor is {Head}, manifest pins {}",
				Manifest.Upstream.VSCodeRevision
			),
		),

		None => Push(
			Findings,
			Severity::Warning,
			"VS Code checkout",
			String::from("the Editor checkout is absent"),
		),

		Some(_) => {},
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	use crate::Dependency::Project;

	#[test]
	fn a_cargo_version_mismatch_and_an_extra_pin_are_reported() {
		let Manifest = Manifest::Static();

		let Mutated = Project::Struct {
			Cargo:Ok(Project::Cargo {
				Entries:vec![
					Project::Cargo_Entry {
						Name:String::from("tauri"),

						Section:String::from("workspace.dependencies"),

						Version:String::from("9.9.9"),
					},

					Project::Cargo_Entry {
						Name:String::from("extra-crate"),

						Section:String::from("workspace.dependencies"),

						Version:String::from("1.0.0"),
					},
				],
			}),

			Package:Err(String::from("unused")),

			Pnpm:Err(String::from("unused")),

			Product:Err(String::from("unused")),

			Gitlinks:Err(String::from("unused")),

			Upstream:Err(String::from("unused")),
		};

		let mut Findings:Vec<Finding> = Vec::new();

		Compare_Cargo(&Manifest, &Mutated, &mut Findings);

		assert!(Findings.iter().any(|Each| {
			Each.Detail.contains("is 9.9.9 in Cargo.toml")
		}));

		assert!(Findings.iter().any(|Each| {
			Each.Detail.contains("extra-crate")
		}));
	}
}

use crate::Dependency::{Manifest, Project};
