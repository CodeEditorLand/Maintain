//! # Test::Boundary::Boundary::Workspace_Dependency_Hygiene: workspace dependency and formatter-plugin hygiene stay enforced.

/// Workspace dependency hygiene: no member repeats a feature already enabled by
/// its workspace entry, no unreferenced external workspace dependency entry
/// survives, and every Prettier plugin in `prettier.config.js` is declared in
/// the root `package.json` `devDependencies` (and every plugin devDependency is
/// listed in the config). Every Element package with a `type-check` script
/// declares the packages its `tsconfig*.json` `compilerOptions.types` name,
/// and no Element tsconfig configures `ts-node` without a `ts-node` dependency.
#[test]
fn Workspace_Dependency_Hygiene() {

	let Root = crate::Support::Land_Root::Fn();

	let Root_Text =
		std::fs::read_to_string(Root.join("Cargo.toml")).expect("read root Cargo.toml");

	let Root_Manifest:toml::Value =
		toml::from_str(&Root_Text).expect("parse root Cargo.toml");

	let Workspace = Root_Manifest
		.get("workspace")
		.expect("workspace table");

	let Members:Vec<String> = Workspace
		.get("members")
		.and_then(toml::Value::as_array)
		.expect("workspace members")
		.iter()
		.filter_map(toml::Value::as_str)
		.map(str::to_string)
		.collect();

	let Excluded:Vec<String> = Workspace
		.get("exclude")
		.and_then(toml::Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(toml::Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default();

	let Active:Vec<String> = Members
		.into_iter()
		.filter(|Member| {
			!Excluded
				.iter()
				.any(|Each| Member == Each || Member.starts_with(&format!("{Each}/")))
		})
		.collect();

	let Workspace_Dependencies = Workspace
		.get("dependencies")
		.and_then(toml::Value::as_table)
		.expect("workspace dependencies");

	let mut Manifests:Vec<(String, toml::Value)> = Vec::new();

	for Member in &Active {
		let Text = std::fs::read_to_string(Root.join(Member).join("Cargo.toml"))
			.unwrap_or_else(|Why| panic!("read {Member}/Cargo.toml: {Why}"));

		Manifests.push((
			Member.clone(),

			toml::from_str(&Text)
				.unwrap_or_else(|Why| panic!("parse {Member}/Cargo.toml: {Why}")),
		));
	}

	let Duplicates = Duplicate_Features(Workspace_Dependencies, &Manifests);

	assert!(
		Duplicates.is_empty(),

		"member dependencies repeat workspace-enabled features: {Duplicates:?}"
	);

	let Unreferenced = Unreferenced_External(Workspace_Dependencies, &Manifests);

	assert!(
		Unreferenced.is_empty(),

		"external [workspace.dependencies] entries are not referenced by any member: {Unreferenced:?}"
	);

	// Negative controls: a synthetic member repeating a workspace feature and a
	// synthetic external entry nobody references must be reported.
	let Synthetic_Root:toml::Value = toml::from_str(
		"[workspace.dependencies]\ntokio = { version = \"1\", features = [\"rt\"] }\nUnused = { version = \"1\" }\n",
	)
	.expect("synthetic root");

	let Synthetic_Workspace = Synthetic_Root
		.get("workspace")
		.and_then(|Each| Each.get("dependencies"))
		.and_then(toml::Value::as_table)
		.expect("synthetic workspace dependencies");

	let Synthetic_Member:toml::Value = toml::from_str(
		"[dependencies]\ntokio = { workspace = true, features = [\"rt\", \"sync\"] }\n",
	)
	.expect("synthetic member");

	let Synthetic_Manifests =
		vec![(String::from("Synthetic"), Synthetic_Member)];

	let Synthetic_Duplicates =
		Duplicate_Features(Synthetic_Workspace, &Synthetic_Manifests);

	assert!(
		Synthetic_Duplicates
			.iter()
			.any(|Each| Each.contains("Synthetic") && Each.contains("tokio") && Each.contains("rt")),

		"duplicate feature negative control was not detected: {Synthetic_Duplicates:?}"
	);

	let Synthetic_Unreferenced =
		Unreferenced_External(Synthetic_Workspace, &Synthetic_Manifests);

	assert!(
		Synthetic_Unreferenced.iter().any(|Each| Each == "Unused"),

		"unreferenced external workspace entry negative control was not detected: {Synthetic_Unreferenced:?}"
	);

	assert!(
		!Synthetic_Unreferenced.iter().any(|Each| Each == "tokio"),

		"referenced external workspace entry was reported: {Synthetic_Unreferenced:?}"
	);

	let Prettier_Text = std::fs::read_to_string(Root.join("prettier.config.js"))
		.expect("read prettier.config.js");

	let Package:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Root.join("package.json")).expect("read package.json"),
	)
	.expect("parse package.json");

	let Problems = Plugin_Problems(&Prettier_Text, &Package);

	assert!(
		Problems.is_empty(),

		"prettier plugin/devDependency drift: {Problems:?}"
	);

	let Synthetic_Problems = Plugin_Problems(
		"export default { plugins: [\"prettier-plugin-missing\", \"prettier-plugin-present\"] };",

		&serde_json::json!({
			"devDependencies": {
				"prettier-plugin-extra": "1.0.0",
				"prettier-plugin-present": "1.0.0"
			}
		}),
	);

	assert!(
		Synthetic_Problems
			.iter()
			.any(|Each| Each.contains("prettier-plugin-missing")),

		"missing plugin negative control was not detected: {Synthetic_Problems:?}"
	);

	assert!(
		Synthetic_Problems
			.iter()
			.any(|Each| Each.contains("prettier-plugin-extra")),

		"extra plugin devDependency negative control was not detected: {Synthetic_Problems:?}"
	);

	let Type_Problems = Tsconfig_Type_Problems(&Root);

	assert!(
		Type_Problems.is_empty(),

 		"Element tsconfig problems: {Type_Problems:?}"
	);

	let Synthetic_Types = Type_Packages(&[
		String::from("node"),

		String::from("@types/node"),

		String::from("@cloudflare/workers-types/experimental"),

		String::from("astro/client"),
	]);

	assert!(
		Synthetic_Types.contains("@types/node")
			&& Synthetic_Types.contains("@cloudflare/workers-types")
			&& Synthetic_Types.contains("astro"),

		"type package mapping negative control failed: {Synthetic_Types:?}"
	);

	let Synthetic_Config:serde_json::Value = serde_json::json!({
		"compilerOptions": { "types": ["node"] },
		"ts-node": { "esm": true }
	});

	let Empty_Declared:BTreeSet<String> = BTreeSet::new();

	let Synthetic_Tsconfig =
		Tsconfig_Problems("Synthetic", "tsconfig.json", &Synthetic_Config, &Empty_Declared);

	assert!(
		Synthetic_Tsconfig
			.iter()
			.any(|Each| Each.contains("@types/node")),

		"missing types package negative control was not detected: {Synthetic_Tsconfig:?}"
	);

	assert!(
		Synthetic_Tsconfig
			.iter()
			.any(|Each| Each.contains("ts-node")),

		"ts-node without dependency negative control was not detected: {Synthetic_Tsconfig:?}"
	);
}

/// Every dependency table of one manifest (top-level and target-specific).
fn Dependency_Tables(Manifest:&toml::Value) -> Vec<&toml::value::Table> {

	let mut Out:Vec<&toml::value::Table> = Vec::new();

	for Section in ["dependencies", "dev-dependencies", "build-dependencies"] {
		if let Some(Table) = Manifest.get(Section).and_then(toml::Value::as_table) {
			Out.push(Table);
		}

		if let Some(Targets) = Manifest.get("target").and_then(toml::Value::as_table) {
			for (_, Target) in Targets {
				if let Some(Table) = Target.get(Section).and_then(toml::Value::as_table) {
					Out.push(Table);
				}
			}
		}
	}

	Out
}

/// Member `workspace = true` features that the workspace entry already enables.
fn Duplicate_Features(
	Workspace_Dependencies:&toml::value::Table,

	Manifests:&[(String, toml::Value)],
) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for (Member, Manifest) in Manifests {
		for Table in Dependency_Tables(Manifest) {
			for (Key, Spec) in Table {
				let Some(Spec) = Spec.as_table() else {
					continue;
				};

				if Spec.get("workspace").and_then(toml::Value::as_bool) != Some(true) {
					continue;
				}

				let Some(Workspace_Spec) =
					Workspace_Dependencies.get(Key).and_then(toml::Value::as_table)

				else {
					continue;
				};

				let Workspace_Features:BTreeSet<&str> = Workspace_Spec
					.get("features")
					.and_then(toml::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(toml::Value::as_str)
							.collect()
					})
					.unwrap_or_default();

				let Member_Features:BTreeSet<&str> = Spec
					.get("features")
					.and_then(toml::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(toml::Value::as_str)
							.collect()
					})
					.unwrap_or_default();

				let Repeated:Vec<&&str> =
					Member_Features.intersection(&Workspace_Features).collect();

				if !Repeated.is_empty() {
					Out.push(format!(
						"{Member}: `{Key}` repeats workspace feature(s) {Repeated:?}"
					));
				}
			}
		}
	}

	Out
}

/// External `[workspace.dependencies]` entries no member references.
fn Unreferenced_External(
	Workspace_Dependencies:&toml::value::Table,

	Manifests:&[(String, toml::Value)],
) -> Vec<String> {

	let mut Referenced:BTreeSet<String> = BTreeSet::new();

	for (_, Manifest) in Manifests {
		for Table in Dependency_Tables(Manifest) {
			for (Key, Spec) in Table {
				if Spec
					.as_table()
					.and_then(|Each| Each.get("workspace"))
					.and_then(toml::Value::as_bool)

					== Some(true)

				{
					Referenced.insert(Key.clone());
				}
			}
		}
	}

	let mut Out:Vec<String> = Vec::new();

	for (Key, Spec) in Workspace_Dependencies {
		let Internal = Spec
			.as_table()
			.and_then(|Each| Each.get("path"))
			.and_then(toml::Value::as_str)
			.is_some_and(|Path| {
				Path.starts_with("Element/") || Path.starts_with("Substrate/")
			});

		if !Internal && !Referenced.contains(Key) {
			Out.push(Key.clone());
		}
	}

	Out.sort();

	Out
}

/// Prettier config plugins vs root `package.json` `devDependencies` drift.
fn Plugin_Problems(Prettier:&str, Package:&serde_json::Value) -> Vec<String> {

	let mut Problems:Vec<String> = Vec::new();

	let Start = Prettier.find("plugins:").expect("prettier plugins key");

	let Open = Start + Prettier[Start..].find('[').expect("prettier plugins array");

	let Close = Open + Prettier[Open..].find(']').expect("prettier plugins close");

	let Body = &Prettier[Open + 1..Close];

	let mut Plugins:BTreeSet<String> = BTreeSet::new();

	for Line in Body.lines() {
		let Code = Line.split("//").next().unwrap_or("");

		let mut Rest = Code;

		while let Some(First) = Rest.find('"') {
			let After = &Rest[First + 1..];

			let Some(Last) = After.find('"') else {
				break;
			};

			Plugins.insert(After[..Last].to_string());

			Rest = &After[Last + 1..];
		}
	}

	let Dev_Dependencies = Package
		.get("devDependencies")
		.and_then(serde_json::Value::as_object)
		.expect("root package.json devDependencies");

	for Plugin in &Plugins {
		if !Dev_Dependencies.contains_key(Plugin) {
			Problems.push(format!(
				"prettier.config.js plugin `{Plugin}` is not a root devDependency"
			));
		}
	}

	for Name in Dev_Dependencies.keys() {
		if (Name.starts_with("prettier-plugin-")
			|| Name.starts_with("@prettier/plugin-")
			|| Name.starts_with("@ianvs/prettier-plugin-"))

			&& !Plugins.contains(Name)

		{
			Problems.push(format!(
				"root devDependency `{Name}` is not listed in prettier.config.js plugins"
			));
		}
	}

	Problems.sort();

	Problems
}

/// Package names named by `compilerOptions.types` entries.
fn Type_Packages(Types:&[String]) -> BTreeSet<String> {

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Each in Types {
		let Name = match Each.as_str() {
			"node" => String::from("@types/node"),

			Other if Other.starts_with('@') => {
				Other.split('/').take(2).collect::<Vec<_>>().join("/")
			},

			Other => Other
				.split('/')
				.next()
				.unwrap_or(Other)
				.to_string(),
		};

		Out.insert(Name);
	}

	Out
}

/// Element packages whose `tsconfig*.json` types or `ts-node` config are not declared in their manifest.
fn Tsconfig_Type_Problems(Root:&std::path::Path) -> Vec<String> {

	let mut Problems:Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Element")) else {
		return Problems;
	};

	for Entry in Entries.filter_map(Result::ok) {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Ok(Package_Text) = std::fs::read_to_string(Directory.join("package.json"))

		else {
			continue;
		};

		let Ok(Package) = serde_json::from_str::<serde_json::Value>(&Package_Text) else {
			continue;
		};

		let Declared:BTreeSet<String> = [
			"dependencies",

			"devDependencies",

			"optionalDependencies",
		]
		.iter()
		.filter_map(|Section| {
			Package
				.get(*Section)
				.and_then(serde_json::Value::as_object)
		})
		.flat_map(|Table| Table.keys().cloned())
		.collect();

		let Ok(Files) = std::fs::read_dir(&Directory) else {
			continue;
		};

		for File in Files.filter_map(Result::ok) {
			let Path = File.path();

			let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			if !(Name.starts_with("tsconfig") && Name.ends_with(".json")) {
				continue;
			}

			let Ok(Text) = std::fs::read_to_string(&Path) else {
				continue;
			};

			let Ok(Config) = json5::from_str::<serde_json::Value>(&Text) else {
				continue;
			};

 			Problems.extend(Tsconfig_Problems(
 				&Entry.file_name().to_string_lossy(),

 				Name,

 				&Config,

 				&Declared,
 			));
		}
	}

	Problems.sort();

	Problems
}

/// One Element tsconfig's undeclared `compilerOptions.types` packages and `ts-node` config.
fn Tsconfig_Problems(
 	Package:&str,

 	Name:&str,

 	Config:&serde_json::Value,

 	Declared:&BTreeSet<String>,
) -> Vec<String> {

 	let mut Problems:Vec<String> = Vec::new();

 	let Types:Vec<String> = Config
 		.get("compilerOptions")
 		.and_then(|Each| Each.get("types"))
 		.and_then(serde_json::Value::as_array)
 		.map(|Items| {
 			Items
 				.iter()
 				.filter_map(serde_json::Value::as_str)
 				.map(str::to_string)
 				.collect()
 		})
 		.unwrap_or_default();

 	for Needed in Type_Packages(&Types) {
 		if !Declared.contains(&Needed) {
 			Problems.push(format!(
 				"{Package}: `{Name}` types entry needs package `{Needed}` declared in package.json"
 			));
 		}
 	}

 	if Config.get("ts-node").is_some() && !Declared.contains("ts-node") {
 		Problems.push(format!(
 			"{Package}: `{Name}` configures ts-node without a ts-node dependency"
 		));
 	}

 	Problems
}

use std::collections::BTreeSet;
