//! # WorkspaceTopology::Collect: derive the workspace topology and audit drift
//!
//! ## Contract
//!
//! - `Build(Root) -> Map`: materialises the authored `Owner` declarations
//!   (packages, export maps, internal package edges, pins, tsconfig paths,
//!   source-alias blocks, ownership inputs), discovers the Cargo workspace
//!   members under `Substrate/` and `Element/`, projects the internal
//!   `[workspace.dependencies]` entries, reads every member manifest for its
//!   internal dependency edges, and runs `Audit` against the checked-in
//!   manifests.
//! - `Audit(Root, &mut Map)`: appends one `Finding` per drift; never writes.
//!   An ownership input classified `BuildTree` is a build output tree produced
//!   by its owning build, so its absence on a clean checkout is not drift; the
//!   remaining ownership inputs must exist on disk.
//! - `Ownership_Inputs(Root)`: the typed ownership-map inputs.
//! - `MUST` derive member crates from `Cargo.toml` facts (a crate whose
//!   manifest declares its own `[workspace]` is not a member; the root
//!   `[workspace] exclude` list is honoured) and never rewrite external
//!   dependency entries.
//! - `MUST` sort crates in root `[workspace] members` order (`Substrate/`
//!   first, then `Element/`, each lexicographic) and edges deterministically.
//!
//! ## Limits
//!
//! - Package manifests are read only for the owned `exports`, internal
//!   `dependencies` / `devDependencies` entries and declared pins; external
//!   entries are never inspected for changes.
//! - Member crate dependency tables are verified, not rewritten: their
//!   features, optional flags and target sections stay authored.

/// Derive the workspace topology for one Land root.
pub fn Build(Root:&Path) -> Result<super::Model::Map, String> {
	let mut Packages:Vec<super::Model::Package> = Vec::new();

	for Spec in super::Owner::Packages {
		Packages.push(super::Model::Package {
			Key:Spec.Key.to_string(),
			Name:Spec.Name.to_string(),
			Version:Spec.Version.to_string(),
			Directory:Spec.Directory.to_string(),
			Manifest:Spec.Manifest.to_string(),
			Private:Spec.Private,
		});
	}

	let mut Exports:Vec<super::Model::Export_Rule> = Vec::new();

	for Spec in super::Owner::Exports {
		Exports.push(super::Model::Export_Rule {
			Package:Spec.Package.to_string(),
			Subpath:Spec.Subpath.to_string(),
			Types:Spec.Types.to_string(),
			Default:Spec.Default.to_string(),
		});
	}

	let mut Dependencies:Vec<super::Model::Package_Dependency> = Vec::new();

	for Spec in super::Owner::Dependencies {
		let Target = Packages
			.iter()
			.find(|Each| Each.Key == Spec.Target)
			.ok_or_else(|| {
				format!(
					"workspace topology: dependency target `{}` is not a package",
					Spec.Target
				)
			})?;

		Dependencies.push(super::Model::Package_Dependency {
			Package:Spec.Package.to_string(),
			Group:Spec.Group.to_string(),
			Name:Target.Name.clone(),
			Specifier:Target.Version.clone(),
		});
	}

	let mut Pins:Vec<super::Model::External_Pin> = Vec::new();

	for Spec in super::Owner::External_Pins {
		Pins.push(super::Model::External_Pin {
			Package:Spec.Package.to_string(),
			Group:Spec.Group.to_string(),
			Name:Spec.Name.to_string(),
			Specifier:Spec.Specifier.to_string(),
		});
	}

	let mut Tsconfig_Paths:Vec<super::Model::Tsconfig_Path> = Vec::new();

	for Spec in super::Owner::Tsconfigs {
		for (Specifier, Target) in Spec.Paths {
			Tsconfig_Paths.push(super::Model::Tsconfig_Path {
				File:Spec.File.to_string(),
				Specifier:(*Specifier).to_string(),
				Target:(*Target).to_string(),
			});
		}
	}

	for File in super::Owner::Base_Tsconfigs {
		for (Specifier, Target) in super::Owner::Source_Namespace_Paths {
			Tsconfig_Paths.push(super::Model::Tsconfig_Path {
				File:(*File).to_string(),
				Specifier:(*Specifier).to_string(),
				Target:(*Target).to_string(),
			});
		}
	}

	let mut Source_Aliases:Vec<super::Model::Source_Alias> = Vec::new();

	for Spec in super::Owner::Source_Aliases {
		for (Specifier, Target) in Spec.Aliases {
			Source_Aliases.push(super::Model::Source_Alias {
				File:Spec.File.to_string(),
				Directory:Spec.Directory.to_string(),
				Indent:Spec.Indent.to_string(),
				Specifier:(*Specifier).to_string(),
				Target:(*Target).to_string(),
				Relative:super::Splice::Relative_Path(Spec.Directory, Target),
			});
		}
	}

	let (Crates, Workspace_Dependencies, Crate_Edges, mut Findings) =
		Discover_Crates(Root)?;

	let mut Ownership_Inputs:Vec<super::Model::Ownership_Input> = Vec::new();

	for Spec in super::Owner::Ownership_Inputs {
		Ownership_Inputs.push(super::Model::Ownership_Input {
			Path:Spec.Path.to_string(),
			Owner:Spec.Owner.to_string(),
			Crate:Spec.Crate.to_string(),
			Package:Spec.Package.to_string(),
			Export_Subpath:Spec.Export_Subpath.to_string(),
			Alias:Spec.Alias.to_string(),
			Runtime:Spec.Runtime.to_string(),
			Kind:Spec.Kind.to_string(),
			Generated:Spec.Generated,
			Consumers:Spec
				.Consumers
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),
		});
	}

	let mut Map = super::Model::Map {
		Schema:super::Contract::Schema.to_string(),

		Generator:super::Contract::Generator.to_string(),

		Packages,

		Exports,

		Dependencies,

		Pins,

		Tsconfig_Paths,

		Source_Aliases,

		Crates,

		Workspace_Dependencies,

		Crate_Edges,

		Ownership_Inputs,

		Findings:Vec::new(),
	};

	Findings.sort();

	Findings.dedup();

	Map.Findings = Findings;

	Audit(Root, &mut Map);

	Map.Findings.sort();

	Map.Findings.dedup();

	Ok(Map)
}

/// The typed ownership-map inputs of one root.
pub fn Ownership_Inputs(
	Root:&Path,
) -> Result<Vec<super::Model::Ownership_Input>, String> {
	Ok(Build(Root)?.Ownership_Inputs)
}

/// Append every topology drift finding to the map.
pub fn Audit(Root:&Path, Map:&mut super::Model::Map) {
	let mut Findings:Vec<super::Model::Finding> = Vec::new();

	let mut Package_Keys:BTreeSet<String> = BTreeSet::new();

	for Package in &Map.Packages {
		if !Package_Keys.insert(Package.Key.clone()) {
			Push(
				&mut Findings,
				super::Contract::Finding_Definition_Invalid,
				&Package.Manifest,
				&format!("duplicate package key `{}`", Package.Key),
			);
		}
	}

	let mut Export_Keys:BTreeSet<(String, String)> = BTreeSet::new();

	for Rule in &Map.Exports {
		if !Export_Keys.insert((Rule.Package.clone(), Rule.Subpath.clone())) {
			Push(
				&mut Findings,
				super::Contract::Finding_Definition_Invalid,
				&format!("{}:{}", Rule.Package, Rule.Subpath),
				"duplicate export subpath",
			);
		}
	}

	let mut Dependency_Keys:BTreeSet<(String, String, String)> =
		BTreeSet::new();

	for Edge in &Map.Dependencies {
		if !Dependency_Keys.insert((
			Edge.Package.clone(),
			Edge.Group.clone(),
			Edge.Name.clone(),
		)) {
			Push(
				&mut Findings,
				super::Contract::Finding_Definition_Invalid,
				&format!("{}:{}:{}", Edge.Package, Edge.Group, Edge.Name),
				"duplicate internal package edge",
			);
		}
	}

	Audit_Packages(Root, Map, &mut Findings);

	Audit_Tsconfigs(Root, Map, &mut Findings);

	Audit_Source_Aliases(Root, Map, &mut Findings);

	Audit_Cargo(Root, Map, &mut Findings);

	Audit_Ownership_Inputs(Root, Map, &mut Findings);

	for Finding in Findings {
		Map.Findings.push(Finding);
	}
}

fn Audit_Packages(
	Root:&Path,

	Map:&super::Model::Map,

	Findings:&mut Vec<super::Model::Finding>,
) {
	for Package in &Map.Packages {
		let At = Root.join(&Package.Manifest);

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&Package.Manifest,
					&format!("read package manifest: {Why}"),
				);

				continue;
			},
		};

		let Data:serde_json::Value = match serde_json::from_str(&Text) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&Package.Manifest,
					&format!("parse package manifest: {Why}"),
				);

				continue;
			},
		};

		let Rules = Map.Exports_Of(&Package.Key);

		if !Rules.is_empty() {
			if Data.get("exports")
				!= Some(&super::Render::Exports_Value(&Rules))
			{
				Push(
					Findings,
					super::Contract::Finding_Export_Drift,
					&Package.Manifest,
					&format!(
						"exports differ from the projected internal export map of \
						 `{}`; regenerate with `{}`",
						Package.Key,
						super::Contract::Regen_Command
					),
				);
			}
		}

		for Group in ["dependencies", "devDependencies", "optionalDependencies"]
		{
			let Actual_Group =
				Data.get(Group).and_then(|Each| Each.as_object());

			for Edge in Map.Dependencies.iter().filter(|Each| {
				Each.Package == Package.Key && Each.Group == Group
			}) {
				let Actual = Actual_Group
					.and_then(|Each| Each.get(Edge.Name.as_str()))
					.and_then(|Each| Each.as_str());

				if Actual != Some(Edge.Specifier.as_str()) {
					Push(
						Findings,
						super::Contract::Finding_Dependency_Drift,
						&Package.Manifest,
						&format!(
							"{Group}.{}: expected `{}`, found `{}`; regenerate \
							 with `{}`",
							Edge.Name,
							Edge.Specifier,
							Actual.unwrap_or("<missing>"),
							super::Contract::Regen_Command
						),
					);
				}
			}

			if let Some(Object) = Actual_Group {
				for (Key, _) in Object {
					if !Key.starts_with("@codeeditorland/") {
						continue;
					}

					if !(Map.Dependencies.iter().any(|Each| {
						Each.Package == Package.Key
							&& Each.Group == Group
							&& Each.Name == *Key
					}) || Map.Pins.iter().any(|Each| {
						Each.Package == Package.Key
							&& Each.Group == Group
							&& Each.Name == *Key
					})) {
						Push(
							Findings,

							super::Contract::Finding_Unexpected_Internal_Dependency,

							&Package.Manifest,

							&format!(
								"{Group}.{Key}: undeclared internal package \
								 dependency; declare it in the workspace topology \
								 owner or as an external pin"
							),
						);
					}
				}
			}
		}

		for Pin in Map.Pins.iter().filter(|Each| Each.Package == Package.Key) {
			let Actual = Data
				.get(&Pin.Group)
				.and_then(|Each| Each.as_object())
				.and_then(|Each| Each.get(Pin.Name.as_str()))
				.and_then(|Each| Each.as_str());

			if Actual != Some(Pin.Specifier.as_str()) {
				Push(
					Findings,
					super::Contract::Finding_External_Pin_Drift,
					&Package.Manifest,
					&format!(
						"{}.{}: published internal pin must stay `{}`, found \
						 `{}`",
						Pin.Group,
						Pin.Name,
						Pin.Specifier,
						Actual.unwrap_or("<missing>")
					),
				);
			}
		}
	}
}

fn Audit_Tsconfigs(
	Root:&Path,

	Map:&super::Model::Map,

	Findings:&mut Vec<super::Model::Finding>,
) {
	let mut Files:BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();

	for Row in &Map.Tsconfig_Paths {
		Files
			.entry(Row.File.clone())
			.or_default()
			.push((Row.Specifier.clone(), Row.Target.clone()));
	}

	for (File, Rows) in Files {
		let At = Root.join(&File);

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&File,
					&format!("read tsconfig: {Why}"),
				);

				continue;
			},
		};

		let Data:serde_json::Value = match serde_json::from_str(&Text) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&File,
					&format!("parse tsconfig: {Why}"),
				);

				continue;
			},
		};

		if Data.get("compilerOptions").and_then(|Each| Each.get("paths"))
			!= Some(&super::Render::Paths_Value(&{
				let Eliminated:Vec<(&str, &str)> = Rows
					.iter()
					.map(|(Specifier, Target)| {
						(Specifier.as_str(), Target.as_str())
					})
					.collect();

				Eliminated
			})) {
			Push(
				Findings,
				super::Contract::Finding_Tsconfig_Paths_Drift,
				&File,
				&format!(
					"compilerOptions.paths differ from the projected topology \
					 aliases; regenerate with `{}`",
					super::Contract::Regen_Command
				),
			);
		}
	}
}

fn Audit_Source_Aliases(
	Root:&Path,

	Map:&super::Model::Map,

	Findings:&mut Vec<super::Model::Finding>,
) {
	let mut Files:BTreeMap<String, Vec<&super::Model::Source_Alias>> =
		BTreeMap::new();

	for Row in &Map.Source_Aliases {
		Files.entry(Row.File.clone()).or_default().push(Row);
	}

	for (File, Rows) in Files {
		let At = Root.join(&File);

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&File,
					&format!("read source-alias configuration: {Why}"),
				);

				continue;
			},
		};

		let Expected = match super::Render::Alias_Block(&Rows) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Source_Alias_Drift,
					&File,
					&Why,
				);

				continue;
			},
		};

		match super::Splice::Extract_Block(
			&Text,
			super::Contract::Alias_Begin,
			super::Contract::Alias_End,
		) {
			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Source_Alias_Drift,
					&File,
					&Why,
				);
			},

			Ok(None) => {
				Push(
					Findings,
					super::Contract::Finding_Source_Alias_Marker_Missing,
					&File,
					&format!(
						"add the `{}` / `{}` marker lines around the generated \
						 alias block",
						super::Contract::Alias_Begin,
						super::Contract::Alias_End
					),
				);
			},

			Ok(Some(Actual)) => {
				if Actual != Expected {
					Push(
						Findings,
						super::Contract::Finding_Source_Alias_Drift,
						&File,
						&format!(
							"source-alias block differs from the projected \
							 topology aliases; regenerate with `{}`",
							super::Contract::Regen_Command
						),
					);
				}
			},
		}
	}
}

fn Audit_Cargo(
	Root:&Path,

	Map:&super::Model::Map,

	Findings:&mut Vec<super::Model::Finding>,
) {
	let Manifest = Root.join(super::Contract::Cargo_Manifest_Relative);

	let Text = match std::fs::read_to_string(&Manifest) {
		Ok(Each) => Each,

		Err(Why) => {
			Push(
				Findings,
				super::Contract::Finding_Manifest_Unreadable,
				super::Contract::Cargo_Manifest_Relative,
				&format!("read root Cargo.toml: {Why}"),
			);

			return;
		},
	};

	let Value:toml::Value = match toml::from_str(&Text) {
		Ok(Each) => Each,

		Err(Why) => {
			Push(
				Findings,
				super::Contract::Finding_Manifest_Unreadable,
				super::Contract::Cargo_Manifest_Relative,
				&format!("parse root Cargo.toml: {Why}"),
			);

			return;
		},
	};

	let Workspace = match Value
		.as_table()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.as_table())
	{
		Some(Each) => Each,

		None => {
			Push(
				Findings,
				super::Contract::Finding_Cargo_Members_Drift,
				super::Contract::Cargo_Manifest_Relative,
				"root Cargo.toml has no [workspace] table",
			);

			return;
		},
	};

	let Actual_Members:Vec<String> = Workspace
		.get("members")
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default();

	let Expected_Members:Vec<String> =
		Map.Crates.iter().map(|Each| Each.Directory.clone()).collect();

	if Actual_Members != Expected_Members {
		let Actual_Set:BTreeSet<String> =
			Actual_Members.iter().cloned().collect();

		let Expected_Set:BTreeSet<String> =
			Expected_Members.iter().cloned().collect();

		let Missing:Vec<String> =
			Expected_Set.difference(&Actual_Set).cloned().collect();

		let Extra:Vec<String> =
			Actual_Set.difference(&Expected_Set).cloned().collect();

		Push(
			Findings,
			super::Contract::Finding_Cargo_Members_Drift,
			super::Contract::Cargo_Manifest_Relative,
			&format!(
				"[workspace] members differ from the discovered member crates \
				 (expected={}, found={}, missing=[{}], extra=[{}]); \
				 regenerate with `{}`",
				Expected_Members.len(),
				Actual_Members.len(),
				Missing.join(", "),
				Extra.join(", "),
				super::Contract::Regen_Command
			),
		);
	}

	let mut Actual_Internal:BTreeMap<String, (String, String)> =
		BTreeMap::new();

	if let Some(Dependencies) =
		Workspace.get("dependencies").and_then(|Each| Each.as_table())
	{
		for (Key, Dependency) in Dependencies {
			let Some(Table) = Dependency.as_table() else {
				continue;
			};

			let Some(Path) = Table.get("path").and_then(|Each| Each.as_str())
			else {
				continue;
			};

			if !super::Contract::Is_Internal_Crate_Path(Path) {
				continue;
			}

			let Package = Table
				.get("package")
				.and_then(|Each| Each.as_str())
				.unwrap_or(Key.as_str())
				.to_string();

			Actual_Internal.insert(Key.clone(), (Package, Path.to_string()));
		}
	}

	let mut Expected_Internal:BTreeMap<String, (String, String)> =
		BTreeMap::new();

	for Row in &Map.Workspace_Dependencies {
		Expected_Internal
			.insert(Row.Key.clone(), (Row.Package.clone(), Row.Path.clone()));
	}

	if Actual_Internal != Expected_Internal {
		let mut Details:Vec<String> = Vec::new();

		for (Key, Expected) in &Expected_Internal {
			match Actual_Internal.get(Key) {
				None => {
					Details.push(format!(
						"missing {Key} = {{ path = \"{}\" }}",
						Expected.1
					))
				},

				Some(Actual) => {
					if Actual.0 != Expected.0 || Actual.1 != Expected.1 {
						Details.push(format!(
							"{Key}: expected package={} path={}, found package={} \
							 path={}",
							Expected.0, Expected.1, Actual.0, Actual.1
						));
					}
				},
			}
		}

		for Key in Actual_Internal.keys() {
			if !Expected_Internal.contains_key(Key) {
				Details.push(format!(
					"unexpected internal workspace dependency `{Key}`"
				));
			}
		}

		Push(
			Findings,
			super::Contract::Finding_Cargo_Workspace_Dependency_Drift,
			super::Contract::Cargo_Manifest_Relative,
			&format!(
				"internal [workspace.dependencies] entries differ from the \
				 projected crate topology: {}; regenerate with `{}`",
				Details.join("; "),
				super::Contract::Regen_Command
			),
		);
	}

	let Member_Directories:BTreeSet<String> =
		Map.Crates.iter().map(|Each| Each.Directory.clone()).collect();

	for Edge in &Map.Crate_Edges {
		if !(if Edge.Via == "workspace" {
			Map.Workspace_Dependencies
				.iter()
				.any(|Each| Each.Key == Edge.To_Crate && Each.Path == Edge.To)
		} else {
			Member_Directories.contains(&Edge.To)
		}) {
			Push(
				Findings,
				super::Contract::Finding_Cargo_Internal_Edge_Invalid,
				&format!("{}/Cargo.toml", Edge.From),
				&format!(
					"internal edge [{}] -> `{}` ({}) does not resolve to a \
					 projected workspace dependency or member crate",
					Edge.Section, Edge.To_Crate, Edge.Via
				),
			);
		}
	}
}

fn Audit_Ownership_Inputs(
	Root:&Path,

	Map:&super::Model::Map,

	Findings:&mut Vec<super::Model::Finding>,
) {
	for Input in &Map.Ownership_Inputs {
		// A `BuildTree` location is a build output tree (for example
		// `Element/Wind/Target`): it is produced by the owning build, not
		// checked in, so its absence on a clean checkout is not drift.
		if Input.Kind != "BuildTree" && !Root.join(&Input.Path).exists() {
			Push(
				Findings,
				super::Contract::Finding_Ownership_Input_Missing,
				&Input.Path,
				"ownership input location does not exist on disk",
			);
		}

		if !Input.Package.is_empty()
			&& !Map.Packages.iter().any(|Each| Each.Name == Input.Package)
		{
			Push(
				Findings,
				super::Contract::Finding_Ownership_Input_Drift,
				&Input.Path,
				&format!(
					"ownership input package `{}` is not a topology package",
					Input.Package
				),
			);
		}

		if !Input.Export_Subpath.is_empty() {
			if Map
				.Packages
				.iter()
				.find(|Each| Each.Name == Input.Package)
				.map(|Each| Each.Key.as_str())
				.map(|Key| {
					Map.Exports.iter().any(|Each| {
						Each.Package == Key
							&& Each.Subpath == Input.Export_Subpath
					})
				})
				!= Some(true)
			{
				Push(
					Findings,
					super::Contract::Finding_Ownership_Input_Drift,
					&Input.Path,
					&format!(
						"export subpath `{}` is not in the projected export map of \
						 `{}`",
						Input.Export_Subpath, Input.Package
					),
				);
			}
		}

		if !Input.Alias.is_empty() {
			let Matching:Vec<&super::Model::Source_Alias> = Map
				.Source_Aliases
				.iter()
				.filter(|Each| Each.Specifier == Input.Alias)
				.collect();

			if Matching.is_empty() {
				Push(
					Findings,
					super::Contract::Finding_Ownership_Input_Drift,
					&Input.Path,
					&format!(
						"alias `{}` is not projected into any source-alias block",
						Input.Alias
					),
				);
			}

			for Alias in Matching {
				let Consumer = Alias.File.split('/').nth(1).unwrap_or("");

				if !Input.Consumers.iter().any(|Each| Each == Consumer) {
					Push(
						Findings,
						super::Contract::Finding_Ownership_Input_Drift,
						&Input.Path,
						&format!(
							"alias `{}` is consumed by `{Consumer}` but the \
							 ownership input does not declare that consumer",
							Input.Alias
						),
					);
				}
			}
		}
	}
}

fn Discover_Crates(
	Root:&Path,
) -> Result<
	(
		Vec<super::Model::Crate>,
		Vec<super::Model::Workspace_Dependency>,
		Vec<super::Model::Crate_Edge>,
		Vec<super::Model::Finding>,
	),
	String,
> {
	let Manifest_Path = Root.join(super::Contract::Cargo_Manifest_Relative);

	let Text = std::fs::read_to_string(&Manifest_Path)
		.map_err(|Why| format!("read Cargo.toml: {Why}"))?;

	let Value:toml::Value = toml::from_str(&Text)
		.map_err(|Why| format!("parse Cargo.toml: {Why}"))?;

	let Workspace = Value
		.as_table()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.as_table())
		.ok_or_else(|| String::from("Cargo.toml has no [workspace] table"))?;

	let Excluded:Vec<String> = Workspace
		.get("exclude")
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default();

	let mut Findings:Vec<super::Model::Finding> = Vec::new();

	let mut Crates:Vec<super::Model::Crate> = Vec::new();

	for (Area, Group) in [("Substrate", "Substrate"), ("Element", "Element")] {
		let Base = Root.join(Area);

		if Base.is_dir() {
			Walk_Crates(
				Root,
				&Base,
				Group,
				&Excluded,
				&mut Crates,
				&mut Findings,
			);
		}
	}

	Crates.sort_by(|Left, Right| {
		Group_Rank(&Left.Group)
			.cmp(&Group_Rank(&Right.Group))
			.then_with(|| Left.Directory.cmp(&Right.Directory))
	});

	let mut Dependencies:Vec<(u8, super::Model::Workspace_Dependency)> =
		Vec::new();

	for Each in &Crates {
		if super::Owner::Is_Workspace_Dependency_Crate(&Each.Name) {
			Dependencies.push((
				Dependency_Group_Rank(&Each.Group),
				super::Model::Workspace_Dependency {
					Key:Each.Name.clone(),
					Package:Each.Name.clone(),
					Path:Each.Directory.clone(),
				},
			));
		}
	}

	Dependencies.sort_by(|Left, Right| {
		Left.0.cmp(&Right.0).then_with(|| Left.1.Key.cmp(&Right.1.Key))
	});

	let Workspace_Dependencies:Vec<super::Model::Workspace_Dependency> =
		Dependencies.into_iter().map(|(_, Row)| Row).collect();

	let mut By_Key:BTreeMap<String, super::Model::Workspace_Dependency> =
		BTreeMap::new();

	for Row in &Workspace_Dependencies {
		By_Key.insert(Row.Key.clone(), Row.clone());
	}

	let Member_Directories:BTreeSet<String> =
		Crates.iter().map(|Each| Each.Directory.clone()).collect();

	let Internal_Names:BTreeSet<String> =
		Crates.iter().map(|Each| Each.Name.clone()).collect();

	let All_Workspace_Keys:BTreeSet<String> = Workspace
		.get("dependencies")
		.and_then(|Each| Each.as_table())
		.map(|Each| Each.keys().cloned().collect())
		.unwrap_or_default();

	let mut Edges:Vec<super::Model::Crate_Edge> = Vec::new();

	for Each_Crate in &Crates {
		let At = Root.join(&Each_Crate.Manifest);

		let Text = match std::fs::read_to_string(&At) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					&mut Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&Each_Crate.Manifest,
					&format!("read member manifest: {Why}"),
				);

				continue;
			},
		};

		let Value:toml::Value = match toml::from_str(&Text) {
			Ok(Each) => Each,

			Err(Why) => {
				Push(
					&mut Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&Each_Crate.Manifest,
					&format!("parse member manifest: {Why}"),
				);

				continue;
			},
		};

		let Some(Table) = Value.as_table() else {
			continue;
		};

		let mut Sections:Vec<(String, toml::Value)> = Vec::new();

		for Section in
			["dependencies", "build-dependencies", "dev-dependencies"]
		{
			if let Some(Entries) = Table.get(Section) {
				Sections.push((Section.to_string(), Entries.clone()));
			}
		}

		if let Some(Targets) =
			Table.get("target").and_then(|Each| Each.as_table())
		{
			for (Target_Name, Target_Value) in Targets {
				let Some(Target_Table) = Target_Value.as_table() else {
					continue;
				};

				for Section in
					["dependencies", "build-dependencies", "dev-dependencies"]
				{
					if let Some(Entries) = Target_Table.get(Section) {
						Sections.push((
							format!("target.{Target_Name}.{Section}"),
							Entries.clone(),
						));
					}
				}
			}
		}

		for (Section, Entries) in Sections {
			let Some(Entries_Table) = Entries.as_table() else {
				continue;
			};

			for (Key, Dependency) in Entries_Table {
				let Some(Dep_Table) = Dependency.as_table() else {
					continue;
				};

				if Dep_Table.get("workspace").and_then(|Each| Each.as_bool())
					== Some(true)
				{
					if !All_Workspace_Keys.contains(Key) {
						Push(
							&mut Findings,

							super::Contract::Finding_Cargo_Internal_Edge_Invalid,

							&Each_Crate.Manifest,

							&format!(
								"dependency `{Key}` in [{Section}] uses workspace \
								 = true but is not declared in \
								 [workspace.dependencies]"
							),
						);

						continue;
					}

					if let Some(Target) = By_Key.get(Key) {
						Edges.push(super::Model::Crate_Edge {
							From:Each_Crate.Directory.clone(),
							From_Crate:Each_Crate.Name.clone(),
							To:Target.Path.clone(),
							To_Crate:Target.Package.clone(),
							Section:Section.clone(),
							Via:"workspace".to_string(),
						});
					} else if Internal_Names.contains(Key) {
						Push(
							&mut Findings,

							super::Contract::Finding_Cargo_Internal_Edge_Invalid,

							&Each_Crate.Manifest,

							&format!(
								"internal workspace dependency `{Key}` in \
								 [{Section}] is not projected"
							),
						);
					}

					continue;
				}

				let Some(Path_Text) =
					Dep_Table.get("path").and_then(|Each| Each.as_str())
				else {
					continue;
				};

				let Resolved = Normalize_Path(&format!(
					"{}/{}",
					Each_Crate.Directory, Path_Text
				));

				if Member_Directories.contains(&Resolved) {
					let Target_Name = Crates
						.iter()
						.find(|Each| Each.Directory == Resolved)
						.map(|Each| Each.Name.clone())
						.unwrap_or_default();

					Edges.push(super::Model::Crate_Edge {
						From:Each_Crate.Directory.clone(),
						From_Crate:Each_Crate.Name.clone(),
						To:Resolved,
						To_Crate:Target_Name,
						Section:Section.clone(),
						Via:"path".to_string(),
					});
				} else if super::Contract::Is_Internal_Crate_Path(&Resolved) {
					Push(
						&mut Findings,
						super::Contract::Finding_Cargo_Internal_Edge_Invalid,
						&Each_Crate.Manifest,
						&format!(
							"path dependency `{Key}` in [{Section}] points at \
							 `{Resolved}`, which is not a workspace member"
						),
					);
				}
			}
		}
	}

	Edges.sort();

	Edges.dedup();

	Ok((Crates, Workspace_Dependencies, Edges, Findings))
}

fn Walk_Crates(
	Root:&Path,

	Directory:&Path,

	Group:&str,

	Excluded:&[String],

	Crates:&mut Vec<super::Model::Crate>,

	Findings:&mut Vec<super::Model::Finding>,
) {
	let Relative = Workspace_Relative(Root, Directory);

	if Excluded.iter().any(|Each| {
		Relative == *Each || Relative.starts_with(&format!("{Each}/"))
	}) {
		return;
	}

	let Manifest = Directory.join("Cargo.toml");

	if Manifest.is_file() {
		let Manifest_Relative = format!("{Relative}/Cargo.toml");

		match std::fs::read_to_string(&Manifest) {
			Ok(Text) => {
				match toml::from_str::<toml::Value>(&Text) {
					Ok(Value) => {
						let Table = Value.as_table();

						let Own_Workspace = Table
							.map(|Each| Each.contains_key("workspace"))
							.unwrap_or(false);

						if !Own_Workspace {
							match Table
								.and_then(|Each| Each.get("package"))
								.and_then(|Each| Each.as_table())
								.and_then(|Each| Each.get("name"))
								.and_then(|Each| Each.as_str()) {
							Some(Name) => Crates.push(super::Model::Crate {
								Name:Name.to_string(),
								Directory:Relative.clone(),
								Manifest:Manifest_Relative.clone(),
								Group:Group.to_string(),
							}),

							None => Push(
								Findings,

								super::Contract::Finding_Manifest_Unreadable,

								&Manifest_Relative,

								"Cargo.toml has no [package].name",
							),
						}
						}
					},

					Err(Why) => {
						Push(
							Findings,
							super::Contract::Finding_Manifest_Unreadable,
							&Manifest_Relative,
							&format!("parse member manifest: {Why}"),
						)
					},
				}
			},

			Err(Why) => {
				Push(
					Findings,
					super::Contract::Finding_Manifest_Unreadable,
					&Manifest_Relative,
					&format!("read member manifest: {Why}"),
				)
			},
		}
	}

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	let mut Children:Vec<PathBuf> = Entries
		.flatten()
		.map(|Each| Each.path())
		.filter(|Each| Each.is_dir())
		.collect();

	Children.sort();

	for Child in Children {
		let Name =
			Child.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

		if Skip_Directory(Name) {
			continue;
		}

		// A crate may itself be named `Script` or live in a directory whose
		// name is otherwise a source-only convention; only skip such a
		// directory when it is not a crate root.
		if Skip_Source_Directory(Name) && !Child.join("Cargo.toml").is_file() {
			continue;
		}

		Walk_Crates(Root, &Child, Group, Excluded, Crates, Findings);
	}
}

fn Skip_Directory(Name:&str) -> bool {
	matches!(
		Name,
		"node_modules"
			| "Target"
			| "target"
			| "dist"
			| ".git"
			| "Dependency"
			| "Documentation"
			| "Test"
			| "tests"
			| "Fixture"
			| "Fixtures"
	)
}

fn Skip_Source_Directory(Name:&str) -> bool {
	matches!(Name, "Source" | "Configuration" | "Script" | "Scripts")
}

fn Group_Rank(Group:&str) -> u8 { if Group == "Substrate" { 0 } else { 1 } }

fn Dependency_Group_Rank(Group:&str) -> u8 {
	if Group == "Element" { 0 } else { 1 }
}

fn Normalize_Path(Path:&str) -> String {
	let mut Stack:Vec<&str> = Vec::new();

	for Segment in Path.split('/') {
		match Segment {
			"" | "." => {},

			".." => {
				Stack.pop();
			},

			Other => Stack.push(Other),
		}
	}

	Stack.join("/")
}

fn Workspace_Relative(Root:&Path, At:&Path) -> String {
	At.strip_prefix(Root).unwrap_or(At).to_string_lossy().replace('\\', "/")
}

fn Push(
	Findings:&mut Vec<super::Model::Finding>,

	Kind:&str,

	Subject:&str,

	Detail:&str,
) {
	Findings.push(super::Model::Finding {
		Kind:Kind.to_string(),
		Subject:Subject.to_string(),
		Detail:Detail.to_string(),
	});
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
