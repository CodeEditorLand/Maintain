//! # CodegenValueConverters::ValueConverters: project the value-type converters to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::Value::Converter::Table::Rows` through
//!   `Common::Value::Converter::Validate::Fn`, check every row against the
//!   derived Common DTO project (`DeriveDTO::DTO::Derive::Surface::Fn`) and the
//!   pinned upstream TypeScript declaration, render the Rust wire converters
//!   `Element/Common/Configuration/Source/Generated/ValueConverters.rs` and the
//!   TypeScript upstream converters
//!   `Element/Common/TypeScript/Generated/ValueConverters.ts` compatibility
//!   barrel plus its per-family converter modules and shared helper module
//!   under `Element/Common/TypeScript/Generated/ValueConverters/`, write each
//!   only when its bytes differ and `DryRun` is false, and return whether any
//!   file changed.
//! - `MUST` derive every output from `Common::Value::Converter::Table` rows and
//!   the DTO contracts (mechanism: the table read and the DTO project check).
//! - Each generated TypeScript family module is a canonical
//!   `Container<<Family>Kind>` row surface: `<Family>Body` (wire keys kept
//!   verbatim), `<Family>Kind extends Kind`, `<Family> =
//!   Container<<Family>Kind>`, `Create<Family>` and the
//!   `<Family>FromUpstream`/`<Family>ToUpstream` converters mapping upstream VS
//!   Code values <-> Container rows (`Row.Body`).
//! - `MUST` refuse a mapped DTO field the DTO contract does not declare, a DTO
//!   field neither mapped nor defaulted, and an upstream member the pinned
//!   upstream declaration does not declare (mechanism: `Validate_DTO` and
//!   `Validate_Upstream`).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical
//!   converter-row material, renderer identity and producer before rendering; a
//!   hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, missed outputs render concurrently on the bounded ordered
//!   pool, then write through the one write stage in declaration order and
//!   record their pre-render markers on a real run.
//! - After the projections, `CodegenOutput::Output::Prune::Fn` deletes every
//!   file under `Element/Common/TypeScript/Generated/ValueConverters` that is
//!   not `Shared.ts` or a current `{Family}.ts`, so a removed converter family
//!   leaves no stale module behind (a dry run reports it without deleting).
//! - Refuses an invalid table or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Converts field shapes and numeric bases only; semantic validation (range
//!   ordering, URL authority, markdown trust) stays with the DTO and consumer
//!   owners.
//! - Upstream parsing reads the pinned declaration's member names only; it does
//!   not infer transforms, which stay in the authored table.

/// Emit the Rust wire converters and TypeScript upstream converters.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {

	Common::Value::Converter::Validate::Fn().map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("value converters: {Cause}"))
	})?;

	Validate_DTO(LandRoot)?;

	Validate_Upstream(LandRoot)?;

	let Rows = Common::Value::Converter::Table::Rows;

	let Producer = "Maintain Codegen ValueConverters";

	let Material = Emit::Skip::Digest_Rows("value-converter", Rows);

	let mut Jobs: Vec<::CodegenOutput::Output::Batch::Job> = vec![
		::CodegenOutput::Output::Batch::Job {
			At: LandRoot.join(
				"Element/Common/Configuration/Source/Generated/ValueConverters.rs",
			),

			Producer,

			Renderer: "Codegen::Generator::ValueConverters::RenderRust/1",

			Material: Material.clone(),

			Render: Box::new(move || Ok(Render_Rust(Rows).into_bytes())),
		},

		::CodegenOutput::Output::Batch::Job {
			At: LandRoot
				.join("Element/Common/TypeScript/Generated/ValueConverters.ts"),

			Producer,

			Renderer: "Codegen::Generator::ValueConverters::RenderTypeScript/1",

			Material: Material.clone(),

			Render: Box::new(move || Ok(Render_TypeScript(Rows).into_bytes())),
		},

		::CodegenOutput::Output::Batch::Job {
			At: LandRoot.join(
				"Element/Common/TypeScript/Generated/ValueConverters/Shared.ts",
			),

			Producer,

			Renderer: "Codegen::Generator::ValueConverters::RenderTypeScriptShared/1",

			Material: Material.clone(),

			Render: Box::new(|| Ok(Render_TypeScript_Shared().into_bytes())),
		},
	];

	for Row in Rows {
		let Family_Material =
			Emit::Skip::Digest_Material(&[&Material, Row.Family]);

		Jobs.push(::CodegenOutput::Output::Batch::Job {
			At: LandRoot.join(format!(
				"Element/Common/TypeScript/Generated/ValueConverters/{}.ts",

				Row.Family
			)),
			Producer,
			Renderer: "Codegen::Generator::ValueConverters::RenderTypeScriptFamily/1",
			Material: Family_Material,
			Render: Box::new(move || {
				Ok(Render_TypeScript_Family(Row, Rows).into_bytes())
			}),
		});
	}

	let mut Changed =
		::CodegenOutput::Output::Batch::Bytes(LandRoot, DryRun, Jobs)?;

	let mut Keep: Vec<String> = Vec::with_capacity(Rows.len() + 1);

	Keep.push(String::from("Shared.ts"));

	for Row in Rows {
		Keep.push(format!("{}.ts", Row.Family));
	}

	Changed |= ::CodegenOutput::Output::Prune::Fn(
		&LandRoot.join("Element/Common/TypeScript/Generated/ValueConverters"),

		&Keep,

		DryRun,

		"value converters",
	)?;

	Ok(Changed)
}

/// Check every mapped/defaulted DTO field against the derived DTO contract.
fn Validate_DTO(LandRoot: &Path) -> ErrorResultType<()> {

	let Project = ::DeriveDTO::DTO::Derive::Surface::Fn::Fn(LandRoot).map_err(
		|Cause| {
			RuntimeErrorEnum::Manifest(format!(
				"value converters DTO project: {Cause}"
			))
		},
	)?;

	for Row in
		Common::Value::Converter::Table::Rows.iter().filter(|Each| Each.Rust)

	{
		let Family = Project
			.Families
			.iter()
			.find(|Each| Each.Name == Row.DTO_Family)
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: DTO family `{}` is not derived",

					Row.Family, Row.DTO_Family
				))
			})?;

		let Item = Family
			.Items
			.iter()
			.find(|Each| Each.Key == Row.DTO_Key)
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: DTO item `{}::{}` is not derived",

					Row.Family, Row.DTO_Family, Row.DTO_Key
				))
			})?;

		let Declared: Vec<&str> =
			Item.Fields.iter().map(|Each| Each.Rust_Name.as_str()).collect();

		let mut Covered: Vec<&str> = Vec::new();

		for Field in Row.Fields {
			if !Declared.contains(&Field.DTO) {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: DTO field `{}` is not declared by `{}::{}`",

					Row.Family, Field.DTO, Row.DTO_Family, Row.DTO_Key
				)));
			}

			Covered.push(Field.DTO);
		}

		for &(Name, ..) in Row.Defaults {
			if !Declared.contains(&Name) {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: default `{Name}` is not a DTO field of `{}::{}`",

					Row.Family, Row.DTO_Family, Row.DTO_Key
				)));
			}

			Covered.push(Name);
		}

		for Name in Declared {
			if !Covered.contains(&Name) {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: DTO field `{Name}` is neither mapped nor defaulted",

					Row.Family
				)));
			}
		}
	}

	Ok(())
}

/// Check every upstream family and first path segment against the pinned
/// upstream declaration's member names.
fn Validate_Upstream(LandRoot: &Path) -> ErrorResultType<()> {

	for Row in Common::Value::Converter::Table::Rows {
		let Members = Collect_Members(LandRoot, Row.Source, Row.Upstream)?
			.ok_or_else(|| {
				RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: upstream declaration `{}` not found in {}",

					Row.Family, Row.Upstream, Row.Source
				))
			})?;

		for Field in Row.Fields {
			let First = Field.Upstream.split('.').next().unwrap_or("");

			if !Members.iter().any(|Each| Each.as_str() == First) {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"value converter family `{}`: upstream member `{First}` not declared on `{}` in {}",

					Row.Family, Row.Upstream, Row.Source
				)));
			}
		}
	}

	Ok(())
}

/// Collect the member names of one class or interface declaration in a pinned
/// upstream TypeScript file.
fn Collect_Members(
	LandRoot: &Path,

	Relative: &str,

	Name: &str,
) -> ErrorResultType<Option<Vec<String>>> {

	let Path = LandRoot.join(Relative);

	let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!(
			"value converters upstream {}: {Cause}",

			Path.display()
		))
	})?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		&Text,

		&Path.to_string_lossy(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"value converters upstream {}: parse diagnostics",

			Path.display()
		)));
	}

	let mut Found: Option<Vec<String>> = None;

	for Each in &Parsed.program.body {
		match Each {
			Statement::ClassDeclaration(Class) => {
				if Class.id.as_ref().is_some_and(|ID| ID.name.as_str() == Name)

				{
					Found = Some(Class_Members(Class));
				}
			},

			Statement::TSInterfaceDeclaration(Interface) => {
				if Interface.id.name.as_str() == Name {
					Found = Some(Interface_Members(Interface));
				}
			},

			Statement::ExportDeclaration(Export) => {
				match &Export.declaration {
					Declaration::ClassDeclaration(Class) => {
						if Class
							.id
							.as_ref()
							.is_some_and(|ID| ID.name.as_str() == Name)

						{
							Found = Some(Class_Members(Class));
						}
					},

					Declaration::TSInterfaceDeclaration(Interface) => {
						if Interface.id.name.as_str() == Name {
							Found = Some(Interface_Members(Interface));
						}
					},

					Declaration::TSNamespaceDeclaration(Namespace) => {
						if let Some(Inner) =
							Namespace_Members(&Namespace.body, Name)

						{
							Found = Some(Inner);
						}
					},

					_ => {},
				}
			},

			Statement::TSNamespaceDeclaration(Namespace) => {
				if let Some(Inner) = Namespace_Members(&Namespace.body, Name) {
					Found = Some(Inner);
				}
			},

			_ => {},
		}
	}

	Ok(Found)
}

/// Collect a class's property and method (getter) names.
fn Class_Members(
	Class: &Syntactic::TypeScript::Oxc::Ast::ast::Class<'_>,
) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

	for Each in &Class.body.body {
		if let Some(Name) = Key_Name(match Each {
			ClassElement::MethodDefinition(It) => &It.key,

			ClassElement::PropertyDefinition(It) => &It.key,

			_ => continue,
		}) {
			Out.push(Name);
		}
	}

	Out
}

/// Collect an interface's property and method names.
fn Interface_Members(
	Interface: &Syntactic::TypeScript::Oxc::Ast::ast::TSInterfaceDeclaration<
		'_,

	>,
) -> Vec<String> {

	let mut Out: Vec<String> = Vec::new();

	for Each in &Interface.body.body {
		if let Some(Name) = Key_Name(match Each {
			TSSignature::TSPropertySignature(It) => &It.key,

			TSSignature::TSMethodSignature(It) => &It.key,

			_ => continue,
		}) {
			Out.push(Name);
		}
	}

	Out
}

/// Collect an interface declared inside a namespace block.
fn Namespace_Members(
	Body: &Syntactic::TypeScript::Oxc::Ast::ast::TSNamespaceDeclarationBody<'_>,

	Name: &str,
) -> Option<Vec<String>> {

	let Syntactic::TypeScript::Oxc::Ast::ast::TSNamespaceDeclarationBody::TSModuleBlock(Block) =
		Body
	else {
		return None;
	};

	for Each in &Block.body {
		match Each {
			Statement::TSInterfaceDeclaration(Interface) => {
				if Interface.id.name.as_str() == Name {
					return Some(Interface_Members(Interface));
				}
			},

			Statement::ExportDeclaration(Export) => {
				if let Declaration::TSInterfaceDeclaration(Interface) =
					&Export.declaration
				{
					if Interface.id.name.as_str() == Name {
						return Some(Interface_Members(Interface));
					}
				}
			},

			_ => {},
		}
	}

	None
}

/// The static name of a property key, when it has one.
fn Key_Name(
	Key: &Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey<'_>,
) -> Option<String> {

	match Key {
		PropertyKey::StaticIdentifier(ID) => Some(ID.name.to_string()),

		PropertyKey::StaticStringLiteral(Text) => {
			Text.value.as_str().map(str::to_string)
		},

		PropertyKey::StringLiteral(Text) => {
			Text.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

/// The crate-relative DTO type path for one row.
fn DTO_Path(Row: &Common::Value::Converter::Row::ConverterRowRow) -> String {

	Row.DTO_Type.replacen("Common::", "crate::", 1)
}

/// Render the Rust wire converters.
fn Render_Rust(
	Rows: &[Common::Value::Converter::Row::ConverterRowRow],
) -> String {

	let mut Out = String::from(
		"//! # ValueConverters: generated upstream wire converters\n//!\n//! Projected from `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`;\n//! consume through `Common::Generated::ValueConverters`. Do not edit by hand.\n//!\n//! ## Contract\n//!\n//! - `{Family}_FromWire(Value:&Value) -> Option<{DTO}>`: reads the extHost\n//!   wire shape through the table's wire paths and transforms.\n//! - `{Family}_ToWire(From:&{DTO}) -> Value`: writes the extHost wire shape\n//!   back through the inverse transforms.\n//!\n//! ## Limits\n//!\n//! - Converts field shapes and numeric bases only; semantic validation stays\n//!   with the DTO and consumer owners.\n\n",
	);

	Out.push_str(
		"/// Read a dotted JSON path.\nfn Read_Value<'a>(Value:&'a Value, Path:&str) -> Option<&'a Value> {\n\tlet mut Current = Value;\n\n\tfor Segment in Path.split('.') {\n\t\tCurrent = Current.get(Segment)?;\n\t}\n\n\tSome(Current)\n}\n\n",
	);

	Out.push_str(
		"/// Read a required unsigned integer.\nfn Read_Number(Value:&Value, Path:&str) -> Option<u64> {\n\tRead_Value(Value, Path)?.as_u64()\n}\n\n/// Read a required string.\nfn Read_Text<'a>(Value:&'a Value, Path:&str) -> Option<&'a str> {\n\tRead_Value(Value, Path)?.as_str()\n}\n\n/// Read a required boolean.\nfn Read_Boolean(Value:&Value, Path:&str) -> Option<bool> {\n\tRead_Value(Value, Path)?.as_bool()\n}\n\n/// Read an optional non-null JSON value.\nfn Read_Optional_Value(Value:&Value, Path:&str) -> Option<Value> {\n\tRead_Value(Value, Path).filter(|Each| !Each.is_null()).cloned()\n}\n\n/// Read an optional string.\nfn Read_Optional_Text(Value:&Value, Path:&str) -> Option<String> {\n\tRead_Value(Value, Path).and_then(Value::as_str).map(str::to_string)\n}\n\n/// Read an optional boolean.\nfn Read_Optional_Boolean(Value:&Value, Path:&str) -> Option<bool> {\n\tRead_Value(Value, Path).and_then(Value::as_bool)\n}\n\n/// Read an optional unsigned integer.\nfn Read_Optional_Number(Value:&Value, Path:&str) -> Option<u64> {\n\tRead_Value(Value, Path).and_then(Value::as_u64)\n}\n\n",
	);

	Out.push_str(
		"/// Map the upstream `DiagnosticSeverity` to the `IMarkerData` severity.\nfn Severity_ToMarker(From:u32) -> Option<u32> {\n\tmatch From {\n\t\t0 => Some(8),\n\t\t1 => Some(4),\n\t\t2 => Some(2),\n\t\t3 => Some(1),\n\t\t_ => None,\n\t}\n}\n\n/// Map the `IMarkerData` severity back to the upstream `DiagnosticSeverity`.\nfn Severity_FromMarker(From:u32) -> u32 {\n\tmatch From {\n\t\t8 => 0,\n\t\t4 => 1,\n\t\t2 => 2,\n\t\t1 => 3,\n\t\t_ => From,\n\t}\n}\n\n",
	);

	Out.push_str(
		"/// Read a URI string or `URIComponents` object into a URL.\nfn URL_FromWire(Value:&Value) -> Option<Url> {\n\tlet Text = match Value {\n\t\tValue::String(Text) => Text.clone(),\n\n\t\tValue::Object(Object) => {\n\t\t\tif let Some(External) = Object.get(\"external\").and_then(Value::as_str) {\n\t\t\t\tExternal.to_string()\n\t\t\t} else if let Some(Inner) = Object.get(\"value\").and_then(Value::as_str) {\n\t\t\t\tInner.to_string()\n\t\t\t} else {\n\t\t\t\tlet Authority = Object.get(\"authority\").and_then(Value::as_str).unwrap_or(\"\");\n\t\t\t\tlet Path = Object.get(\"path\").and_then(Value::as_str).unwrap_or(\"\");\n\t\t\t\tlet Query = Object.get(\"query\").and_then(Value::as_str).unwrap_or(\"\");\n\t\t\t\tlet Fragment = Object.get(\"fragment\").and_then(Value::as_str).unwrap_or(\"\");\n\t\t\t\tlet Scheme = Object.get(\"scheme\").and_then(Value::as_str).unwrap_or(\"file\");\n\t\t\t\tHosted::URL::Build::Fn(Scheme, Authority, Path, Query, Fragment)\n\t\t\t}\n\t\t},\n\n\t\t_ => return None,\n\t};\n\n\tUrl::parse(&Text).ok()\n}\n\n",
	);

	for Row in Rows.iter().filter(|Each| Each.Rust) {
		let DTO = DTO_Path(Row);

		let _ = write!(
			Out,

			"/// Convert one extHost `{}` wire value into `{}`.\npub fn {}_FromWire(Value:&Value) -> Option<{}> {{\n\tSome({} {{\n",

			Row.Family, DTO, Row.Family, DTO, DTO
		);

		for Field in Row.Fields {
			let _ =
				write!(Out, "\t\t{}:{},\n", Field.DTO, Rust_From_Expr(Field));
		}

		for (Name, _, Default) in Row.Defaults {
			let _ = write!(Out, "\t\t{Name}:{Default},\n");
		}

		Out.push_str("\t})\n}\n\n");

		let _ = write!(
			Out,

			"/// Convert one `{}` DTO into the extHost `{}` wire value.\npub fn {}_ToWire(From:&{}) -> Value {{\n\tlet mut Out = Map::new();\n\n",

			DTO, Row.Family, Row.Family, DTO
		);

		for Field in Row.Fields {
			let _ = write!(Out, "\t{}\n\n", Rust_To_Statement(Field));
		}

		Out.push_str("\tValue::Object(Out)\n}\n\n");
	}

	let _ = write!(
		Out,

		"/// Number of generated wire converter families.\npub const Count:usize = {};\n\n",

		Rows.iter().filter(|Each| Each.Rust).count()
	);

	// No literal round-trip test module is emitted: generated converter schema
	// and freshness are owned by the generator gate and canonical DTO/converter
	// tests.

	Out.push_str("use serde_json::{Map, Value};\n\nuse url::Url;\n");

	Out
}

/// The Rust expression reading one field from the wire value.
fn Rust_From_Expr(
	Field: &Common::Value::Converter::Field::ConverterFieldRow,
) -> String {

	let Path = Field.Wire;

	let Delta = Field.Wire_Transform.Delta();

	match Field.Kind {
		Kind::Number => {
			if Field.Wire_Transform == Transform::Severity {
				format!(
					"Severity_ToMarker(u32::try_from(Read_Number(Value, \"{Path}\")?).ok()?)?"
				)
			} else {
				format!(
					"u32::try_from(Read_Number(Value, \"{Path}\")?.saturating_add_signed({Delta}i64)).ok()?"
				)
			}
		},

		Kind::Text => format!("Read_Text(Value, \"{Path}\")?.to_string()"),

		Kind::Boolean => format!("Read_Boolean(Value, \"{Path}\")?"),

		Kind::Opaque => format!("Read_Value(Value, \"{Path}\")?.clone()"),

		Kind::OptionalText => format!("Read_Optional_Text(Value, \"{Path}\")"),

		Kind::OptionalBoolean => {
			format!("Read_Optional_Boolean(Value, \"{Path}\")")
		},

		Kind::OptionalNumber => {
			format!(
				"Read_Optional_Number(Value, \"{Path}\").and_then(|Each| u32::try_from(Each.saturating_add_signed({Delta}i64)).ok())"
			)
		},

		Kind::OptionalOpaque => {
			format!("Read_Optional_Value(Value, \"{Path}\")")
		},

		Kind::OptionalRecord | Kind::OptionalNumberList => {
			format!(
				"Read_Optional_Value(Value, \"{Path}\").and_then(|Each| serde_json::from_value(Each).ok())"
			)
		},

		Kind::Range => {
			format!("Range_FromWire(Read_Value(Value, \"{Path}\")?)?")
		},

		Kind::Url => format!("URL_FromWire(Read_Value(Value, \"{Path}\")?)?"),
	}
}

/// The Rust statements writing one field into the wire map.
fn Rust_To_Statement(
	Field: &Common::Value::Converter::Field::ConverterFieldRow,
) -> String {

	let Path = Field.Wire;

	let Reverse = -Field.Wire_Transform.Delta();

	match Field.Kind {
		Kind::Number => {
			if Field.Wire_Transform == Transform::Severity {
				format!(
					"Out.insert(\"{Path}\".to_string(), Value::from(Severity_FromMarker(From.{})));",

					Field.DTO
				)
			} else {
				format!(
					"Out.insert(\"{Path}\".to_string(), Value::from(From.{}.saturating_add_signed({Reverse}i32)));",

					Field.DTO
				)
			}
		},

		Kind::Text => {
			format!(
				"Out.insert(\"{Path}\".to_string(), Value::String(From.{}.clone()));",

				Field.DTO
			)
		},

		Kind::Boolean => {
			format!(
				"Out.insert(\"{Path}\".to_string(), Value::Bool(From.{}));",

				Field.DTO
			)
		},

		Kind::Opaque => {
			format!(
				"Out.insert(\"{Path}\".to_string(), From.{}.clone());",

				Field.DTO
			)
		},

		Kind::OptionalText => {
			format!(
				"if let Some(Each) = &From.{} {{ Out.insert(\"{Path}\".to_string(), Value::String(Each.clone())); }}",

				Field.DTO
			)
		},

		Kind::OptionalBoolean => {
			format!(
				"if let Some(Each) = &From.{} {{ Out.insert(\"{Path}\".to_string(), Value::Bool(*Each)); }}",

				Field.DTO
			)
		},

		Kind::OptionalNumber => {
			format!(
				"if let Some(Each) = From.{} {{ Out.insert(\"{Path}\".to_string(), Value::from(Each.saturating_add_signed({Reverse}i32))); }}",

				Field.DTO
			)
		},

		Kind::OptionalOpaque => {
			format!(
				"if let Some(Each) = &From.{} {{ Out.insert(\"{Path}\".to_string(), Each.clone()); }}",

				Field.DTO
			)
		},

		Kind::OptionalRecord | Kind::OptionalNumberList => {
			format!(
				"if let Some(Each) = &From.{} {{ Out.insert(\"{Path}\".to_string(), serde_json::to_value(Each).unwrap_or(Value::Null)); }}",

				Field.DTO
			)
		},

		Kind::Range => {
			format!(
				"Out.insert(\"{Path}\".to_string(), Range_ToWire(&From.{}));",

				Field.DTO
			)
		},

		Kind::Url => {
			format!(
				"Out.insert(\"{Path}\".to_string(), Value::String(From.{}.to_string()));",

				Field.DTO
			)
		},
	}
}

/// Render the shared helper module imported by the per-family converter
/// modules.
fn Render_TypeScript_Shared() -> String {

	let mut Out = String::from(
		"/**\n * # ValueConverters/Shared: generated shared helpers for the upstream VS Code value converters\n *\n * Projected from `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`.\n * Do not edit by hand. Family modules import these helpers; the main `ValueConverters.ts`\n * projection re-exports the family modules.\n */\n\n",
	);

	Out.push_str(
		"const ReadPath = (Value: any, Path: string): any => {\n\tlet Current = Value;\n\n\tfor (const Segment of Path.split(\".\")) {\n\t\tif (Current === null || Current === undefined || typeof Current !== \"object\") {\n\t\t\treturn undefined;\n\t\t}\n\n\t\tif (Object.prototype.hasOwnProperty.call(Current, Segment)) {\n\t\t\tCurrent = Current[Segment];\n\t\t} else if (Object.prototype.hasOwnProperty.call(Current, `_${Segment}`)) {\n\t\t\tCurrent = Current[`_${Segment}`];\n\t\t} else {\n\t\t\treturn undefined;\n\t\t}\n\t}\n\n\treturn Current;\n};\n\nconst SetPath = (Target: any, Path: string, Value: any): void => {\n\tconst Segments = Path.split(\".\");\n\n\tlet Current = Target;\n\n\tfor (let Index = 0; Index < Segments.length - 1; Index++) {\n\t\tconst Segment = Segments[Index]!;\n\n\t\tif (Current[Segment] === null || typeof Current[Segment] !== \"object\") {\n\t\t\tCurrent[Segment] = {};\n\t\t}\n\n\t\tCurrent = Current[Segment];\n\t}\n\n\tCurrent[Segments[Segments.length - 1]!] = Value;\n};\n\nconst ReadNumber = (Value: any, Path: string): number | undefined => {\n\tconst Raw = ReadPath(Value, Path);\n\n\treturn typeof Raw === \"number\" && Number.isFinite(Raw) ? Raw : undefined;\n};\n\nconst ReadText = (Value: any, Path: string): string | undefined => {\n\tconst Raw = ReadPath(Value, Path);\n\n\treturn typeof Raw === \"string\" ? Raw : undefined;\n};\n\nconst ReadBoolean = (Value: any, Path: string): boolean | undefined => {\n\tconst Raw = ReadPath(Value, Path);\n\n\treturn typeof Raw === \"boolean\" ? Raw : undefined;\n};\n\nconst ReadValue = (Value: any, Path: string): any | undefined => {\n\tconst Raw = ReadPath(Value, Path);\n\n\treturn Raw === null || Raw === undefined ? undefined : Raw;\n};\n\nconst ReadURI = (Value: any, Path: string): string | undefined => {\n\tconst Raw = ReadPath(Value, Path);\n\n\tif (typeof Raw === \"string\") return Raw;\n\n\tif (Raw !== null && Raw !== undefined && typeof Raw === \"object\" && typeof Raw.toString === \"function\" && Raw.toString !== Object.prototype.toString) {\n\t\tconst Text = Raw.toString();\n\n\t\treturn typeof Text === \"string\" && Text.length > 0 ? Text : undefined;\n\t}\n\n\treturn undefined;\n};\n\nconst SeverityToMarker = (From: number): number | undefined => {\n\tswitch (From) {\n\t\tcase 0:\n\t\t\treturn 8;\n\t\tcase 1:\n\t\t\treturn 4;\n\t\tcase 2:\n\t\t\treturn 2;\n\t\tcase 3:\n\t\t\treturn 1;\n\t\tdefault:\n\t\t\treturn undefined;\n\t}\n};\n\nconst SeverityFromMarker = (From: number): number => {\n\tswitch (From) {\n\t\tcase 8:\n\t\t\treturn 0;\n\t\tcase 4:\n\t\t\treturn 1;\n\t\tcase 2:\n\t\t\treturn 2;\n\t\tcase 1:\n\t\t\treturn 3;\n\t\tdefault:\n\t\t\treturn From;\n\t}\n};\n\n",
	);

	for Name in [
		"ReadPath",

		"SetPath",

		"ReadNumber",

		"ReadText",

		"ReadBoolean",

		"ReadValue",

		"ReadURI",

		"SeverityToMarker",

		"SeverityFromMarker",
	] {
		Out = Out.replace(
			&format!("const {Name} = "),

			&format!("export const {Name} = "),
		);
	}

	Out
}

/// The Container Body field type and optionality for one DTO value kind.
fn TS_Body_Type(Kind: Kind) -> (&'static str, bool) {

	match Kind {
		Kind::Number | Kind::OptionalNumber => ("number", Kind.Is_Optional()),

		Kind::Text | Kind::OptionalText | Kind::Url => {
			("string", Kind.Is_Optional())
		},

		Kind::Boolean | Kind::OptionalBoolean => {
			("boolean", Kind.Is_Optional())
		},

		Kind::Opaque | Kind::OptionalOpaque => ("unknown", Kind.Is_Optional()),

		Kind::OptionalRecord => ("Readonly<Record<string, unknown>>", true),

		Kind::OptionalNumberList => ("readonly number[]", true),

		Kind::Range => ("Range", false),
	}
}

/// Render the canonical Container Body interface for one converter family.
fn Render_TypeScript_Row_Body(
	Row: &Common::Value::Converter::Row::ConverterRowRow,
) -> String {

	let mut Out = format!("export interface {}Body {{\n", Row.Family);

	for Field in Row.Fields {
		let (ErrorResultType, Optional) = TS_Body_Type(Field.Kind);

		let Mark = if Optional { "?" } else { "" };

		Out.push_str(&format!("\treadonly {}{Mark}: {ErrorResultType};\n", Field.Wire));
	}

	for (_, Wire, Default) in Row.Defaults {
		let (ErrorResultType, Optional) = if *Default == "None" {
			("unknown", true)
		} else if Default.parse::<i64>().is_ok() {
			("number", false)
		} else {
			("unknown", true)
		};

		let Mark = if Optional { "?" } else { "" };

		Out.push_str(&format!("\treadonly {Wire}{Mark}: {ErrorResultType};\n"));
	}

	Out.push_str("}\n\n");

	Out
}

/// Render one converter family module re-exported by the main projection.
fn Render_TypeScript_Family(
	Row: &Common::Value::Converter::Row::ConverterRowRow,

	Rows: &[Common::Value::Converter::Row::ConverterRowRow],
) -> String {

	let Row_Body = Render_TypeScript_Row_Body(Row);

	let mut Body = String::new();

	let _ = write!(
		Body,

		"export const {}FromUpstream = (Value: unknown): {} | undefined => {{\n\tif (Value === null || Value === undefined || typeof Value !== \"object\") return undefined;\n\n\tconst Out: Record<string, unknown> = {{}};\n\n",

		Row.Family, Row.Family
	);

	for Field in Row.Fields {
		Body.push_str(&TypeScript_From(Field));
	}

	for (_, Wire, Default) in Row.Defaults {
		if *Default == "None" {
			continue;
		}

		let _ = write!(Body, "\tOut[\"{Wire}\"] = {Default};\n\n");
	}

	let _ = write!(
		Body,

		"\treturn Create{}(\"{}\", Out as unknown as {}Body);\n}};\n\n",

		Row.Family, Row.Family, Row.Family
	);

	let _ = write!(
		Body,

		"export const {}ToUpstream = (Row: {}): unknown => {{\n\tconst Value = Row.Body as unknown as Record<string, unknown>;\n\n\tconst Out: Record<string, unknown> = {{}};\n\n",

		Row.Family, Row.Family
	);

	for Field in Row.Fields {
		Body.push_str(&TypeScript_To(Field));
	}

	Body.push_str("\treturn Out;\n};\n\n");

	let mut Out = String::from(format!(
		"/**\n * # ValueConverters/{}: generated upstream VS Code {} value converters\n *\n * Projected from `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`.\n * Do not edit by hand. The main `ValueConverters.ts` projection re-exports this module.\n * Canonical Container<{}Kind> rows: NoticeID + Body; flat wire JSON maps to Body.\n */\n\n",

		Row.Family, Row.Family, Row.Family
	));

	Out.push_str(Generator::Projection::TS_Container_Import);

	Out.push_str(&Row_Body);

	let _ = write!(
		Out,

		"export interface {}Kind extends Kind {{\n\treadonly Body: {}Body;\n\treadonly Name: \"{}\";\n\treadonly Facets: NoFacets;\n}}\n\n",

		Row.Family, Row.Family, Row.Family
	);

	let _ = write!(
		Out,

		"export type {} = Container<{}Kind>;\n\n",

		Row.Family, Row.Family
	);

	let _ = write!(
		Out,

		"export const Create{} = (NoticeID: NoticeID, Body: {}Body, Slots: ContainerSlots<{}Kind> = {{}}): {} => CreateContainer<{}Kind>(NoticeID, Body, Slots);\n\n",

		Row.Family, Row.Family, Row.Family, Row.Family, Row.Family
	);

	let Helpers = [
		"ReadPath",

		"SetPath",

		"ReadNumber",

		"ReadText",

		"ReadBoolean",

		"ReadValue",

		"ReadURI",

		"SeverityToMarker",

		"SeverityFromMarker",
	];

	let Used_Helpers: Vec<&str> = Helpers
		.iter()
		.copied()
		.filter(|Name| Body.contains(&format!("{Name}(")))
		.collect();

	if !Used_Helpers.is_empty() {
		let _ = write!(
			Out,

			"import {{ {} }} from \"./Shared.js\";\n\n",

			Used_Helpers.join(", ")
		);
	}

	for Other in Rows {
		if Other.Family == Row.Family {
			continue;
		}

		let mut Names: Vec<String> = Vec::new();

		if Body.contains(&format!("{}FromUpstream(", Other.Family)) {
			Names.push(format!("{}FromUpstream", Other.Family));
		}

		if Body.contains(&format!("{}ToUpstream(", Other.Family)) {
			Names.push(format!("{}ToUpstream", Other.Family));
		}

		if Row_Body.contains(&format!(": {};", Other.Family)) {
			Names.push(format!("type {}", Other.Family));
		}

		if !Names.is_empty() {
			let _ = write!(
				Out,

				"import {{ {} }} from \"./{}.js\";\n\n",

				Names.join(", "),

				Other.Family
			);
		}
	}

	Out.push_str(&Body);

	Out
}

/// Render the compatibility barrel re-exporting every converter family module.
fn Render_TypeScript(
	Rows: &[Common::Value::Converter::Row::ConverterRowRow],
) -> String {

	let mut Out = String::from(
		"/**\n * # ValueConverters: generated upstream VS Code value converters\n *\n * Projected from `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`.\n * Consume through `@codeeditorland/common/Generated/ValueConverters.js`. Do not edit by hand.\n *\n * ## Contract\n *\n * - `{Family}FromUpstream(Value)` reads a VS Code value (a class instance or\n *   plain object) into a canonical `Container<{Family}Kind>` row whose Body is\n *   the Land DTO wire shape; each family lives in its own\n *   `ValueConverters/<Family>.ts` module re-exported here.\n * - `{Family}ToUpstream(Row)` writes a `Container<{Family}Kind>` row back into\n *   the upstream VS Code value shape.\n * - Consumers that need one family import its module directly (for example\n *   `@codeeditorland/common/Generated/ValueConverters/Selection.js`).\n *\n * ## Limits\n *\n * - Converts field shapes and numeric bases only; semantic validation stays\n *   with the DTO and consumer owners.\n */\n\n",
	);

	for Row in Rows {
		let _ = write!(
			Out,

			"export * from \"./ValueConverters/{}.js\";\n\n",

			Row.Family
		);
	}

	Out
}

/// The TypeScript statements converting one field from upstream to DTO.
fn TypeScript_From(
	Field: &Common::Value::Converter::Field::ConverterFieldRow,
) -> String {

	let Upstream = Field.Upstream;

	let Wire = Field.Wire;

	let DTO = TS_Var(Field.DTO);

	let Delta = Field.Transform.Delta();

	let Read = match Field.Kind {
		Kind::Number | Kind::OptionalNumber => {
			format!("ReadNumber(Value, \"{Upstream}\")")
		},

		Kind::Text | Kind::OptionalText | Kind::Url => {
			format!("ReadText(Value, \"{Upstream}\")")
		},

		Kind::Boolean | Kind::OptionalBoolean => {
			format!("ReadBoolean(Value, \"{Upstream}\")")
		},

		Kind::Range => {
			format!("RangeFromUpstream(ReadPath(Value, \"{Upstream}\"))")
		},

		_ => format!("ReadValue(Value, \"{Upstream}\")"),
	};

	if Field.Kind.Is_Optional() {
		let Assign = match Field.Kind {
			Kind::OptionalNumber => {
				if Field.Transform == Transform::Severity {
					format!(
						"if ({DTO} !== undefined) {{ const Mapped = SeverityToMarker({DTO}); if (Mapped !== undefined) Out[\"{Wire}\"] = Mapped; }}"
					)
				} else {
					format!(
						"if ({DTO} !== undefined) Out[\"{Wire}\"] = {DTO} + {Delta};"
					)
				}
			},

			_ => format!("if ({DTO} !== undefined) Out[\"{Wire}\"] = {DTO};"),
		};

		format!("\tconst {DTO} = {Read};\n\n\t{Assign}\n\n")
	} else if Field.Kind == Kind::Url {
		format!(
			"\tconst URI = ReadURI(Value, \"{Upstream}\");\n\n\tif (URI === undefined) return undefined;\n\n\tOut[\"{Wire}\"] = URI;\n\n"
		)
	} else {
		let Assign = match Field.Kind {
			Kind::Number => {
				if Field.Transform == Transform::Severity {
					format!(
						"const Mapped = SeverityToMarker({DTO});\n\n\tif (Mapped === undefined) return undefined;\n\n\tOut[\"{Wire}\"] = Mapped;"
					)
				} else {
					format!("Out[\"{Wire}\"] = {DTO} + {Delta};")
				}
			},

			Kind::Url => {
				format!(
					"const URI = ReadURI(Value, \"{Upstream}\");\n\n\tif (URI === undefined) return undefined;\n\n\tOut[\"{Wire}\"] = URI;"
				)
			},

			_ => format!("Out[\"{Wire}\"] = {DTO};"),
		};

		format!(
			"\tconst {DTO} = {Read};\n\n\tif ({DTO} === undefined) return undefined;\n\n\t{Assign}\n\n"
		)
	}
}

/// The generated TypeScript local name for a DTO field: `Value` is reserved
/// for the converter parameter.
fn TS_Var(Name: &str) -> String {

	match Name {
		"Value" => String::from("Value_"),

		_ => Name.to_string(),
	}
}

/// The TypeScript statements converting one field from DTO to upstream.
fn TypeScript_To(
	Field: &Common::Value::Converter::Field::ConverterFieldRow,
) -> String {

	let Upstream = Field.Upstream;

	let Wire = Field.Wire;

	let Reverse = -Field.Transform.Delta();

	let Read = match Field.Kind {
		Kind::Number | Kind::OptionalNumber => {
			format!("ReadNumber(Value, \"{Wire}\")")
		},

		Kind::Text | Kind::OptionalText | Kind::Url => {
			format!("ReadText(Value, \"{Wire}\")")
		},

		Kind::Boolean | Kind::OptionalBoolean => {
			format!("ReadBoolean(Value, \"{Wire}\")")
		},

		Kind::Range => {
			format!("RangeToUpstream(ReadPath(Value, \"{Wire}\"))")
		},

		_ => format!("ReadValue(Value, \"{Wire}\")"),
	};

	let Name = format!("Field_{}", Field.DTO);

	if Field.Kind.Is_Optional() {
		let Assign = match Field.Kind {
			Kind::OptionalNumber => {
				if Field.Transform == Transform::Severity {
					format!(
						"if ({Name} !== undefined) SetPath(Out, \"{Upstream}\", SeverityFromMarker({Name}));"
					)
				} else {
					format!(
						"if ({Name} !== undefined) SetPath(Out, \"{Upstream}\", {Name} + {Reverse});"
					)
				}
			},

			_ => {
				format!(
					"if ({Name} !== undefined) SetPath(Out, \"{Upstream}\", {Name});"
				)
			},
		};

		format!("\tconst {Name} = {Read};\n\n\t{Assign}\n\n")
	} else {
		let Assign = match Field.Kind {
			Kind::Number => {
				if Field.Transform == Transform::Severity {
					format!(
						"SetPath(Out, \"{Upstream}\", SeverityFromMarker({Name}));"
					)
				} else {
					format!("SetPath(Out, \"{Upstream}\", {Name} + {Reverse});")
				}
			},

			_ => format!("SetPath(Out, \"{Upstream}\", {Name});"),
		};

		format!(
			"\tconst {Name} = {Read};\n\n\tif ({Name} === undefined) return undefined;\n\n\t{Assign}\n\n"
		)
	}
}

use std::{fmt::Write as _, path::Path};

use Syntactic::TypeScript::Oxc::Ast::ast::{
	ClassElement,
	Declaration,
	PropertyKey,
	Statement,
	TSSignature,
};

use Common::Value::Converter::{
	Kind::ConverterKindEnum as Kind,
	Transform::ConverterTransform as Transform,
};

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
