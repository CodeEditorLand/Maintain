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

		Out.push_str("]");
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
			let _ = write!(
				Out,
				"{Inner}{}: {}{Comma}\n",
				JSON_Quote(&Rule.Subpath)?,
				JSON_Quote(&Rule.Default)?
			);
		} else {
			let _ = write!(
				Out,
				"{Inner}{}: {{\n{Deep}\"types\": {},\n{Deep}\"default\": {}\n{Inner}}}{Comma}\n",
				JSON_Quote(&Rule.Subpath)?,
				JSON_Quote(&Rule.Types)?,
				JSON_Quote(&Rule.Default)?
			);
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

		let _ = write!(
			Out,
			"{Inner}{}: [{}]{Comma}\n",
			JSON_Quote(Specifier)?,
			JSON_Quote(Target)?
		);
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

		let _ = write!(
			Out,
			"{Indent}{Specifier}: fileURLToPath(\n{Indent}\tnew URL({Relative}, import.meta.url),\n{Indent}),\n"
		);
	}

	Ok(Out)
}

/// One projected slice column: prefix-sum starts, raw items for Rust and pool
/// indices for TypeScript.
struct Slice_Data {
	Starts:Vec<u16>,

	Items:Vec<String>,

	Indices:Vec<u16>,
}

/// One projected table column.
enum Data {
	Text(Vec<u16>),

	Bool(Vec<u8>),

	Slice(Slice_Data),
}

/// One projected table: exported name, struct/interface name, column prefix,
/// doc comment and ordered columns.
struct Table {
	Name:&'static str,

	Struct:&'static str,

	Prefix:&'static str,

	Doc:&'static str,

	Fields:Vec<(&'static str, Data)>,
}

/// Intern one string in the shared pool, returning its `u16` index.
fn Intern(
	Pool:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, usize>,

	Text:&str,
) -> u16 {
	if let Some(At) = Seen.get(Text) {
		return u16::try_from(*At).unwrap_or_else(|_| {
			panic!("workspace topology string pool exceeds u16::MAX entries")
		});
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Seen.insert(Text.to_string(), At);

	u16::try_from(At).unwrap_or_else(|_| {
		panic!("workspace topology string pool exceeds u16::MAX entries")
	})
}

fn Text_Column(
	Values:&[String],

	Pool:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, usize>,
) -> Data {
	Data::Text(Values.iter().map(|Each| Intern(Pool, Seen, Each)).collect())
}

fn Bool_Column(Values:&[bool]) -> Data {
	Data::Bool(Values.iter().map(|Each| u8::from(*Each)).collect())
}

fn Slice_Column(
	Values:&[Vec<String>],

	Pool:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, usize>,
) -> Data {
	let mut Starts:Vec<u16> = Vec::with_capacity(Values.len() + 1);

	let mut Items:Vec<String> = Vec::new();

	let mut Indices:Vec<u16> = Vec::new();

	let mut Count:usize = 0;

	Starts.push(0);

	for Each in Values {
		for Item in Each {
			Items.push(Item.clone());

			Indices.push(Intern(Pool, Seen, Item));

			Count += 1;
		}

		Starts.push(u16::try_from(Count).unwrap_or_else(|_| {
			panic!("workspace topology slice exceeds u16::MAX entries")
		}));
	}

	Data::Slice(Slice_Data { Starts, Items, Indices })
}

fn Rust_Array(Out:&mut String, Decl:&str, Values:&[String]) {
	Out.push_str(Decl);

	Out.push_str(" = &[\n");

	for Each in Values {
		Out.push_str("\t");

		Out.push_str(Each);

		Out.push_str(",\n");
	}

	Out.push_str("];\n\n");
}

fn Column_Count(Fields:&[(&'static str, Data)]) -> usize {
	match Fields.first() {
		Some((_, Data::Text(Values))) => Values.len(),

		Some((_, Data::Bool(Values))) => Values.len(),

		Some((_, Data::Slice(Slice))) => Slice.Starts.len().saturating_sub(1),

		None => 0,
	}
}

fn Rust_Table(Out:&mut String, Table:&Table) {
	for (Name, Data) in &Table.Fields {
		match Data {
			Data::Text(Indices) => {
				let Values:Vec<String> =
					Indices.iter().map(ToString::to_string).collect();

				Rust_Array(
					Out,
					&format!(
						"const {}_{}:&[u16]",
						Table.Prefix,
						Name.to_uppercase()
					),
					&Values,
				);
			},

			Data::Bool(Values) => {
				let Values:Vec<String> =
					Values.iter().map(ToString::to_string).collect();

				Rust_Array(
					Out,
					&format!(
						"const {}_{}:&[u8]",
						Table.Prefix,
						Name.to_uppercase()
					),
					&Values,
				);
			},

			Data::Slice(Slice) => {
				let Start_Values:Vec<String> =
					Slice.Starts.iter().map(ToString::to_string).collect();

				Rust_Array(
					Out,
					&format!("const {}_START:&[u16]", Table.Prefix),
					&Start_Values,
				);

				let Item_Values:Vec<String> = Slice
					.Items
					.iter()
					.map(|Each| format!("{Each:?}"))
					.collect();

				Rust_Array(
					Out,
					&format!("static {}_ITEMS:&[&str]", Table.Prefix),
					&Item_Values,
				);

				let _ = write!(
					Out,
					"const fn Slice_{Prefix}(Index:usize) -> &'static [&'static str] {{\n\
\tlet Start = {Prefix}_START[Index] as usize;\n\
\n\
\tlet End = {Prefix}_START[Index + 1] as usize;\n\
\n\
\t{Prefix}_ITEMS.split_at(Start).1.split_at(End - Start).0\n\
}}\n\n",
					Prefix = Table.Prefix,
				);
			},
		}
	}

	let Count = Column_Count(&Table.Fields);

	let _ = write!(
		Out,
		"const fn Build_{Struct}() -> [{Struct}; {Count}] {{\n\
\tlet mut Rows: [{Struct}; {Count}] = [{Struct} {{\n",
		Struct = Table.Struct,
		Count = Count,
	);

	for (Name, Data) in &Table.Fields {
		let Default = match Data {
			Data::Text(_) => "\"\"",

			Data::Bool(_) => "false",

			Data::Slice(_) => "&[]",
		};

		let _ = write!(Out, "\t\t{Name}:{Default},\n");
	}

	let _ = write!(
		Out,
		"}}; {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = {Struct} {{\n",
		Struct = Table.Struct,
		Count = Count,
	);

	for (Name, Data) in &Table.Fields {
		let Expr = match Data {
			Data::Text(_) => {
				format!(
					"Text(STRINGS, {}_{}, Index)",
					Table.Prefix,
					Name.to_uppercase()
				)
			},

			Data::Bool(_) => {
				format!("{}_{}[Index] != 0", Table.Prefix, Name.to_uppercase())
			},

			Data::Slice(_) => {
				format!("Slice_{}(Index)", Table.Prefix)
			},
		};

		let _ = write!(Out, "\t\t\t{Name}:{Expr},\n");
	}

	let _ = write!(
		Out,
		"\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n/// {Doc}\npub static {Name}:&[{Struct}] = &Build_{Struct}();\n\n",
		Doc = Table.Doc,
		Name = Table.Name,
		Struct = Table.Struct,
	);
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
		 }\n\n\
		 /// One projected package.json exports entry.\n\
		 pub struct PackageExport {\n\
		 \tpub Package:&'static str,\n\
		 \tpub Subpath:&'static str,\n\
		 \tpub Types:&'static str,\n\
		 \tpub Default:&'static str,\n\
		 }\n\n\
		 /// One projected internal package dependency edge.\n\
		 pub struct PackageDependency {\n\
		 \tpub Package:&'static str,\n\
		 \tpub Group:&'static str,\n\
		 \tpub Name:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 }\n\n\
		 /// One published internal pin kept verbatim.\n\
		 pub struct ExternalPin {\n\
		 \tpub Package:&'static str,\n\
		 \tpub Group:&'static str,\n\
		 \tpub Name:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 }\n\n\
		 /// One projected compilerOptions.paths entry.\n\
		 pub struct TsconfigPath {\n\
		 \tpub File:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 \tpub Target:&'static str,\n\
		 }\n\n\
		 /// One projected source-alias entry.\n\
		 pub struct SourceAlias {\n\
		 \tpub File:&'static str,\n\
		 \tpub Directory:&'static str,\n\
		 \tpub Indent:&'static str,\n\
		 \tpub Specifier:&'static str,\n\
		 \tpub Target:&'static str,\n\
		 \tpub Relative:&'static str,\n\
		 }\n\n\
		 /// One discovered Cargo workspace member crate.\n\
		 pub struct Crate {\n\
		 \tpub Name:&'static str,\n\
		 \tpub Directory:&'static str,\n\
		 \tpub Manifest:&'static str,\n\
		 \tpub Group:&'static str,\n\
		 }\n\n\
		 /// One projected internal workspace dependency entry.\n\
		 pub struct WorkspaceDependency {\n\
		 \tpub Key:&'static str,\n\
		 \tpub Package:&'static str,\n\
		 \tpub Path:&'static str,\n\
		 }\n\n\
		 /// One internal dependency edge declared by a member crate.\n\
		 pub struct CrateEdge {\n\
		 \tpub From:&'static str,\n\
		 \tpub FromCrate:&'static str,\n\
		 \tpub To:&'static str,\n\
		 \tpub ToCrate:&'static str,\n\
		 \tpub Section:&'static str,\n\
		 \tpub Via:&'static str,\n\
		 }\n\n\
		 /// One generated-artifact location, export, alias and consumer set \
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

	let _ = write!(
		Out,
		"/// Workspace topology schema tag.\npub const Schema:&str = {};\n\n",
		Rust_Quote(&Map.Schema)?
	);

	let mut Pool:Vec<String> = Vec::new();

	let mut Seen:BBTreeMap<String, usize> = BBTreeMap::new();

	let Packages:Vec<(&'static str, Data)> = vec![
		(
			"Key",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Key.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Name",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Version",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Version.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Directory",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Directory.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Manifest",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Manifest.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Private",
			Bool_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Private)
					.collect::<Vec<_>>(),
			),
		),
	];

	let Package_Exports:Vec<(&'static str, Data)> = vec![
		(
			"Package",
			Text_Column(
				&Map.Exports
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Subpath",
			Text_Column(
				&Map.Exports
					.iter()
					.map(|Each| Each.Subpath.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Types",
			Text_Column(
				&Map.Exports
					.iter()
					.map(|Each| Each.Types.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Default",
			Text_Column(
				&Map.Exports
					.iter()
					.map(|Each| Each.Default.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Package_Dependencies:Vec<(&'static str, Data)> = vec![
		(
			"Package",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Group",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Group.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Name",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Specifier",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Specifier.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let External_Pins:Vec<(&'static str, Data)> = vec![
		(
			"Package",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Group",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Group.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Name",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Specifier",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Specifier.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Tsconfig_Paths:Vec<(&'static str, Data)> = vec![
		(
			"File",
			Text_Column(
				&Map.Tsconfig_Paths
					.iter()
					.map(|Each| Each.File.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Specifier",
			Text_Column(
				&Map.Tsconfig_Paths
					.iter()
					.map(|Each| Each.Specifier.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Target",
			Text_Column(
				&Map.Tsconfig_Paths
					.iter()
					.map(|Each| Each.Target.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Source_Aliases:Vec<(&'static str, Data)> = vec![
		(
			"File",
			Text_Column(
				&Map.Source_Aliases
					.iter()
					.map(|Each| Each.File.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Directory",
			Text_Column(
				&Map.Source_Aliases
					.iter()
					.map(|Each| Each.Directory.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Indent",
			Text_Column(
				&Map.Source_Aliases
					.iter()
					.map(|Each| Each.Indent.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Specifier",
			Text_Column(
				&Map.Source_Aliases
					.iter()
					.map(|Each| Each.Specifier.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Target",
			Text_Column(
				&Map.Source_Aliases
					.iter()
					.map(|Each| Each.Target.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Relative",
			Text_Column(
				&Map.Source_Aliases
					.iter()
					.map(|Each| Each.Relative.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Crates:Vec<(&'static str, Data)> = vec![
		(
			"Name",
			Text_Column(
				&Map.Crates
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Directory",
			Text_Column(
				&Map.Crates
					.iter()
					.map(|Each| Each.Directory.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Manifest",
			Text_Column(
				&Map.Crates
					.iter()
					.map(|Each| Each.Manifest.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Group",
			Text_Column(
				&Map.Crates
					.iter()
					.map(|Each| Each.Group.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Workspace_Dependencies:Vec<(&'static str, Data)> = vec![
		(
			"Key",
			Text_Column(
				&Map.Workspace_Dependencies
					.iter()
					.map(|Each| Each.Key.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Package",
			Text_Column(
				&Map.Workspace_Dependencies
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Path",
			Text_Column(
				&Map.Workspace_Dependencies
					.iter()
					.map(|Each| Each.Path.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Crate_Edges:Vec<(&'static str, Data)> = vec![
		(
			"From",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.From.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"FromCrate",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.From_Crate.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"To",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.To.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"ToCrate",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.To_Crate.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Section",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.Section.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Via",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.Via.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Ownership_Inputs:Vec<(&'static str, Data)> = vec![
		(
			"Path",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Path.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Owner",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Owner.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Crate",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Crate.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Package",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"ExportSubpath",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Export_Subpath.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Alias",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Alias.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Runtime",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Runtime.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Kind",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Kind.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Generated",
			Bool_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Generated)
					.collect::<Vec<_>>(),
			),
		),
		(
			"Consumers",
			Slice_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Consumers.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Tables:Vec<Table> = vec![
		Table {
			Name:"Packages",

			Struct:"Package",

			Prefix:"PACKAGE",

			Doc:"Every npm workspace package in topology order.",

			Fields:Packages,
		},
		Table {
			Name:"PackageExports",

			Struct:"PackageExport",

			Prefix:"PACKAGE_EXPORT",

			Doc:"Every projected package.json exports entry.",

			Fields:Package_Exports,
		},
		Table {
			Name:"PackageDependencies",

			Struct:"PackageDependency",

			Prefix:"PACKAGE_DEPENDENCY",

			Doc:"Every projected internal package dependency edge.",

			Fields:Package_Dependencies,
		},
		Table {
			Name:"ExternalPins",

			Struct:"ExternalPin",

			Prefix:"EXTERNAL_PIN",

			Doc:"Every published internal pin kept verbatim.",

			Fields:External_Pins,
		},
		Table {
			Name:"TsconfigPaths",

			Struct:"TsconfigPath",

			Prefix:"TSCONFIG_PATH",

			Doc:"Every projected compilerOptions.paths entry.",

			Fields:Tsconfig_Paths,
		},
		Table {
			Name:"SourceAliases",

			Struct:"SourceAlias",

			Prefix:"SOURCE_ALIAS",

			Doc:"Every projected source-alias entry.",

			Fields:Source_Aliases,
		},
		Table {
			Name:"Crates",

			Struct:"Crate",

			Prefix:"CRATE",

			Doc:"Every discovered Cargo workspace member crate.",

			Fields:Crates,
		},
		Table {
			Name:"WorkspaceDependencies",

			Struct:"WorkspaceDependency",

			Prefix:"WORKSPACE_DEPENDENCY",

			Doc:"Every projected internal workspace dependency entry.",

			Fields:Workspace_Dependencies,
		},
		Table {
			Name:"CrateEdges",

			Struct:"CrateEdge",

			Prefix:"CRATE_EDGE",

			Doc:"Every internal dependency edge declared by a member crate.",

			Fields:Crate_Edges,
		},
		Table {
			Name:"OwnershipInputs",

			Struct:"OwnershipInput",

			Prefix:"OWNERSHIP_INPUT",

			Doc:"Every ownership-map input.",

			Fields:Ownership_Inputs,
		},
	];

	let Pool_Values:Vec<String> = Pool
		.iter()
		.map(|Each| Rust_Quote(Each))
		.collect::<Result<Vec<String>, String>>()?;

	Rust_Array(&mut Out, "const STRINGS:&[&str]", &Pool_Values);

	Out.push_str(
		"const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\
\tPool[Column[Index] as usize]\n\
}\n\n",
	);

	for Each in &Tables {
		Rust_Table(&mut Out, Each);
	}

	Ok(Out)
}

fn Ts_Table(
	Out:&mut String,

	Name:&str,

	Type_Name:&str,

	Fields:&[(&'static str, Data)],
) {
	let mut Types = String::new();

	let mut Decode_Lines = String::new();

	let mut Params = String::new();

	for (Field, Data) in Fields {
		if !Params.is_empty() {
			Params.push_str(", ");
		}

		Params.push_str(*Field);

		if !Types.is_empty() {
			Types.push_str(", ");
		}

		if !Decode_Lines.is_empty() {
			Decode_Lines.push('\n');
		}

		match Data {
			Data::Text(_) => {
				Types.push_str("number");

				let _ = write!(
					Decode_Lines,
					"\t\t{Field}: WorkspaceTopologyStrings[{Field}]!,"
				);
			},

			Data::Bool(_) => {
				Types.push_str("0 | 1");

				let _ = write!(Decode_Lines, "\t\t{Field}: {Field} === 1,");
			},

			Data::Slice(_) => {
				Types.push_str("readonly number[]");

				let _ = write!(
					Decode_Lines,
					"\t\t{Field}: {Field}.map((Each) => WorkspaceTopologyStrings[Each]!),"
				);
			},
		}
	}

	let Count = Column_Count(Fields);

	let _ = write!(
		Out,
		"const {Name}Values: readonly (readonly [{Types}])[] = [\n"
	);

	for Index in 0..Count {
		if Index > 0 {
			Out.push('\n');
		}

		Out.push_str("\t[");

		for (Cell_Index, (_, Data)) in Fields.iter().enumerate() {
			if Cell_Index > 0 {
				Out.push_str(", ");
			}

			match Data {
				Data::Text(Values) => {
					let _ = write!(Out, "{}", Values[Index]);
				},

				Data::Bool(Values) => {
					let _ = write!(Out, "{}", Values[Index]);
				},

				Data::Slice(Slice) => {
					let Start = Slice.Starts[Index] as usize;

					let End = Slice.Starts[Index + 1] as usize;

					Out.push('[');

					for (Item_Index, Value) in
						Slice.Indices[Start..End].iter().enumerate()
					{
						if Item_Index > 0 {
							Out.push_str(", ");
						}

						let _ = write!(Out, "{Value}");
					}

					Out.push(']');
				},
			}
		}

		Out.push_str("],");
	}

	Out.push_str("\n];\n\n");

	let _ = write!(
		Out,
		"const Decode{Type_Name} = (Values: readonly [{Types}]): {Type_Name} => {{\n\tconst [{Params}] = Values;\n\n\treturn {{\n{Decode_Lines}\n\t}};\n}};\n\n"
	);

	let _ = write!(
		Out,
		"export const {Name}: readonly {Type_Name}[] = {Name}Values.map(Decode{Type_Name});\n\n"
	);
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

	let _ = write!(
		Out,
		"export const WorkspaceTopologySchema = {} as const;\n\n",
		JSON_Quote(&Map.Schema)?
	);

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

	let mut Pool:Vec<String> = Vec::new();

	let mut Seen:BBTreeMap<String, usize> = BBTreeMap::new();

	let Packages:Vec<(&'static str, Data)> = vec![
		(
			"Key",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Key.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Name",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Version",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Version.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Directory",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Directory.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Manifest",
			Text_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Manifest.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Private",
			Bool_Column(
				&Map.Packages
					.iter()
					.map(|Each| Each.Private)
					.collect::<Vec<_>>(),
			),
		),
	];

	let Dependencies:Vec<(&'static str, Data)> = vec![
		(
			"Package",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Manifest",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| {
						Map.Package(&Each.Package)
							.map(|Each| Each.Manifest.clone())
							.unwrap_or_default()
					})
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Group",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Group.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Name",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Specifier",
			Text_Column(
				&Map.Dependencies
					.iter()
					.map(|Each| Each.Specifier.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Pins:Vec<(&'static str, Data)> = vec![
		(
			"Package",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Manifest",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| {
						Map.Package(&Each.Package)
							.map(|Each| Each.Manifest.clone())
							.unwrap_or_default()
					})
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Group",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Group.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Name",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Name.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Specifier",
			Text_Column(
				&Map.Pins
					.iter()
					.map(|Each| Each.Specifier.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Workspace_Dependencies:Vec<(&'static str, Data)> = vec![
		(
			"Key",
			Text_Column(
				&Map.Workspace_Dependencies
					.iter()
					.map(|Each| Each.Key.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Package",
			Text_Column(
				&Map.Workspace_Dependencies
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Path",
			Text_Column(
				&Map.Workspace_Dependencies
					.iter()
					.map(|Each| Each.Path.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Crate_Edges:Vec<(&'static str, Data)> = vec![
		(
			"From",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.From.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"FromCrate",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.From_Crate.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"To",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.To.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"ToCrate",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.To_Crate.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Section",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.Section.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Via",
			Text_Column(
				&Map.Crate_Edges
					.iter()
					.map(|Each| Each.Via.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Ownership_Inputs:Vec<(&'static str, Data)> = vec![
		(
			"Path",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Path.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Owner",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Owner.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Crate",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Crate.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Package",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Package.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"ExportSubpath",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Export_Subpath.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Alias",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Alias.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Runtime",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Runtime.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Kind",
			Text_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Kind.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
		(
			"Generated",
			Bool_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Generated)
					.collect::<Vec<_>>(),
			),
		),
		(
			"Consumers",
			Slice_Column(
				&Map.Ownership_Inputs
					.iter()
					.map(|Each| Each.Consumers.clone())
					.collect::<Vec<_>>(),
				&mut Pool,
				&mut Seen,
			),
		),
	];

	let Member_Indices:Vec<String> = Map
		.Crates
		.iter()
		.map(|Each| Intern(&mut Pool, &mut Seen, &Each.Directory).to_string())
		.collect();

	let Pool_Values:Vec<String> = Pool
		.iter()
		.map(|Each| JSON_Quote(Each))
		.collect::<Result<Vec<String>, String>>()?;

	Out.push_str("const WorkspaceTopologyStrings: readonly string[] = [\n");

	for (Index, Each) in Pool_Values.iter().enumerate() {
		if Index > 0 {
			Out.push('\n');
		}

		let _ = write!(Out, "\t{Each},");
	}

	Out.push_str("\n];\n\n");

	Ts_Table(&mut Out, "TopologyPackages", "TopologyPackage", &Packages);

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

		let _ = write!(Out, "\t\tPackage: {},\n", JSON_Quote(&Package.Name)?);

		let _ =
			write!(Out, "\t\tManifest: {},\n", JSON_Quote(&Package.Manifest)?);

		let _ = write!(Out, "\t\tExports: {Text},\n");

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Ts_Table(
		&mut Out,
		"PackageInternalDependencies",
		"TopologyPackageDependency",
		&Dependencies,
	);

	Ts_Table(&mut Out, "ExternalPins", "TopologyExternalPin", &Pins);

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

		let _ = write!(Out, "\t\tFile: {},\n", JSON_Quote(File)?);

		let _ = write!(Out, "\t\tPaths: {Text},\n");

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

		let Block = Alias_Block(&Rows)?;

		Out.push_str("\t{\n");

		for (Name, Value) in [
			("File", File.as_str()),
			("Directory", Directory),
			("Indent", First.map(|Each| Each.Indent.as_str()).unwrap_or("")),
			("BeginMarker", super::Contract::Alias_Begin),
			("EndMarker", super::Contract::Alias_End),
			("Block", Block.as_str()),
		] {
			let _ = write!(Out, "\t\t{Name}: {},\n", JSON_Quote(Value)?);
		}

		Out.push_str("\t},\n");
	}

	Out.push_str("];\n\n");

	Out.push_str("const CargoWorkspaceMemberValues: readonly number[] = [");

	for (Index, Each) in Member_Indices.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(Each);
	}

	Out.push_str("];\n\nexport const CargoWorkspaceMembers: readonly string[] = CargoWorkspaceMemberValues.map((Each) => WorkspaceTopologyStrings[Each]!);\n\n");

	Ts_Table(
		&mut Out,
		"CargoWorkspaceDependencies",
		"TopologyWorkspaceDependency",
		&Workspace_Dependencies,
	);

	Ts_Table(&mut Out, "CrateEdges", "TopologyCrateEdge", &Crate_Edges);

	Ts_Table(
		&mut Out,
		"OwnershipInputs",
		"TopologyOwnershipInput",
		&Ownership_Inputs,
	);

	Ok(Out)
}

fn Rust_Quote(Text:&str) -> Result<String, String> { Ok(format!("{Text:?}")) }

/// Quote one string as a JSON/TypeScript string literal.
pub fn JSON_Quote(Text:&str) -> Result<String, String> {
	serde_json::to_string(Text)
		.map_err(|Why| format!("workspace topology render: {Why}"))
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
