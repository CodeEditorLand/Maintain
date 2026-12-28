//! # WorkspaceTopology::Render: deterministic projections of the workspace topology
//!
//! ## Contract
//!
//! - `Exports_Value` / `Paths_Value`: the parsed `serde_json` values used by
//!   the drift check and the TypeScript projection.
//! - `Exports_Text` / `Paths_Text`: tab-indented JSON value text spliced into
//!   the owned `package.json` `exports` and `tsconfig*.json`
//!   `compilerOptions.paths` members.
//! - `Alias_Block`: the generated interior of a source-alias block between the
//!   `Contract::Alias_Begin` / `Contract::Alias_End` lines.
//! - `Rust` / `TypeScript`: typed projections of the whole map with the shared
//!   `Hosted::Provenance::Emit` banner.
//!
//! ## Limits
//!
//! - Pure rendering; no file reads or writes. External manifest entries are
//!   never rendered: they stay authored and byte-identical in the manifest.

/// Build the parsed `exports` value of one package from its projected rules.
pub fn Exports_Value(Rules:&[&super::Model::Export_Rule]) -> serde_json::Value {

	let mut Object = serde_json::Map::new();

	for Rule in Rules {
		let Value = if Rule.Types.is_empty() {
			serde_json::Value::String(Rule.Default.clone())
		} else {
			let mut Conditions = serde_json::Map::new();

			Conditions.insert(
				String::from("types"),

				serde_json::Value::String(Rule.Types.clone()),
			);

			Conditions.insert(
				String::from("default"),

				serde_json::Value::String(Rule.Default.clone()),
			);

			serde_json::Value::Object(Conditions)
		};

		Object.insert(Rule.Subpath.clone(), Value);
	}

	serde_json::Value::Object(Object)
}

/// Build the parsed `compilerOptions.paths` value from projected pairs.
pub fn Paths_Value(Pairs:&[(&str, &str)]) -> serde_json::Value {

	let mut Object = serde_json::Map::new();

	for (Specifier, Target) in Pairs {
		Object.insert(
			(*Specifier).to_string(),

			serde_json::Value::Array(vec![serde_json::Value::String(
				(*Target).to_string(),
			)]),
		);
	}

	serde_json::Value::Object(Object)
}

/// Compact declaration-order JSON text of one projected export map, used by
/// the typed TypeScript projection so output never depends on serde_json's
/// map-ordering feature unification.
pub fn Exports_JSON(
	Rules:&[&super::Model::Export_Rule],
) -> Result<String, String> {

	let mut Out = String::from("{");

	for (Index, Rule) in Rules.iter().enumerate() {
		if Index > 0 {
			Out.push(',');
		}

		Out.push_str(&JSON_Quote(&Rule.Subpath)?);

		Out.push(':');

		if Rule.Types.is_empty() {
			Out.push_str(&JSON_Quote(&Rule.Default)?);
		} else {
			Out.push_str("{\"types\":");

			Out.push_str(&JSON_Quote(&Rule.Types)?);

			Out.push_str(",\"default\":");

			Out.push_str(&JSON_Quote(&Rule.Default)?);

			Out.push('}');
		}
	}

	Out.push('}');

	Ok(Out)
}

/// Compact declaration-order JSON text of one projected `paths` map, used by
/// the typed TypeScript projection so output never depends on serde_json's
/// map-ordering feature unification.
pub fn Paths_JSON(Pairs:&[(&str, &str)]) -> Result<String, String> {

	let mut Out = String::from("{");

	for (Index, (Specifier, Target)) in Pairs.iter().enumerate() {
		if Index > 0 {
			Out.push(',');
		}

		Out.push_str(&JSON_Quote(Specifier)?);

		Out.push_str(":[");

		Out.push_str(&JSON_Quote(Target)?);

		Out.push_str("]}");
	}

	Out.push('}');

	Ok(Out)
}

/// Render the `exports` member value text at the given base indentation.
pub fn Exports_Text(
	Rules:&[&super::Model::Export_Rule],

	Base_Indent:usize,
) -> Result<String, String> {

	let Outer = "\t".repeat(Base_Indent);

	let Inner = "\t".repeat(Base_Indent + 1);

	let Deep = "\t".repeat(Base_Indent + 2);

	let mut Out = String::from("{\n");

	for (Index, Rule) in Rules.iter().enumerate() {
		let Comma = if Index + 1 < Rules.len() { "," } else { "" };

		if Rule.Types.is_empty() {
			Out.push_str(&format!(
				"{Inner}{}: {}{Comma}\n",

				JSON_Quote(&Rule.Subpath)?,

				JSON_Quote(&Rule.Default)?
			));
		} else {
			Out.push_str(&format!(
				"{Inner}{}: {{\n{Deep}\"types\": {},\n{Deep}\"default\": {}\n{Inner}}}{Comma}\n",

				JSON_Quote(&Rule.Subpath)?,

				JSON_Quote(&Rule.Types)?,

				JSON_Quote(&Rule.Default)?
			));
		}
	}

	Out.push_str(&Outer);

	Out.push('}');

	Ok(Out)
}

/// Render the `compilerOptions.paths` member value text at the given base
/// indentation.
pub fn Paths_Text(
	Pairs:&[(&str, &str)],

	Base_Indent:usize,
) -> Result<String, String> {

	let Outer = "\t".repeat(Base_Indent);

	let Inner = "\t".repeat(Base_Indent + 1);

	let mut Out = String::from("{\n");

	for (Index, (Specifier, Target)) in Pairs.iter().enumerate() {
		let Comma = if Index + 1 < Pairs.len() { "," } else { "" };

		Out.push_str(&format!(
			"{Inner}{}: [{}]{Comma}\n",

			JSON_Quote(Specifier)?,

			JSON_Quote(Target)?
		));
	}

	Out.push_str(&Outer);

	Out.push('}');

	Ok(Out)
}

/// Render the interior of one source-alias block.
pub fn Alias_Block(
	Rows:&[&super::Model::Source_Alias],
) -> Result<String, String> {

	let mut Out = String::new();

	for Row in Rows {
		let Indent = Row.Indent.as_str();

		let Specifier = JSON_Quote(&Row.Specifier)?;

		let Relative = JSON_Quote(&Row.Relative)?;

		Out.push_str(&format!(
			"{Indent}{Specifier}: fileURLToPath(\n{Indent}\tnew URL({Relative}, import.meta.url),\n{Indent}),\n"
		));
	}

	Ok(Out)
}

/// Render the typed Rust projection.
pub fn Rust(Map:&super::Model::Map) -> Result<String, String> {

	let Generator = Hosted::Provenance::Emit::Generator::New(
		super::Contract::Generator,

		super::Contract::Domain_Version,

		super::Contract::Domain_ID,

		super::Contract::Regen_Command,
	);

	let mut Out = String::new();

	Out.push_str(&Generator.Banner(false));

	if !Out.ends_with('\n') {
		Out.push('\n');
	}

	Out.push_str(
		"//! # WorkspaceTopology: typed workspace topology projection\n\
		 //!\n\
		 //! Projected from the Maintain Build::Resolution::WorkspaceTopology \
		 owner; do not edit by hand.\n\n",
	);

	Out.push_str(
		"/// One npm workspace package.\n\
		 pub struct Package {\n\
		 \tpub Key:&'static str,\n\
		 \tpub Name:&'static str,\n\
		 \tpub Version:&'static str,\n\
		 \tpub Directory:&'static str,\n\
		 \tpub Manifest:&'static str,\n\
		 \tpub Private:bool,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One projected package.json exports entry.\n\
		 pub struct PackageExport {\n\
		 \tpub Package:&'static str,\n\
		 \tpub Subpath:&'static str,\n\
		 \tpub Types:&'static str,\n\
		 \tpub Default:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One projected internal package dependency edge.\n\
		 pub struct PackageDependency {\n\
		 \tpub Package:&'static str,\n\
		 \tpub Group:&'static str,\n\
		 \tpub Name:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One published internal pin kept verbatim.\n\
		 pub struct ExternalPin {\n\
		 \tpub Package:&'static str,\n\
		 \tpub Group:&'static str,\n\
		 \tpub Name:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One projected compilerOptions.paths entry.\n\
		 pub struct TsconfigPath {\n\
		 \tpub File:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 \tpub Target:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One projected source-alias entry.\n\
		 pub struct SourceAlias {\n\
		 \tpub File:&'static str,\n\
		 \tpub Directory:&'static str,\n\
		 \tpub Indent:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 \tpub Target:&'static str,\n\
		 \tpub Relative:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One discovered Cargo workspace member crate.\n\
		 pub struct Crate {\n\
		 \tpub Name:&'static str,\n\
		 \tpub Directory:&'static str,\n\
		 \tpub Manifest:&'static str,\n\
		 \tpub Group:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One projected internal workspace dependency entry.\n\
		 pub struct WorkspaceDependency {\n\
		 \tpub Key:&'static str,\n\
		 \tpub Package:&'static str,\n\
		 \tpub Path:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One internal dependency edge declared by a member crate.\n\
		 pub struct CrateEdge {\n\
		 \tpub From:&'static str,\n\
		 \tpub FromCrate:&'static str,\n\
		 \tpub To:&'static str,\n\
		 \tpub ToCrate:&'static str,\n\
		 \tpub Section:&'static str,\n\
		 \tpub Via:&'static str,\n\
		 }\n\n",
	);

	Out.push_str(
		"/// One generated-artifact location, export, alias and consumer set \
		 handed to the ownership map.\n\
		 pub struct OwnershipInput {\n\
		 \tpub Path:&'static str,\n\
		 \tpub Owner:&'static str,\n\
		 \tpub Crate:&'static str,\n\
		 \tpub Package:&'static str,\n\
		 \tpub ExportSubpath:&'static str,\n\
		 \tpub Alias:&'static str,\n\
		 \tpub Runtime:&'static str,\n\
		 \tpub Kind:&'static str,\n\
		 \tpub Generated:bool,\n\
		 \tpub Consumers:&'static [&'static str],\n\
		 }\n\n",
	);

	Out.push_str(&format!(
		"/// Workspace topology schema tag.\npub const Schema:&str = {};\n\n",

		Rust_Quote(&Map.Schema)?
	));

	Out.push_str(
		"/// Every npm workspace package in topology order.\n\
		 pub static Packages:&[Package] = &[\n",
	);

	for Row in &Map.Packages {
		Out.push_str("\tPackage {\n");

		for (Name, Value) in [
			("Key", Row.Key.as_str()),

			("Name", Row.Name.as_str()),

			("Version", Row.Version.as_str()),

			("Directory", Row.Directory.as_str()),

			("Manifest", Row.Manifest.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str(&format!("\t\tPrivate:{},\n", Row.Private));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every projected package.json exports entry.\n\
		 pub static PackageExports:&[PackageExport] = &[\n",
	);

	for Row in &Map.Exports {
		Out.push_str("\tPackageExport {\n");

		for (Name, Value) in [
			("Package", Row.Package.as_str()),

			("Subpath", Row.Subpath.as_str()),

			("Types", Row.Types.as_str()),

			("Default", Row.Default.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every projected internal package dependency edge.\n\
		 pub static PackageDependencies:&[PackageDependency] = &[\n",
	);

	for Row in &Map.Dependencies {
		Out.push_str("\tPackageDependency {\n");

		for (Name, Value) in [
			("Package", Row.Package.as_str()),

			("Group", Row.Group.as_str()),

			("Name", Row.Name.as_str()),

			("Specifier", Row.Specifier.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every published internal pin kept verbatim.\n\
		 pub static ExternalPins:&[ExternalPin] = &[\n",
	);

	for Row in &Map.Pins {
		Out.push_str("\tExternalPin {\n");

		for (Name, Value) in [
			("Package", Row.Package.as_str()),

			("Group", Row.Group.as_str()),

			("Name", Row.Name.as_str()),

			("Specifier", Row.Specifier.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every projected compilerOptions.paths entry.\n\
		 pub static TsconfigPaths:&[TsconfigPath] = &[\n",
	);

	for Row in &Map.Tsconfig_Paths {
		Out.push_str("\tTsconfigPath {\n");

		for (Name, Value) in [
			("File", Row.File.as_str()),

			("Specifier", Row.Specifier.as_str()),

			("Target", Row.Target.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every projected source-alias entry.\n\
		 pub static SourceAliases:&[SourceAlias] = &[\n",
	);

	for Row in &Map.Source_Aliases {
		Out.push_str("\tSourceAlias {\n");

		for (Name, Value) in [
			("File", Row.File.as_str()),

			("Directory", Row.Directory.as_str()),

			("Indent", Row.Indent.as_str()),

			("Specifier", Row.Specifier.as_str()),

			("Target", Row.Target.as_str()),

			("Relative", Row.Relative.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every discovered Cargo workspace member crate.\n\
		 pub static Crates:&[Crate] = &[\n",
	);

	for Row in &Map.Crates {
		Out.push_str("\tCrate {\n");

		for (Name, Value) in [
			("Name", Row.Name.as_str()),

			("Directory", Row.Directory.as_str()),

			("Manifest", Row.Manifest.as_str()),

			("Group", Row.Group.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every projected internal workspace dependency entry.\n\
		 pub static WorkspaceDependencies:&[WorkspaceDependency] = &[\n",
	);

	for Row in &Map.Workspace_Dependencies {
		Out.push_str("\tWorkspaceDependency {\n");

		for (Name, Value) in [
			("Key", Row.Key.as_str()),

			("Package", Row.Package.as_str()),

			("Path", Row.Path.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every internal dependency edge declared by a member crate.\n\
		 pub static CrateEdges:&[CrateEdge] = &[\n",
	);

	for Row in &Map.Crate_Edges {
		Out.push_str("\tCrateEdge {\n");

		for (Name, Value) in [
			("From", Row.From.as_str()),

			("FromCrate", Row.From_Crate.as_str()),

			("To", Row.To.as_str()),

			("ToCrate", Row.To_Crate.as_str()),

			("Section", Row.Section.as_str()),

			("Via", Row.Via.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/// Every ownership-map input.\n\
		 pub static OwnershipInputs:&[OwnershipInput] = &[\n",
	);

	for Row in &Map.Ownership_Inputs {
		Out.push_str("\tOwnershipInput {\n");

		for (Name, Value) in [
			("Path", Row.Path.as_str()),

			("Owner", Row.Owner.as_str()),

			("Crate", Row.Crate.as_str()),

			("Package", Row.Package.as_str()),

			("ExportSubpath", Row.Export_Subpath.as_str()),

			("Alias", Row.Alias.as_str()),

			("Runtime", Row.Runtime.as_str()),

			("Kind", Row.Kind.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}:{},\n", Rust_Quote(Value)?));
		}

		Out.push_str(&format!("\t\tGenerated:{},\n", Row.Generated));

		Out.push_str(&format!(
			"\t\tConsumers:&{},\n",

			Rust_Array(&Row.Consumers)?
		));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n");

	Ok(Out)
}

/// Render the typed TypeScript projection.
pub fn TypeScript(Map:&super::Model::Map) -> Result<String, String> {

	let Generator = Hosted::Provenance::Emit::Generator::New(
		super::Contract::Generator,

		super::Contract::Domain_Version,

		super::Contract::Domain_ID,

		super::Contract::Regen_Command,
	);

	let mut Out = String::new();

	Out.push_str(&Generator.Banner(false));

	if !Out.ends_with('\n') {
		Out.push('\n');
	}

	Out.push_str(
		"// Typed workspace topology projected from the Maintain \
		 Build::Resolution::WorkspaceTopology owner.\n\n",
	);

	Out.push_str(&format!(
		"export const WorkspaceTopologySchema = {} as const;\n\n",

		JSON_Quote(&Map.Schema)?
	));

	Out.push_str(
		"export interface TopologyPackage {\n\
		 \treadonly Key: string;\n\
		 \treadonly Name: string;\n\
		 \treadonly Version: string;\n\
		 \treadonly Directory: string;\n\
		 \treadonly Manifest: string;\n\
		 \treadonly Private: boolean;\n\
		 }\n\n\
		 export interface TopologyPackageExport {\n\
		 \treadonly Package: string;\n\
		 \treadonly Manifest: string;\n\
		 \treadonly Exports: Record<string, unknown>;\n\
		 }\n\n\
		 export interface TopologyPackageDependency {\n\
		 \treadonly Package: string;\n\
		 \treadonly Manifest: string;\n\
		 \treadonly Group: string;\n\
		 \treadonly Name: string;\n\
		 \treadonly Specifier: string;\n\
		 }\n\n\
		 export interface TopologyExternalPin {\n\
		 \treadonly Package: string;\n\
		 \treadonly Manifest: string;\n\
		 \treadonly Group: string;\n\
		 \treadonly Name: string;\n\
		 \treadonly Specifier: string;\n\
		 }\n\n\
		 export interface TopologyTsconfigPaths {\n\
		 \treadonly File: string;\n\
		 \treadonly Paths: Record<string, readonly string[]>;\n\
		 }\n\n\
		 export interface TopologySourceAliasBlock {\n\
		 \treadonly File: string;\n\
		 \treadonly Directory: string;\n\
		 \treadonly Indent: string;\n\
		 \treadonly BeginMarker: string;\n\
		 \treadonly EndMarker: string;\n\
		 \treadonly Block: string;\n\
		 }\n\n\
		 export interface TopologyWorkspaceDependency {\n\
		 \treadonly Key: string;\n\
		 \treadonly Package: string;\n\
		 \treadonly Path: string;\n\
		 }\n\n\
		 export interface TopologyCrateEdge {\n\
		 \treadonly From: string;\n\
		 \treadonly FromCrate: string;\n\
		 \treadonly To: string;\n\
		 \treadonly ToCrate: string;\n\
		 \treadonly Section: string;\n\
		 \treadonly Via: string;\n\
		 }\n\n\
		 export interface TopologyOwnershipInput {\n\
		 \treadonly Path: string;\n\
		 \treadonly Owner: string;\n\
		 \treadonly Crate: string;\n\
		 \treadonly Package: string;\n\
		 \treadonly ExportSubpath: string;\n\
		 \treadonly Alias: string;\n\
		 \treadonly Runtime: string;\n\
		 \treadonly Kind: string;\n\
		 \treadonly Generated: boolean;\n\
		 \treadonly Consumers: readonly string[];\n\
		 }\n\n",
	);

	Out.push_str(
		"export const TopologyPackages: readonly TopologyPackage[] = [\n",
	);

	for Row in &Map.Packages {
		Out.push_str("\t{\n");

		for (Name, Value) in [
			("Key", Row.Key.as_str()),

			("Name", Row.Name.as_str()),

			("Version", Row.Version.as_str()),

			("Directory", Row.Directory.as_str()),

			("Manifest", Row.Manifest.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str(&format!("\t\tPrivate: {},\n", Row.Private));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const PackageExports: readonly TopologyPackageExport[] = [\n",
	);

	for Package in &Map.Packages {
		let Rules = Map.Exports_Of(&Package.Key);

		if Rules.is_empty() {
			continue;
		}

		let Text = Exports_JSON(&Rules)?;

		Out.push_str("\t{\n");

		Out.push_str(&format!(
			"\t\tPackage: {},\n",

			JSON_Quote(&Package.Name)?
		));

		Out.push_str(&format!(
			"\t\tManifest: {},\n",

			JSON_Quote(&Package.Manifest)?
		));

		Out.push_str(&format!("\t\tExports: {Text},\n"));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const PackageInternalDependencies: readonly TopologyPackageDependency[] = [\n",
	);

	for Row in &Map.Dependencies {
		let Manifest = Map
			.Package(&Row.Package)
			.map(|Each| Each.Manifest.as_str())
			.unwrap_or("");

		Out.push_str("\t{\n");

		for (Name, Value) in [
			("Package", Row.Package.as_str()),

			("Manifest", Manifest),

			("Group", Row.Group.as_str()),

			("Name", Row.Name.as_str()),

			("Specifier", Row.Specifier.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const ExternalPins: readonly TopologyExternalPin[] = [\n",
	);

	for Row in &Map.Pins {
		let Manifest = Map
			.Package(&Row.Package)
			.map(|Each| Each.Manifest.as_str())
			.unwrap_or("");

		Out.push_str("\t{\n");

		for (Name, Value) in [
			("Package", Row.Package.as_str()),

			("Manifest", Manifest),

			("Group", Row.Group.as_str()),

			("Name", Row.Name.as_str()),

			("Specifier", Row.Specifier.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const TsconfigPaths: readonly TopologyTsconfigPaths[] = [\n",
	);

	let mut Files:Vec<String> = Vec::new();

	for Row in &Map.Tsconfig_Paths {
		if !Files.iter().any(|Each| *Each == Row.File) {
			Files.push(Row.File.clone());
		}
	}

	for File in &Files {
		let mut Pairs:Vec<(&str, &str)> = Vec::new();

		for Row in &Map.Tsconfig_Paths {
			if Row.File == *File {
				Pairs.push((Row.Specifier.as_str(), Row.Target.as_str()));
			}
		}

		let Text = Paths_JSON(&Pairs)?;

		Out.push_str("\t{\n");

		Out.push_str(&format!("\t\tFile: {},\n", JSON_Quote(File)?));

		Out.push_str(&format!("\t\tPaths: {Text},\n"));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const SourceAliasBlocks: readonly TopologySourceAliasBlock[] = [\n",
	);

	let mut Block_Files:Vec<String> = Vec::new();

	for Row in &Map.Source_Aliases {
		if !Block_Files.iter().any(|Each| *Each == Row.File) {
			Block_Files.push(Row.File.clone());
		}
	}

	for File in &Block_Files {
		let mut Rows:Vec<&super::Model::Source_Alias> = Vec::new();

		for Row in &Map.Source_Aliases {
			if Row.File == *File {
				Rows.push(Row);
			}
		}

		let First = Rows.first();

		let Directory = First.map(|Each| Each.Directory.as_str()).unwrap_or("");

		let Indent = First.map(|Each| Each.Indent.as_str()).unwrap_or("");

		let Block = Alias_Block(&Rows)?;

		Out.push_str("\t{\n");

		for (Name, Value) in [
			("File", File.as_str()),

			("Directory", Directory),

			("Indent", Indent),

			("BeginMarker", super::Contract::Alias_Begin),

			("EndMarker", super::Contract::Alias_End),

			("Block", Block.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str("export const CargoWorkspaceMembers: readonly string[] = [\n");

	for Row in &Map.Crates {
		Out.push_str(&format!("\t{},\n", JSON_Quote(&Row.Directory)?));
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const CargoWorkspaceDependencies: readonly TopologyWorkspaceDependency[] = [\n",
	);

	for Row in &Map.Workspace_Dependencies {
		Out.push_str("\t{\n");

		for (Name, Value) in [
			("Key", Row.Key.as_str()),

			("Package", Row.Package.as_str()),

			("Path", Row.Path.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str("export const CrateEdges: readonly TopologyCrateEdge[] = [\n");

	for Row in &Map.Crate_Edges {
		Out.push_str("\t{\n");

		for (Name, Value) in [
			("From", Row.From.as_str()),

			("FromCrate", Row.From_Crate.as_str()),

			("To", Row.To.as_str()),

			("ToCrate", Row.To_Crate.as_str()),

			("Section", Row.Section.as_str()),

			("Via", Row.Via.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"export const OwnershipInputs: readonly TopologyOwnershipInput[] = [\n",
	);

	for Row in &Map.Ownership_Inputs {
		Out.push_str("\t{\n");

		for (Name, Value) in [
			("Path", Row.Path.as_str()),

			("Owner", Row.Owner.as_str()),

			("Crate", Row.Crate.as_str()),

			("Package", Row.Package.as_str()),

			("ExportSubpath", Row.Export_Subpath.as_str()),

			("Alias", Row.Alias.as_str()),

			("Runtime", Row.Runtime.as_str()),

			("Kind", Row.Kind.as_str()),
		] {
			Out.push_str(&format!("\t\t{Name}: {},\n", JSON_Quote(Value)?));
		}

		Out.push_str(&format!("\t\tGenerated: {},\n", Row.Generated));

		Out.push_str(&format!(
			"\t\tConsumers: {},\n",

			JSON_Array(&Row.Consumers)?
		));

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n");

	Ok(Out)
}

fn Rust_Quote(Text:&str) -> Result<String, String> { Ok(format!("{Text:?}")) }

fn Rust_Array(Items:&[String]) -> Result<String, String> {

	let mut Parts:Vec<String> = Vec::new();

	for Each in Items {
		Parts.push(Rust_Quote(Each)?);
	}

	Ok(format!("[{}]", Parts.join(", ")))
}

/// Quote one string as a JSON/TypeScript string literal.
pub fn JSON_Quote(Text:&str) -> Result<String, String> {

	serde_json::to_string(Text)
		.map_err(|Why| format!("workspace topology render: {Why}"))
}

fn JSON_Array(Items:&[String]) -> Result<String, String> {

	let mut Parts:Vec<String> = Vec::new();

	for Each in Items {
		Parts.push(JSON_Quote(Each)?);
	}

	Ok(format!("[{}]", Parts.join(", ")))
}
