//! # Contract::Facts: authored cross-language schema and drift-pin checkers
//!
//! ## Contract
//!
//! - `Types()` is the one authored schema/IDL: the StatusBar, SourceControl and
//!   Storage contract types with their wire names, optionality, aliases and
//!   authoritative `Pins`. It lives in typed Rust, not JSON.
//! - `Schema_Canonical` renders the deterministic schema text whose SHA-256 is
//!   the provenance digest stamped into both generated artifacts and the
//!   fingerprint; `Schema_Digest` returns that digest.
//! - `Validate_Schema` rejects duplicate names, non-camelCase wire names, alias
//!   collisions, unknown kinds, unresolved refs and malformed type expressions.
//! - `Check_Pins` re-reads every pinned authoritative source and reports one
//!   pass/error `CheckRow` per pin: upstream TypeScript interfaces/tuples,
//!   Mountain emitted payload keys and Common Rust DTO structs.
//!
//! ## Limits
//!
//! - The pin parsers are narrow on purpose: they read the exact declaration
//!   shapes the schema pins (`export interface`, `export type X = [`,
//!   `json!({...})` payloads, `pub struct Struct`). A pin that no longer
//!   matches its shape is reported as drift, never silently skipped.
//! - `json` slots are opaque JSON owned by other codecs; pins only require that
//!   the schema marks them `json`.

use std::path::Path;

use super::Model::{Field, Pin, Type_Def, Type_Expr};
use crate::Tools::Derive::CheckRow;

/// Authored schema module named by generated provenance headers.
pub const Schema_Source:&str =
	"Element/Maintain/Configuration/Source/Contract/Facts.rs";

/// Authoritative inputs, in fingerprint order. The schema itself is typed
/// Rust (`Types()`), so its canonical digest enters the fingerprint separately.
pub const Inputs:&[&str] = &[
	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	"Dependency/Microsoft/Dependency/Editor/src/vs/platform/accessibility/common/accessibility.ts",
	"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs",
	"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
];

fn Primitive(Name:&str) -> Type_Expr { Type_Expr::Primitive(Name.to_string()) }

fn Reference(Name:&str) -> Type_Expr { Type_Expr::Ref { Ref:Name.to_string() } }

fn Array_Of(Inner:Type_Expr) -> Type_Expr {
	Type_Expr::Array { Array:Box::new(Inner) }
}

fn Field_(Name:&str, Type:Type_Expr) -> Field {
	Field {
		Name:Name.to_string(),

		Type,

		Optional:false,

		Nullable:false,

		Alias:Vec::new(),

		Doc:String::new(),
	}
}

fn Optional_(Name:&str, Type:Type_Expr) -> Field {
	Field { Optional:true, ..Field_(Name, Type) }
}

fn Nullable_(Name:&str, Type:Type_Expr) -> Field {
	Field { Optional:true, Nullable:true, ..Field_(Name, Type) }
}

fn Documented(mut Field:Field, Doc:&str) -> Field {
	Field.Doc = Doc.to_string();

	Field
}

fn Alias_(mut Field:Field, Aliases:&[&str]) -> Field {
	Field.Alias = Aliases.iter().map(|Each| (*Each).to_string()).collect();

	Field
}

fn Pin_Of(Kind:&str, File:&str, Name:&str, Anchor:&str) -> Pin {
	Pin {
		Kind:Kind.to_string(),

		File:File.to_string(),

		Name:Name.to_string(),

		Anchor:Anchor.to_string(),
	}
}

fn Upstream_Pin(Name:&str) -> Pin {
	Pin_Of(
		"upstream-type",
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
		Name,
		"",
	)
}

fn Upstream_Tuple_Pin(Name:&str) -> Pin {
	Pin_Of(
		"upstream-tuple",
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
		Name,
		"",
	)
}

/// The authored cross-language schema, in render order.
pub fn Types() -> Vec<Type_Def> {
	let mut Types = vec![
		Type_Def {
			Name:String::from("AccessibilityInformation"),

			Contract:String::from("StatusBar"),

			Kind:String::from("struct"),

			Doc:String::from(
				"Upstream IAccessibilityInformation carried by a status bar entry.",
			),

			Pins:vec![Pin_Of(
				"upstream-type",
				"Dependency/Microsoft/Dependency/Editor/src/vs/platform/accessibility/common/accessibility.ts",
				"IAccessibilityInformation",
				"",
			)],

			Fields:vec![
				Field_("label", Primitive("string")),
				Optional_("role", Primitive("string")),
			],

			Items:Vec::new(),
		},
		Type_Def {
			Name:String::from("StatusBarItemDTO"),

			Contract:String::from("StatusBar"),

			Kind:String::from("struct"),

			Doc:String::from(
				"Upstream StatusBarItemDto: one static status bar entry sent from the extension host.",
			),

			Pins:vec![Upstream_Pin("StatusBarItemDto")],

			Fields:vec![
				Field_("entryId", Primitive("string")),
				Field_("alignLeft", Primitive("boolean")),
				Optional_("priority", Primitive("number")),
				Field_("name", Primitive("string")),
				Field_("text", Primitive("string")),
				Optional_("tooltip", Primitive("string")),
				Optional_("command", Primitive("string")),
				Optional_(
					"accessibilityInformation",
					Reference("AccessibilityInformation"),
				),
			],

			Items:Vec::new(),
		},
		Type_Def {
			Name:String::from("StatusBarEntryPayload"),

			Contract:String::from("StatusBar"),

			Kind:String::from("struct"),

			Doc:String::from(
				"sky://statusbar/set-entry payload emitted by Mountain and read by Sky Bridge/InstallStatusbar. The id has three historical wire spellings; id is canonical and handle/entryID are decode-only aliases.",
			),

			Pins:vec![Pin_Of(
				"emit-keys",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
				"",
				"\"sky://statusbar/set-entry\",",
			)],

			Fields:vec![
				Alias_(
					Documented(
						Field_("id", Primitive("string")),
						"Canonical entry id. Decode also accepts handle and entryID.",
					),
					&["handle", "entryID"],
				),
				Field_("text", Primitive("string")),
				Optional_("tooltip", Primitive("json")),
				Optional_("command", Primitive("json")),
				Nullable_("name", Primitive("string")),
				Nullable_("extensionId", Primitive("string")),
				Optional_("itemId", Primitive("string")),
				Documented(
					Optional_("alignment", Primitive("json")),
					"0 or 1, or \"right\"/\"RIGHT\" from older producers.",
				),
				Nullable_("priority", Primitive("number")),
				Documented(
					Optional_("visible", Primitive("boolean")),
					"false disposes the entry.",
				),
				Optional_("color", Primitive("json")),
				Optional_("backgroundColor", Primitive("json")),
				Optional_("accessibilityInformation", Primitive("json")),
			],

			Items:Vec::new(),
		},
		Type_Def {
			Name:String::from("SCMGroupFeatures"),

			Contract:String::from("SourceControl"),

			Kind:String::from("struct"),

			Doc:String::from(
				"Upstream SCMGroupFeatures: optional feature flags of one source control resource group.",
			),

			Pins:vec![Upstream_Pin("SCMGroupFeatures")],

			Fields:vec![
				Optional_("hideWhenEmpty", Primitive("boolean")),
				Optional_("contextValue", Primitive("string")),
			],

			Items:Vec::new(),
		},
		Type_Def {
			Name:String::from("SCMRawResource"),

			Contract:String::from("SourceControl"),

			Kind:String::from("tuple"),

			Doc:String::from(
				"Upstream SCMRawResource: the 10-slot positional resource tuple carried by $registerGroups and $spliceResourceStates. Slot names come from the upstream comments; UriComponents, ThemeIcon, ICommandDto and IMarkdownString are opaque JSON owned by other codecs.",
			),

			Pins:vec![Upstream_Tuple_Pin("SCMRawResource")],

			Fields:Vec::new(),

			Items:vec![
				Field_("handle", Primitive("number")),
				Field_("resourceUri", Primitive("json")),
				Documented(
					Field_("icons", Primitive("json")),
					"[light, dark] icon pair.",
				),
				Field_("tooltip", Primitive("string")),
				Field_("strikeThrough", Primitive("boolean")),
				Field_("faded", Primitive("boolean")),
				Field_("contextValue", Primitive("string")),
				Field_("command", Primitive("json")),
				Field_("multiFileDiffEditorOriginalUri", Primitive("json")),
				Field_("multiFileDiffEditorModifiedUri", Primitive("json")),
			],
		},
		Type_Def {
			Name:String::from("SCMRawResourceSplice"),

			Contract:String::from("SourceControl"),

			Kind:String::from("tuple"),

			Doc:String::from(
				"Upstream SCMRawResourceSplice: [start, deleteCount, resources].",
			),

			Pins:vec![Upstream_Tuple_Pin("SCMRawResourceSplice")],

			Fields:Vec::new(),

			Items:vec![
				Field_("start", Primitive("number")),
				Field_("deleteCount", Primitive("number")),
				Field_("resources", Array_Of(Reference("SCMRawResource"))),
			],
		},
		Type_Def {
			Name:String::from("SCMRawResourceSplices"),

			Contract:String::from("SourceControl"),

			Kind:String::from("tuple"),

			Doc:String::from(
				"Upstream SCMRawResourceSplices: [handle, splices].",
			),

			Pins:vec![Upstream_Tuple_Pin("SCMRawResourceSplices")],

			Fields:Vec::new(),

			Items:vec![
				Field_("handle", Primitive("number")),
				Field_("splices", Array_Of(Reference("SCMRawResourceSplice"))),
			],
		},
		Type_Def {
			Name:String::from("SCMGroupRegistration"),

			Contract:String::from("SourceControl"),

			Kind:String::from("tuple"),

			Doc:String::from(
				"One group entry of the upstream MainThreadSCMShape.$registerGroups groups tuple: [handle, id, label, SCMGroupFeatures, multiDiffEditorEnableViewChanges].",
			),

			Pins:Vec::new(),

			Fields:Vec::new(),

			Items:vec![
				Field_("handle", Primitive("number")),
				Field_("id", Primitive("string")),
				Field_("label", Primitive("string")),
				Field_("features", Reference("SCMGroupFeatures")),
				Field_(
					"multiDiffEditorEnableViewChanges",
					Primitive("boolean"),
				),
			],
		},
		Type_Def {
			Name:String::from("SCMResourceGroupPayload"),

			Contract:String::from("SourceControl"),

			Kind:String::from("struct"),

			Doc:String::from(
				"sky://scm/updateGroup payload emitted by Mountain (Cocoon UpdateSCMGroup and Dispatch Sky replay). resourceStates holds legacy resource-state objects (resourceUri/decorations/...), not SCMRawResource tuples; tuple splices travel on the ext-host RPC.",
			),

			Pins:vec![Pin_Of(
				"emit-keys",
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/Fn.rs",
				"",
				"\"groupHandle\": format!(\"{}/{}\", ProviderHandle, GroupID),",
			)],

			Fields:vec![
				Field_("groupHandle", Primitive("string")),
				Field_("groupId", Primitive("string")),
				Field_("providerId", Primitive("string")),
				Field_("resourceStates", Array_Of(Primitive("json"))),
				Nullable_("scmHandle", Primitive("number")),
			],

			Items:Vec::new(),
		},
		Type_Def {
			Name:String::from("StorageEntryDTO"),

			Contract:String::from("Storage"),

			Kind:String::from("struct"),

			Doc:String::from(
				"One stored key/value pair (Common Storage::DTO::StorageEntry::Struct, camelCase wire). value is arbitrary JSON (the Memento payload).",
			),

			Pins:vec![Pin_Of(
				"rust-dto",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageEntry.rs",
				"",
				"",
			)],

			Fields:vec![
				Field_("key", Primitive("string")),
				Field_("value", Primitive("json")),
			],

			Items:Vec::new(),
		},
		Type_Def {
			Name:String::from("StorageChangeEventDTO"),

			Contract:String::from("Storage"),

			Kind:String::from("struct"),

			Doc:String::from(
				"Keys changed in one storage scope (Common Storage::DTO::StorageChangeEvent::Struct, camelCase wire).",
			),

			Pins:vec![Pin_Of(
				"rust-dto",
				"Element/Common/Configuration/Source/Services/Project/Storage/DTO/StorageChangeEvent.rs",
				"",
				"",
			)],

			Fields:vec![
				Field_("isGlobalScope", Primitive("boolean")),
				Field_("keys", Array_Of(Primitive("string"))),
			],

			Items:Vec::new(),
		},
	];

	super::Families::Fold::Fold(&mut Types);

	Types
}

/// Read one canonical input relative to the Land root.
///
/// # Errors
///
/// Returns a refusal naming the path when the file cannot be read.
pub fn Read_Input(Root:&Path, Relative:&str) -> Result<String, String> {
	let At = Root.join(Relative);

	std::fs::read_to_string(&At)
		.map(|Text| Text.replace("\r\n", "\n"))
		.map_err(|Why| format!("{}: {Why}", At.display()))
}

/// Canonical text of one type expression.
pub fn Type_Canonical(Type:&Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => Name.clone(),

		Type_Expr::Ref { Ref } => format!("Ref({Ref})"),

		Type_Expr::Array { Array } => {
			format!("Array({})", Type_Canonical(Array))
		},
	}
}

/// Canonical schema text whose SHA-256 is the provenance digest.
pub fn Schema_Canonical(Types:&[Type_Def]) -> String {
	let mut Out = String::new();

	for Type in Types {
		Out.push_str(&format!(
			"type\t{}\t{}\t{}\n",
			Type.Name, Type.Kind, Type.Contract
		));

		for (Kind, Fields) in [("field", &Type.Fields), ("slot", &Type.Items)] {
			for Field in Fields {
				Out.push_str(&format!(
					"{Kind}\t{}\t{}\t{}\t{}\t{}\t{}\n",
					Field.Name,
					Type_Canonical(&Field.Type),
					Field.Optional,
					Field.Nullable,
					Field.Alias.join(","),
					Field.Doc.replace('\n', " "),
				));
			}
		}
	}

	Out
}

/// SHA-256 of the canonical authored schema text.
pub fn Schema_Digest(Types:&[Type_Def]) -> String {
	Hosted::Digest::Bytes::Fn(Schema_Canonical(Types).as_bytes())
}

fn Check_Type_Expr(
	Owner:&str,

	Type:&Type_Expr,

	Names:&[&str],

	Problems:&mut Vec<String>,
) {
	match Type {
		Type_Expr::Primitive(Name) => {
			if !matches!(
				Name.as_str(),
				"string" | "number" | "boolean" | "json"
			) {
				Problems.push(format!("{Owner}: unknown primitive {Name}"));
			}
		},

		Type_Expr::Ref { Ref } => {
			if !Names.contains(&Ref.as_str()) {
				Problems.push(format!("{Owner}: unresolved ref {Ref}"));
			}
		},

		Type_Expr::Array { Array } => {
			Check_Type_Expr(Owner, Array, Names, Problems)
		},
	}
}

/// Validate the authored schema structure.
pub fn Validate_Schema(Types:&[Type_Def]) -> Vec<String> {
	let mut Problems:Vec<String> = Vec::new();

	let Names:Vec<&str> = Types.iter().map(|Each| Each.Name.as_str()).collect();

	let mut Seen_Names:std::collections::BTreeSet<&str> =
		std::collections::BTreeSet::new();

	for Type in Types {
		if !Seen_Names.insert(Type.Name.as_str()) {
			Problems.push(format!("duplicate type {}", Type.Name));
		}

		let Valid_Name = Type
			.Name
			.chars()
			.next()
			.is_some_and(|First| First.is_ascii_uppercase())
			&& Type.Name.chars().all(|Each| Each.is_ascii_alphanumeric());

		if !Valid_Name {
			Problems.push(format!("type name {} is not PascalCase", Type.Name));
		}

		match Type.Kind.as_str() {
			"struct" => {
				let mut Seen:std::collections::BTreeSet<String> =
					std::collections::BTreeSet::new();

				for Field in &Type.Fields {
					if !Seen.insert(Field.Name.clone()) {
						Problems.push(format!(
							"{}.{}: duplicate field",
							Type.Name, Field.Name
						));
					}

					let Valid_Field = Field
						.Name
						.chars()
						.next()
						.is_some_and(|First| First.is_ascii_lowercase())
						&& Field
							.Name
							.chars()
							.all(|Each| Each.is_ascii_alphanumeric());

					if !Valid_Field {
						Problems.push(format!(
							"{}.{}: wire name is not camelCase",
							Type.Name, Field.Name
						));
					}
				}

				for Field in &Type.Fields {
					for Alias in &Field.Alias {
						if !Seen.insert(Alias.clone()) {
							Problems.push(format!(
								"{}.{}: alias {Alias} collides with a canonical field",
								Type.Name, Field.Name
							));
						}
					}
				}
			},

			"tuple" => {
				let mut Seen:std::collections::BTreeSet<&str> =
					std::collections::BTreeSet::new();

				for Item in &Type.Items {
					if !Seen.insert(Item.Name.as_str()) {
						Problems.push(format!(
							"{}: duplicate slot {}",
							Type.Name, Item.Name
						));
					}
				}
			},

			Other => {
				Problems.push(format!("{}: unknown kind {Other}", Type.Name));
			},
		}

		if Type.Kind == "struct" {
			for Field in &Type.Fields {
				Check_Type_Expr(
					&format!("{}.{}", Type.Name, Field.Name),
					&Field.Type,
					&Names,
					&mut Problems,
				);
			}
		}

		if Type.Kind == "tuple" {
			for Item in &Type.Items {
				Check_Type_Expr(
					&format!("{}.{}", Type.Name, Item.Name),
					&Item.Type,
					&Names,
					&mut Problems,
				);
			}
		}
	}

	Problems
}

fn Collapse_Spaces(Text:&str) -> String {
	Text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn Strip_Block_Comments(Text:&str) -> String {
	let mut Out = String::new();

	let mut Rest = Text;

	loop {
		let Some(Start) = Rest.find("/*") else {
			Out.push_str(Rest);

			break;
		};

		Out.push_str(&Rest[..Start]);

		Out.push(' ');

		let Some(End) = Rest[Start + 2..].find("*/") else {
			break;
		};

		Rest = &Rest[Start + 2 + End + 2..];
	}

	Out
}

fn Balanced(
	Text:&str,

	Open_Index:usize,

	Open:u8,

	Close:u8,
) -> Result<String, String> {
	let Bytes = Text.as_bytes();

	let mut Depth:i32 = 0;

	for Index in Open_Index..Bytes.len() {
		if Bytes[Index] == Open {
			Depth += 1;
		} else if Bytes[Index] == Close {
			Depth -= 1;

			if Depth == 0 {
				return Ok(Text[Open_Index + 1..Index].to_string());
			}
		}
	}

	Err(format!("unbalanced {} at {Open_Index}", Open as char))
}

fn Find_From(Text:&str, From:usize, Needle:&str) -> Option<usize> {
	Text[From..].find(Needle).map(|At| From + At)
}

struct Upstream_Field {
	Name:String,

	Optional:bool,

	Type:String,
}

fn Upstream_Type(Text:&str, Name:&str) -> Result<Vec<Upstream_Field>, String> {
	let Interface = format!("export interface {Name}");

	let Alias = format!("export type {Name}");

	let Start = Find_From(Text, 0, &Interface)
		.or_else(|| Find_From(Text, 0, &Alias))
		.ok_or_else(|| format!("upstream declaration {Name} not found"))?;

	let Open = Find_From(Text, Start, "{")
		.ok_or_else(|| format!("upstream declaration {Name} has no body"))?;

	let Body = Balanced(Text, Open, b'{', b'}')?;

	let mut Fields:Vec<Upstream_Field> = Vec::new();

	for Raw_Line in Body.lines() {
		let Without_Line_Comment = Raw_Line.split("//").next().unwrap_or("");

		let Cleaned = Strip_Block_Comments(Without_Line_Comment);

		let Trimmed = Cleaned.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Without_Readonly =
			Trimmed.strip_prefix("readonly ").unwrap_or(Trimmed).trim();

		let Some(Colon) = Without_Readonly.find(':') else {
			continue;
		};

		let Left = Without_Readonly[..Colon].trim();

		let Right =
			Without_Readonly[Colon + 1..].trim().trim_end_matches(';').trim();

		let (Field_Name, Optional) = match Left.strip_suffix('?') {
			Some(Stripped) => (Stripped.trim(), true),

			None => (Left, false),
		};

		if Field_Name.is_empty()
			|| !Field_Name
				.chars()
				.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		{
			continue;
		}

		Fields.push(Upstream_Field {
			Name:Field_Name.to_string(),

			Optional,

			Type:Collapse_Spaces(Right),
		});
	}

	Ok(Fields)
}

fn Split_Top_Level(Text:&str) -> Vec<String> {
	let mut Parts:Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Depth:i32 = 0;

	for Char in Text.chars() {
		if "([{<".contains(Char) {
			Depth += 1;
		}

		if ")]}>".contains(Char) {
			Depth -= 1;
		}

		if Char == ',' && Depth == 0 {
			Parts.push(Current.trim().to_string());

			Current.clear();
		} else {
			Current.push(Char);
		}
	}

	if !Current.trim().is_empty() {
		Parts.push(Current.trim().to_string());
	}

	Parts.into_iter().filter(|Each| !Each.is_empty()).collect()
}

fn Upstream_Tuple(Text:&str, Name:&str) -> Result<Vec<String>, String> {
	let Pattern = format!("export type {Name}");

	let Start = Find_From(Text, 0, &Pattern)
		.ok_or_else(|| format!("upstream tuple {Name} not found"))?;

	let Equal = Find_From(Text, Start, "=")
		.ok_or_else(|| format!("upstream tuple {Name} has no ="))?;

	let Open = Find_From(Text, Equal, "[")
		.ok_or_else(|| format!("upstream tuple {Name} has no ["))?;

	let Body = Balanced(Text, Open, b'[', b']')?;

	let Cleaned = Strip_Block_Comments(&Body);

	Ok(Split_Top_Level(&Cleaned)
		.into_iter()
		.map(|Each| Collapse_Spaces(&Each))
		.collect())
}

fn Is_Identifier(Text:&str) -> bool {
	!Text.is_empty()
		&& Text
			.chars()
			.next()
			.is_some_and(|First| First.is_ascii_alphabetic() || First == '_')
		&& Text.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}

fn Normalize_Upstream_Type(Raw:&str) -> Option<Type_Expr> {
	let Clean = Collapse_Spaces(Raw);

	match Clean.as_str() {
		"string" => Some(Primitive("string")),

		"number" => Some(Primitive("number")),

		"boolean" => Some(Primitive("boolean")),

		_ => {
			let Inner = Clean.strip_suffix("[]")?;

			if Is_Identifier(Inner) {
				Some(Array_Of(Reference(Inner)))
			} else {
				None
			}
		},
	}
}

fn Check_Upstream_Type(Text:&str, Pin:&Pin, Type:&Type_Def) -> Vec<String> {
	let mut Problems:Vec<String> = Vec::new();

	let Upstream = match Upstream_Type(Text, &Pin.Name) {
		Ok(Fields) => Fields,

		Err(Why) => return vec![format!("{}: {Why}", Type.Name)],
	};

	if Upstream.len() != Type.Fields.len() {
		Problems.push(format!(
			"{}: upstream has {} fields, schema has {}",
			Type.Name,
			Upstream.len(),
			Type.Fields.len()
		));
	}

	for Field in &Type.Fields {
		let Some(Found) = Upstream.iter().find(|Each| Each.Name == Field.Name)
		else {
			Problems.push(format!(
				"{}.{}: missing from upstream {}",
				Type.Name, Field.Name, Pin.Name
			));

			continue;
		};

		if Found.Optional != Field.Optional {
			Problems.push(format!(
				"{}.{}: optional upstream={} schema={}",
				Type.Name, Field.Name, Found.Optional, Field.Optional
			));
		}

		if matches!(&Field.Type, Type_Expr::Primitive(Name) if Name == "json") {
			continue;
		}

		if let Type_Expr::Ref { Ref } = &Field.Type {
			if !Found.Type.contains(Ref.as_str()) {
				Problems.push(format!(
					"{}.{}: upstream type {} does not name {Ref}",
					Type.Name, Field.Name, Found.Type
				));
			}

			continue;
		}

		if Normalize_Upstream_Type(&Found.Type).as_ref() != Some(&Field.Type) {
			Problems.push(format!(
				"{}.{}: upstream type {} != schema {}",
				Type.Name,
				Field.Name,
				Found.Type,
				Type_Canonical(&Field.Type)
			));
		}
	}

	for Found in &Upstream {
		if !Type.Fields.iter().any(|Field| Field.Name == Found.Name) {
			Problems.push(format!(
				"{}.{}: upstream field not in schema",
				Type.Name, Found.Name
			));
		}
	}

	Problems
}

fn Check_Upstream_Tuple(Text:&str, Pin:&Pin, Type:&Type_Def) -> Vec<String> {
	let mut Problems:Vec<String> = Vec::new();

	let Upstream = match Upstream_Tuple(Text, &Pin.Name) {
		Ok(Items) => Items,

		Err(Why) => return vec![format!("{}: {Why}", Type.Name)],
	};

	if Upstream.len() != Type.Items.len() {
		Problems.push(format!(
			"{}: upstream has {} slots, schema has {}",
			Type.Name,
			Upstream.len(),
			Type.Items.len()
		));
	}

	for (Index, Item) in Type.Items.iter().enumerate() {
		let Some(Raw) = Upstream.get(Index) else {
			continue;
		};

		if matches!(&Item.Type, Type_Expr::Primitive(Name) if Name == "json") {
			continue;
		}

		if Normalize_Upstream_Type(Raw).as_ref() != Some(&Item.Type) {
			Problems.push(format!(
				"{}[{Index}] {}: upstream {} != schema {}",
				Type.Name,
				Item.Name,
				Raw,
				Type_Canonical(&Item.Type)
			));
		}
	}

	Problems
}

fn Check_Emit_Keys(Text:&str, Pin:&Pin, Type:&Type_Def) -> Vec<String> {
	let Some(Anchor) = Text.find(&Pin.Anchor) else {
		return vec![format!(
			"{}: anchor not found in {}: {}",
			Type.Name, Pin.File, Pin.Anchor
		)];
	};

	let Some(Start) = Find_From(Text, Anchor, "json!({") else {
		return vec![format!(
			"{}: json! payload not found after anchor in {}",
			Type.Name, Pin.File
		)];
	};

	let Open = Start + "json!(".len();

	let Body = match Balanced(Text, Open, b'{', b'}') {
		Ok(Body) => Body,

		Err(Why) => return vec![format!("{}: {Why}", Type.Name)],
	};

	let mut Emitted:Vec<String> = Vec::new();

	for Line in Body.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix('"') else {
			continue;
		};

		let Some(End) = Rest.find('"') else {
			continue;
		};

		let Key = &Rest[..End];

		let After = Rest[End + 1..].trim_start();

		if After.starts_with(':') && Is_Identifier(Key) {
			Emitted.push(Key.to_string());
		}
	}

	let mut Problems:Vec<String> = Vec::new();

	for Key in &Emitted {
		if !Type.Fields.iter().any(|Field| Field.Name == *Key) {
			Problems.push(format!(
				"{}: emitted key {Key} is not a schema field",
				Type.Name
			));
		}
	}

	for Field in &Type.Fields {
		if !Field.Optional && !Emitted.iter().any(|Key| Key == &Field.Name) {
			Problems.push(format!(
				"{}: required field {} is not emitted",
				Type.Name, Field.Name
			));
		}
	}

	Problems
}

fn Extract_Attr_String(Attr:&str, Key:&str) -> Option<String> {
	let Pattern = format!("{Key} = \"");

	let Start = Attr.find(&Pattern)? + Pattern.len();

	let End = Attr[Start..].find('"')?;

	Some(Attr[Start..Start + End].to_string())
}

fn Rust_Wire_Name(
	Name:&str,

	Rename_All:Option<&str>,

	Rename:Option<&str>,
) -> String {
	if let Some(Explicit) = Rename {
		return Explicit.to_string();
	}

	if Rename_All == Some("camelCase") {
		if !Name.contains('_')
			&& Name
				.chars()
				.next()
				.is_some_and(|First| First.is_ascii_uppercase())
		{
			let mut Chars = Name.chars();

			let First = Chars.next().unwrap_or('_').to_ascii_lowercase();

			return format!("{First}{}", Chars.as_str());
		}

		let mut Out = String::new();

		let mut Upper = false;

		for Char in Name.chars() {
			if Char == '_' {
				Upper = true;
			} else if Upper {
				Out.push(Char.to_ascii_uppercase());

				Upper = false;
			} else {
				Out.push(Char);
			}
		}

		return Out;
	}

	Name.to_string()
}

fn Rust_Schema_Type(Raw:&str) -> Option<Type_Expr> {
	let Clean:String = Raw.split_whitespace().collect();

	match Clean.as_str() {
		"String" => Some(Primitive("string")),

		"bool" => Some(Primitive("boolean")),

		"Value" => Some(Primitive("json")),

		"f64" | "u32" | "u64" | "i64" => Some(Primitive("number")),

		_ => {
			let Inner = Clean.strip_prefix("Vec<")?.strip_suffix('>')?;

			Some(Array_Of(Rust_Schema_Type(Inner)?))
		},
	}
}

fn Check_Rust_DTO(Text:&str, Type:&Type_Def, Pin:&Pin) -> Vec<String> {
	let Some(Struct_At) = Text.find("pub struct Struct") else {
		return vec![format!(
			"{}: pub struct Struct not found in {}",
			Type.Name, Pin.File
		)];
	};

	let Some(Open) = Find_From(Text, Struct_At, "{") else {
		return vec![format!(
			"{}: pub struct Struct has no body in {}",
			Type.Name, Pin.File
		)];
	};

	let Body = match Balanced(Text, Open, b'{', b'}') {
		Ok(Body) => Body,

		Err(Why) => return vec![format!("{}: {Why}", Type.Name)],
	};

	let Rename_All = if Text.contains("rename_all = \"camelCase\"") {
		Some("camelCase")
	} else {
		None
	};

	let mut Fields:Vec<(String, String)> = Vec::new();

	let mut Pending:Option<String> = None;

	for Line in Body.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with("#[serde(") {
			Pending = Some(Trimmed.to_string());

			continue;
		}

		let Some(Rest) = Trimmed.strip_prefix("pub ") else {
			continue;
		};

		let Some(Colon) = Rest.find(':') else {
			continue;
		};

		let Field_Name = Rest[..Colon].trim();

		let Raw_Type = Rest[Colon + 1..].trim().trim_end_matches(',').trim();

		let Rename = Pending
			.as_deref()
			.and_then(|Attr| Extract_Attr_String(Attr, "rename"));

		Pending = None;

		Fields.push((
			Rust_Wire_Name(Field_Name, Rename_All, Rename.as_deref()),
			Raw_Type.to_string(),
		));
	}

	let mut Problems:Vec<String> = Vec::new();

	if Fields.len() != Type.Fields.len() {
		Problems.push(format!(
			"{}: Rust source has {} fields, schema has {}",
			Type.Name,
			Fields.len(),
			Type.Fields.len()
		));
	}

	for Field in &Type.Fields {
		let Some((_, Raw_Type)) =
			Fields.iter().find(|(Name, _)| *Name == Field.Name)
		else {
			Problems.push(format!(
				"{}.{}: missing from Rust source {}",
				Type.Name, Field.Name, Pin.File
			));

			continue;
		};

		let (Optional, Inner) = match Raw_Type
			.strip_prefix("Option<")
			.and_then(|Each| Each.strip_suffix('>'))
		{
			Some(Inner) => (true, Inner),

			None => (false, Raw_Type.as_str()),
		};

		if Optional != Field.Optional {
			Problems.push(format!(
				"{}.{}: optional Rust={} schema={}",
				Type.Name, Field.Name, Optional, Field.Optional
			));
		}

		if Rust_Schema_Type(Inner).as_ref() != Some(&Field.Type) {
			Problems.push(format!(
				"{}.{}: Rust type {} != schema {}",
				Type.Name,
				Field.Name,
				Raw_Type,
				Type_Canonical(&Field.Type)
			));
		}
	}

	for (Name, _) in &Fields {
		if !Type.Fields.iter().any(|Field| Field.Name == *Name) {
			Problems.push(format!(
				"{}.{}: Rust field not in schema",
				Type.Name, Name
			));
		}
	}

	Problems
}

fn Pin_Label(Pin:&Pin) -> String {
	let Specific = if !Pin.Name.is_empty() {
		Pin.Name.as_str()
	} else if !Pin.Anchor.is_empty() {
		Pin.Anchor.as_str()
	} else {
		Pin.File.as_str()
	};

	format!("{}:{}", Pin.Kind, Specific)
}

fn Check_Pin(Root:&Path, Pin:&Pin, Type:&Type_Def) -> Vec<String> {
	let Text = match Read_Input(Root, &Pin.File) {
		Ok(Text) => Text,

		Err(Why) => return vec![format!("{}: {Why}", Type.Name)],
	};

	match Pin.Kind.as_str() {
		"upstream-type" => Check_Upstream_Type(&Text, Pin, Type),

		"upstream-tuple" => Check_Upstream_Tuple(&Text, Pin, Type),

		"emit-keys" => Check_Emit_Keys(&Text, Pin, Type),

		"rust-dto" => Check_Rust_DTO(&Text, Type, Pin),

		Other => vec![format!("{}: unknown pin kind {Other}", Type.Name)],
	}
}

/// Run every pin check and return one pass/error row per pin.
pub fn Check_Pins(Root:&Path, Types:&[Type_Def]) -> Vec<CheckRow> {
	let mut Rows:Vec<CheckRow> = Vec::new();

	for Type in Types {
		for Pin in &Type.Pins {
			let Problems = Check_Pin(Root, Pin, Type);

			let Label = Pin_Label(Pin);

			let Check = format!("Pin:{} <- {}", Type.Name, Label);

			if Problems.is_empty() {
				Rows.push(CheckRow {
					Check,

					Detail:format!("{Label} matches"),

					Level:String::from("pass"),
				});
			} else {
				Rows.push(CheckRow {
					Check,

					Detail:Problems.join("; "),

					Level:String::from("error"),
				});
			}
		}
	}

	Rows
}
