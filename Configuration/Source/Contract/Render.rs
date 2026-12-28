//! # Contract::Render: deterministic TypeScript codecs and Rust DTOs
//!
//! ## Contract
//!
//! - `TypeScript(&Output)`: renders
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts` — the
//!   generated interfaces/tuple types plus strict runtime `encode`/`decode`
//!   codecs for every authored type.
//! - `Rust(&Output)`: renders
//!   `Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs`
//!   — serde structs/tuple structs with camelCase wire names, snake_case Rust
//!   fields, `alias`, `skip_serializing_if`, a `#[cfg(test)] mod Test` and the
//!   file-level `use` block at the end.
//! - Both banners carry the generator identity and the canonical schema digest;
//!   output is deterministic (schema order, no timestamps, trailing newline).
//! - `Invariants`: the computed schema/type/check invariants attached to the
//!   one `Maintain.Codegen.DTO` certificate. There is no separate contract
//!   domain, certificate or `Contract` CLI verb: the DTO domain owns both
//!   artifact rows and its `DTO/Certificate.json` is the one checked-in
//!   certificate.
//!
//! ## Limits
//!
//! - Rendering only; writes happen through the DTO domain's
//!   `Hosted::Derivation::Machine::Emit`.
//! - The generated Rust test module is authored by this renderer but runs only
//!   when the artifact is compiled into a test target.

use super::{
	Facts,
	Model::{Output, Output_Schema, Type_Def, Type_Expr},
};

/// Repository-relative path of the generated TypeScript module.
pub const TypeScript_Path:&str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts";

/// Repository-relative path of the generated Rust module.
pub const Rust_Path:&str =
	"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs";

fn Line(Out:&mut String, Text:&str) {
	Out.push_str(Text);

	Out.push('\n');
}

fn Ts_Type(Type:&Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => String::from("string"),

				"number" => String::from("number"),

				"boolean" => String::from("boolean"),

				_ => String::from("JsonValue"),
			}
		},

		Type_Expr::Ref { Ref } => Ref.clone(),

		Type_Expr::Array { Array } => {
			let Inner = Ts_Type(Array);

			if Inner.contains('|') || Inner.contains('&') {
				format!("({Inner})[]")
			} else {
				format!("{Inner}[]")
			}
		},
	}
}

fn Ts_Encode(Type:&Type_Expr, Accessor:&str, Path_Expr:&str) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => format!("ExpectString({Accessor}, {Path_Expr})"),

				"number" => format!("ExpectNumber({Accessor}, {Path_Expr})"),

				"boolean" => format!("ExpectBoolean({Accessor}, {Path_Expr})"),

				_ => format!("ExpectJSON({Accessor}, {Path_Expr})"),
			}
		},

		Type_Expr::Ref { Ref } => format!("{Ref}Codec.encode({Accessor})"),

		Type_Expr::Array { Array } => {
			let Item_Path = format!("`${{{}}}[${{Index}}]`", Path_Expr);

			format!(
				"ExpectArray({Accessor}, {Path_Expr}).map((Item, Index) => {})",
				Ts_Encode(Array, "Item", &Item_Path)
			)
		},
	}
}

fn Ts_Decode(Type:&Type_Expr, Accessor:&str, Path_Expr:&str) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => format!("ExpectString({Accessor}, {Path_Expr})"),

				"number" => format!("ExpectNumber({Accessor}, {Path_Expr})"),

				"boolean" => format!("ExpectBoolean({Accessor}, {Path_Expr})"),

				_ => format!("ExpectJSON({Accessor}, {Path_Expr})"),
			}
		},

		Type_Expr::Ref { Ref } => format!("{Ref}Codec.decode({Accessor})"),

		Type_Expr::Array { Array } => {
			let Item_Path = format!("`${{{}}}[${{Index}}]`", Path_Expr);

			format!(
				"ExpectArray({Accessor}, {Path_Expr}).map((Item, Index) => {})",
				Ts_Decode(Array, "Item", &Item_Path)
			)
		},
	}
}

fn Is_Json(Type:&Type_Expr) -> bool {
	matches!(Type, Type_Expr::Primitive(Name) if Name == "json")
}

/// Shared runtime helpers emitted once at the top of the TS module.
const TypeScript_Runtime:&str = r#"/** Any JSON wire value (opaque to these contracts). */
export type JsonValue = null | boolean | number | string | JsonValue[] | { [Key: string]: JsonValue };

/** Runtime codec: encode validates and emits canonical wire JSON; decode validates and rejects drift. */
export interface Codec<T> {
	encode(Value: T): JsonValue;
	decode(Wire: unknown): T;
}

function Fail(Path: string, Message: string): never {
	throw new Error(`${Path}: ${Message}`);
}

function IsRecord(Value: unknown): Value is Record<string, unknown> {
	return typeof Value === "object" && Value !== null && !Array.isArray(Value);
}

function ExpectRecord(Value: unknown, Path: string): Record<string, unknown> {
	if (!IsRecord(Value)) Fail(Path, "expected an object");
	return Value;
}

function ExpectArray(Value: unknown, Path: string): unknown[] {
	if (!Array.isArray(Value)) Fail(Path, "expected an array");
	return Value;
}

function ExpectString(Value: unknown, Path: string): string {
	if (typeof Value !== "string") Fail(Path, "expected a string");
	return Value;
}

function ExpectNumber(Value: unknown, Path: string): number {
	if (typeof Value !== "number" || !Number.isFinite(Value)) Fail(Path, "expected a finite number");
	return Value;
}

function ExpectBoolean(Value: unknown, Path: string): boolean {
	if (typeof Value !== "boolean") Fail(Path, "expected a boolean");
	return Value;
}

function ExpectJSON(Value: unknown, Path: string): JsonValue {
	if (Value === null || typeof Value === "string" || typeof Value === "boolean") return Value;
	if (typeof Value === "number") {
		if (!Number.isFinite(Value)) Fail(Path, "expected a finite JSON number");
		return Value;
	}
	if (Array.isArray(Value)) return Value.map((Item, Index) => ExpectJSON(Item, `${Path}[${Index}]`));
	if (IsRecord(Value)) {
		const Out: Record<string, JsonValue> = {};
		for (const [Key, Item] of Object.entries(Value)) {
			if (Item === undefined) Fail(`${Path}.${Key}`, "undefined is not a JSON value");
			Out[Key] = ExpectJSON(Item, `${Path}.${Key}`);
		}
		return Out;
	}
	return Fail(Path, "expected a JSON value");
}

"#;

fn Contract_Names(Types:&[Type_Def]) -> Vec<String> {
	let mut Names:Vec<String> = Vec::new();

	for Type in Types {
		if !Names.contains(&Type.Contract) {
			Names.push(Type.Contract.clone());
		}
	}

	Names
}

/// Typed provenance identity of the generated cross-language contract.
pub fn Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		"Maintain Contract CrossLanguage",
		"cross-language/1",
		"Maintain.Contract.CrossLanguage",
		"cargo run -q -p Maintain -- Contract",
	)
}

/// Render the TypeScript contract module.
pub fn TypeScript(Output:&Output) -> String {
	let mut Out = Generator().Code_Preamble(
		None,
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			format!("Contracts: {}.", Contract_Names(&Output.Types).join(", ")),
		],
	);

	Out.push_str(TypeScript_Runtime);

	for Type in &Output.Types {
		if !Type.Doc.is_empty() {
			Line(&mut Out, &format!("/** {} */", Type.Doc));
		}

		if Type.Kind == "struct" {
			Render_Ts_Struct(&mut Out, Type);
		} else if Type.Kind == "tuple" {
			Render_Ts_Tuple(&mut Out, Type);
		}
	}

	// One trailing newline; no trailing blank line (mirrors the goldens).
	while Out.ends_with("\n\n") {
		Out.pop();
	}

	Out
}

fn Render_Ts_Struct(Out:&mut String, Type:&Type_Def) {
	Line(Out, &format!("export interface {} {{", Type.Name));

	for Field in &Type.Fields {
		let Base = Ts_Type(&Field.Type);

		let With_Null =
			if Field.Nullable { format!("{Base} | null") } else { Base };

		let Mark = if Field.Optional { "?" } else { "" };

		if !Field.Doc.is_empty() {
			Line(Out, &format!("\t/** {} */", Field.Doc));
		}

		Line(Out, &format!("\t{}{}: {};", Field.Name, Mark, With_Null));
	}

	Line(Out, "}\n");

	Line(
		Out,
		&format!("export const {}Codec: Codec<{}> = {{", Type.Name, Type.Name),
	);

	Line(Out, &format!("\tencode(Value: {}): JsonValue {{", Type.Name));

	Line(Out, "\t\tconst Wire: Record<string, JsonValue> = {};");

	for Field in &Type.Fields {
		let Accessor = format!("Value.{}", Field.Name);

		let Path_Expr = format!("\"{}.{}\"", Type.Name, Field.Name);

		let Key = format!("\"{}\"", Field.Name);

		let Encoded = Ts_Encode(&Field.Type, &Accessor, &Path_Expr);

		let Omit_Null =
			Field.Optional && (Field.Nullable || Is_Json(&Field.Type));

		if Omit_Null {
			Line(
				Out,
				&format!(
					"\t\tif ({Accessor} !== undefined && {Accessor} !== null) {{"
				),
			);

			Line(Out, &format!("\t\t\tWire[{Key}] = {Encoded};"));

			Line(Out, "\t\t}");
		} else if Field.Optional {
			Line(Out, &format!("\t\tif ({Accessor} !== undefined) {{"));

			Line(Out, &format!("\t\t\tWire[{Key}] = {Encoded};"));

			Line(Out, "\t\t}");
		} else if Field.Nullable {
			Line(Out, &format!("\t\tif ({Accessor} === null) {{"));

			Line(Out, &format!("\t\t\tWire[{Key}] = null;"));

			Line(Out, "\t\t} else {");

			Line(Out, &format!("\t\t\tWire[{Key}] = {Encoded};"));

			Line(Out, "\t\t}");
		} else {
			Line(Out, &format!("\t\tWire[{Key}] = {Encoded};"));
		}
	}

	Line(Out, "\t\treturn Wire;");

	Line(Out, "\t},");

	Line(Out, &format!("\tdecode(Wire: unknown): {} {{", Type.Name));

	Line(
		Out,
		&format!("\t\tconst Fields = ExpectRecord(Wire, \"{}\");", Type.Name),
	);

	let mut Known:Vec<String> = Vec::new();

	for Field in &Type.Fields {
		Known.push(format!("\"{}\"", Field.Name));

		for Alias in &Field.Alias {
			Known.push(format!("\"{Alias}\""));
		}
	}

	Line(
		Out,
		&format!("\t\tconst Known = new Set<string>([{}]);", Known.join(", ")),
	);

	Line(Out, "\t\tfor (const Key of Object.keys(Fields)) {");

	Line(
		Out,
		&format!(
			"\t\t\tif (!Known.has(Key)) Fail(`{}.${{Key}}`, \"unknown field\");",
			Type.Name
		),
	);

	Line(Out, "\t\t}");

	Line(Out, "\t\tconst Out: Record<string, unknown> = {};");

	for Field in &Type.Fields {
		let Path_Expr = format!("\"{}.{}\"", Type.Name, Field.Name);

		let Decoded = Ts_Decode(&Field.Type, "Raw", &Path_Expr);

		let Assign = format!("Out[\"{}\"] = ", Field.Name);

		Line(Out, "\t\t{");

		Line(Out, &format!("\t\t\tlet Raw = Fields[\"{}\"];", Field.Name));

		for Alias in &Field.Alias {
			Line(
				Out,
				&format!(
					"\t\t\tif (Raw === undefined) Raw = Fields[\"{Alias}\"];"
				),
			);
		}

		if Field.Optional && (Field.Nullable || Is_Json(&Field.Type)) {
			Line(
				Out,
				&format!(
					"\t\t\tif (Raw !== undefined && Raw !== null) {Assign}{Decoded};"
				),
			);
		} else if Field.Optional {
			Line(
				Out,
				&format!(
					"\t\t\tif (Raw === null) Fail({Path_Expr}, \"null is not allowed\");"
				),
			);

			Line(
				Out,
				&format!("\t\t\tif (Raw !== undefined) {Assign}{Decoded};"),
			);
		} else if Field.Nullable || Is_Json(&Field.Type) {
			Line(
				Out,
				&format!(
					"\t\t\tif (Raw === undefined) Fail({Path_Expr}, \"missing required field\");"
				),
			);

			Line(
				Out,
				&format!(
					"\t\t\telse if (Raw === null) Out[\"{}\"] = null;",
					Field.Name
				),
			);

			Line(Out, &format!("\t\t\telse {Assign}{Decoded};"));
		} else {
			Line(
				Out,
				&format!(
					"\t\t\tif (Raw === undefined) Fail({Path_Expr}, \"missing required field\");"
				),
			);

			Line(
				Out,
				&format!(
					"\t\t\telse if (Raw === null) Fail({Path_Expr}, \"null is not allowed\");"
				),
			);

			Line(Out, &format!("\t\t\telse {Assign}{Decoded};"));
		}

		Line(Out, "\t\t}");
	}

	Line(Out, &format!("\t\treturn Out as unknown as {};", Type.Name));

	Line(Out, "\t},");

	Line(Out, "};\n");
}

fn Render_Ts_Tuple(Out:&mut String, Type:&Type_Def) {
	let Slots = Type
		.Items
		.iter()
		.map(|Item| format!("{}: {}", Item.Name, Ts_Type(&Item.Type)))
		.collect::<Vec<_>>()
		.join(", ");

	Line(Out, &format!("export type {} = [{Slots}];\n", Type.Name));

	Line(
		Out,
		&format!("export const {}Codec: Codec<{}> = {{", Type.Name, Type.Name),
	);

	Line(Out, &format!("\tencode(Value: {}): JsonValue {{", Type.Name));

	Line(
		Out,
		&format!("\t\tconst Items = ExpectArray(Value, \"{}\");", Type.Name),
	);

	Line(
		Out,
		&format!(
			"\t\tif (Items.length !== {}) Fail(\"{}\", `expected {} slots, received ${{Items.length}}`);",
			Type.Items.len(),
			Type.Name,
			Type.Items.len()
		),
	);

	Line(Out, "\t\treturn [");

	for (Index, Item) in Type.Items.iter().enumerate() {
		let Path_Expr = format!("\"{}[{Index}]\"", Type.Name);

		let Encoded =
			Ts_Encode(&Item.Type, &format!("Items[{Index}]"), &Path_Expr);

		Line(Out, &format!("\t\t\t{Encoded},"));
	}

	Line(Out, "\t\t];");

	Line(Out, "\t},");

	Line(Out, &format!("\tdecode(Wire: unknown): {} {{", Type.Name));

	Line(
		Out,
		&format!("\t\tconst Items = ExpectArray(Wire, \"{}\");", Type.Name),
	);

	Line(
		Out,
		&format!(
			"\t\tif (Items.length !== {}) Fail(\"{}\", `expected {} slots, received ${{Items.length}}`);",
			Type.Items.len(),
			Type.Name,
			Type.Items.len()
		),
	);

	Line(Out, "\t\treturn [");

	for (Index, Item) in Type.Items.iter().enumerate() {
		let Path_Expr = format!("\"{}[{Index}]\"", Type.Name);

		let Decoded =
			Ts_Decode(&Item.Type, &format!("Items[{Index}]"), &Path_Expr);

		Line(Out, &format!("\t\t\t{Decoded},"));
	}

	Line(Out, &format!("\t\t] as {};", Type.Name));

	Line(Out, "\t},");

	Line(Out, "};\n");
}

fn Rust_Type(Type:&Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => String::from("String"),

				"number" => String::from("f64"),

				"boolean" => String::from("bool"),

				_ => String::from("Value"),
			}
		},

		Type_Expr::Ref { Ref } => Ref.clone(),

		Type_Expr::Array { Array } => format!("Vec<{}>", Rust_Type(Array)),
	}
}

fn Snake(Name:&str) -> String {
	let Chars:Vec<char> = Name.chars().collect();

	let mut Out = String::new();

	for (Index, Char) in Chars.iter().enumerate() {
		if Index > 0 && Char.is_ascii_uppercase() {
			let Previous = Chars[Index - 1];

			if Previous.is_ascii_lowercase() || Previous.is_ascii_digit() {
				Out.push('_');
			}
		}

		Out.push(Char.to_ascii_lowercase());
	}

	Out
}

fn Upper_Snake(Name:&str) -> String {
	let Chars:Vec<char> = Name.chars().collect();

	let mut Out = String::new();

	for (Index, Char) in Chars.iter().enumerate() {
		if Index > 0 && Char.is_ascii_uppercase() {
			let Previous = Chars[Index - 1];

			if Previous.is_ascii_lowercase() || Previous.is_ascii_digit() {
				Out.push('_');
			}
		}

		Out.push(Char.to_ascii_uppercase());
	}

	Out
}

/// serde's `rename_all = "camelCase"` applied to a snake_case Rust field.
fn Serde_Camel(Field:&str) -> String {
	let mut Out = String::new();

	let mut Upper = false;

	for (Index, Char) in Field.chars().enumerate() {
		if Char == '_' {
			Upper = true;
		} else if Upper {
			Out.push(Char.to_ascii_uppercase());

			Upper = false;
		} else if Index == 0 {
			Out.push(Char.to_ascii_lowercase());
		} else {
			Out.push(Char);
		}
	}

	Out
}

/// Rust field identifier for a snake_case wire name; keywords use raw
/// identifiers.
fn Rust_Field_Identifier(Name:&str) -> String {
	let Snake = Snake(Name);

	let Keyword = matches!(
		Snake.as_str(),
		"abstract"
			| "as"
			| "async"
			| "await"
			| "become"
			| "box"
			| "break"
			| "const"
			| "continue"
			| "do"
			| "dyn"
			| "else"
			| "enum"
			| "extern"
			| "final"
			| "fn"
			| "for"
			| "if"
			| "impl"
			| "in"
			| "let"
			| "loop"
			| "macro"
			| "match"
			| "mod"
			| "move"
			| "mut"
			| "override"
			| "priv"
			| "pub"
			| "ref"
			| "return"
			| "static"
			| "struct"
			| "trait"
			| "try"
			| "type"
			| "typeof"
			| "union"
			| "unsafe"
			| "unsized"
			| "use"
			| "virtual"
			| "where"
			| "while"
			| "yield"
	);

	if Keyword { format!("r#{Snake}") } else { Snake }
}

fn Render_Rust_Struct(Out:&mut String, Type:&Type_Def) {
	Line(Out, &format!("pub struct {} {{", Type.Name));

	for Field in &Type.Fields {
		if !Field.Doc.is_empty() {
			Line(Out, &format!("\t/// {}", Field.Doc));
		}

		let Rust_Name = Snake(&Field.Name);

		let mut Attrs:Vec<String> = Vec::new();

		// `rename_all = "camelCase"` cannot round-trip acronym suffixes such
		// as `parentSessionID`; pin the exact wire spelling when it differs.
		if Serde_Camel(&Rust_Name) != Field.Name {
			Attrs.push(format!("rename = \"{}\"", Field.Name));
		}

		Attrs.extend(
			Field.Alias.iter().map(|Alias| format!("alias = \"{Alias}\"")),
		);

		if Field.Optional {
			Attrs.push(String::from("default"));

			Attrs.push(String::from(
				"skip_serializing_if = \"Option::is_none\"",
			));
		} else if Field.Nullable {
			Attrs.push(String::from("default"));
		}

		if !Attrs.is_empty() {
			Line(Out, &format!("\t#[serde({})]", Attrs.join(", ")));
		}

		let Base = Rust_Type(&Field.Type);

		let Rust_Field = if Field.Optional || Field.Nullable {
			format!("Option<{Base}>")
		} else {
			Base
		};

		Line(
			Out,
			&format!(
				"\tpub {}: {Rust_Field},",
				Rust_Field_Identifier(&Field.Name)
			),
		);
	}

	Line(Out, "}");
}

fn Render_Rust_Tuple(Out:&mut String, Type:&Type_Def) {
	Line(Out, &format!("pub struct {}(", Type.Name));

	for Item in &Type.Items {
		if !Item.Doc.is_empty() {
			Line(Out, &format!("\t/// {}", Item.Doc));
		}

		Line(
			Out,
			&format!(
				"\t/// Slot `{}` ({}).",
				Item.Name,
				Upper_Snake(&Item.Name)
			),
		);

		Line(Out, &format!("\tpub {},", Rust_Type(&Item.Type)));
	}

	Line(Out, ");");
}

/// Authored round-trip tests emitted into the generated Rust module.
const Rust_Tests:&str = r#"#[cfg(test)]
mod Test {
	use super::*;
	use serde_json::json;

	#[test]
	fn Round_Trips_StatusBar_Entry_Payload() {
		let Wire = json!({ "id": "entry-1", "text": "$(check) Ready", "alignment": 0, "priority": 7.0 });
		let Parsed: StatusBarEntryPayload = serde_json::from_value(Wire.clone()).expect("decode");
		assert_eq!(Parsed.id, "entry-1");
		assert_eq!(Parsed.text, "$(check) Ready");
		assert_eq!(serde_json::to_value(&Parsed).expect("encode"), Wire);
	}

	#[test]
	fn Decodes_StatusBar_Alias_Spelling() {
		let Parsed: StatusBarEntryPayload = serde_json::from_value(json!({ "handle": "entry-2", "text": "Ready" })).expect("decode");
		assert_eq!(Parsed.id, "entry-2");
	}

	#[test]
	fn Round_Trips_SCM_Raw_Resource_Tuple() {
		let Wire = json!([1.0, { "scheme": "file", "path": "/a.ts" }, [{ "id": "diff-modified" }, null], "tooltip", true, false, "modified", null, null, null]);
		let Parsed: SCMRawResource = serde_json::from_value(Wire.clone()).expect("decode");
		assert_eq!(Parsed.0, 1.0);
		assert_eq!(serde_json::to_value(&Parsed).expect("encode"), Wire);
	}

	#[test]
	fn Round_Trips_Storage_Entry() {
		let Wire = json!({ "key": "workbench.panel", "value": { "open": true, "width": 420 } });
		let Parsed: StorageEntryDTO = serde_json::from_value(Wire.clone()).expect("decode");
		assert_eq!(Parsed.key, "workbench.panel");
		assert_eq!(serde_json::to_value(&Parsed).expect("encode"), Wire);
	}

	#[test]
	fn Encodes_Output_Wire_Names() {
		let Create = OutputCreateDTO { id: String::from("git"), name: String::from("Git") };
		assert_eq!(serde_json::to_value(&Create).expect("encode"), json!({ "id": "git", "name": "Git" }));
		let Append = OutputAppendDTO { channel: String::from("git"), value: String::from("line\n") };
		assert_eq!(serde_json::to_value(&Append).expect("encode"), json!({ "channel": "git", "value": "line\n" }));
		let Replace = OutputReplaceDTO { channel: String::from("git"), value: String::from("all") };
		assert_eq!(serde_json::to_value(&Replace).expect("encode"), json!({ "channel": "git", "value": "all" }));
		let Clear = OutputClearDTO { channel: String::from("git") };
		assert_eq!(serde_json::to_value(&Clear).expect("encode"), json!({ "channel": "git" }));
		let Show = OutputShowDTO { channel: String::from("git"), preserve_focus: Some(true), visible: None };
		assert_eq!(serde_json::to_value(&Show).expect("encode"), json!({ "channel": "git", "preserveFocus": true }));
		let Quiet = OutputShowDTO { channel: String::from("git"), preserve_focus: None, visible: None };
		assert_eq!(serde_json::to_value(&Quiet).expect("encode"), json!({ "channel": "git" }));
		let Hide = OutputHideDTO { channel: String::from("git") };
		assert_eq!(serde_json::to_value(&Hide).expect("encode"), json!({ "channel": "git" }));
		let Dispose = OutputDisposeDTO { channel: String::from("git") };
		assert_eq!(serde_json::to_value(&Dispose).expect("encode"), json!({ "channel": "git" }));
	}

	#[test]
	fn Decodes_Legacy_Output_Aliases() {
		let Append: OutputAppendDTO = serde_json::from_value(json!({ "channel": "git", "text": "legacy" })).expect("decode append");
		assert_eq!(Append.value, "legacy");
		let Replace: OutputReplaceDTO = serde_json::from_value(json!({ "name": "git", "text": "legacy" })).expect("decode replace");
		assert_eq!(Replace.channel, "git");
		assert_eq!(Replace.value, "legacy");
		let Create: OutputCreateDTO = serde_json::from_value(json!({ "handle": "git", "name": "Git" })).expect("decode create");
		assert_eq!(Create.id, "git");
		let Hidden: OutputShowDTO = serde_json::from_value(json!({ "handle": "git", "visible": false })).expect("decode show");
		assert_eq!(Hidden.channel, "git");
		assert_eq!(Hidden.visible, Some(false));
	}

	#[test]
	fn Round_Trips_Acronym_Wire_Name() {
		let Wire = json!({ "parentSessionID": "session-1" });
		let Parsed: IStartDebuggingOptions = serde_json::from_value(Wire.clone()).expect("decode");
		assert_eq!(Parsed.parent_session_id, Some(Value::String(String::from("session-1"))));
		assert_eq!(serde_json::to_value(&Parsed).expect("encode"), Wire);
	}
}
"#;

/// Render the Rust DTO module.
pub fn Rust(Output:&Output) -> String {
	let mut Out = String::new();

	Line(
		&mut Out,
		&format!(
			"//! # Generated::Contract::CrossLanguage: generated cross-language DTOs ({})",
			Contract_Names(&Output.Types).join(", ")
		),
	);

	Line(&mut Out, "//!");

	Line(&mut Out, "//! ## Contract");

	Line(&mut Out, "//!");

	Line(
		&mut Out,
		&format!(
			"//! - Generated from `{}` (sha256 `{}`) by",
			Facts::Schema_Source,
			Output.Source_Digest
		),
	);

	Line(
		&mut Out,
		"//!   `Maintain Contract CrossLanguage` (`Maintain.Contract.CrossLanguage`, `cross-language/1`);",
	);

	Line(
		&mut Out,
		"//!   `MUST NOT` be edited by hand. Regen: `cargo run -q -p Maintain -- Contract`.",
	);

	Line(
		&mut Out,
		"//! - Wire field names are camelCase; Rust fields are snake_case with serde `rename_all = \"camelCase\"`,",
	);

	Line(
		&mut Out,
		"//!   explicit `rename` when an acronym suffix does not round-trip (for example `parentSessionID`),",
	);

	Line(
		&mut Out,
		"//!   `skip_serializing_if = \"Option::is_none\"` for optional fields and `alias` for historical spellings.",
	);

	Line(
		&mut Out,
		"//! - Optional nullable fields normalize `null` to absent on both sides; non-optional nullable fields",
	);

	Line(&mut Out, "//!   serialize `None` as `null`.");

	Line(&mut Out, "//!");

	Line(&mut Out, "//! ## Limits");

	Line(&mut Out, "//!");

	Line(
		&mut Out,
		"//! - `json` slots are opaque `serde_json::Value`; the shared URI codec owns their inner shape.",
	);

	Line(
		&mut Out,
		"//! - Wired as `Common::Generated::Contract::CrossLanguage`; Mountain/Vine producers construct",
	);

	Line(
		&mut Out,
		"//!   these structs directly, so any field rename is checked by the Rust compiler.",
	);

	Line(&mut Out, "");

	Line(&mut Out, &Generator().Banner(false));

	Line(&mut Out, "");

	for Type in &Output.Types {
		if !Type.Doc.is_empty() {
			Line(&mut Out, &format!("/// {}", Type.Doc));
		}

		Line(
			&mut Out,
			"#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]",
		);

		if Type.Kind == "struct" {
			Line(&mut Out, "#[serde(rename_all = \"camelCase\")]");

			Render_Rust_Struct(&mut Out, Type);
		} else if Type.Kind == "tuple" {
			Render_Rust_Tuple(&mut Out, Type);
		}

		Line(&mut Out, "");
	}

	Out.push_str(Rust_Tests);

	Line(&mut Out, "");

	Line(&mut Out, "use serde::{Deserialize, Serialize};");

	Line(&mut Out, "use serde_json::Value;");

	Out
}

/// Number of check rows at one level.
fn Count(Output:&Output, Level:&str) -> usize {
	Output.Checks.iter().filter(|Each| Each.Level == Level).count()
}

/// Computed structural invariants of the derivation.
pub fn Invariants(Output:&Output) -> Vec<Hosted::Certificate::Invariant> {
	use Hosted::Certificate::Invariant;

	let Errors = Count(Output, "error");

	let Pass = Count(Output, "pass");

	let Contracts = Contract_Names(&Output.Types);

	let Types_Ok = Output.Schema == Output_Schema
		&& !Output.Types.is_empty()
		&& Output.Types.iter().all(|Each| {
			!Each.Name.is_empty()
				&& !Each.Contract.is_empty()
				&& (Each.Kind == "struct" || Each.Kind == "tuple")
		});

	vec![
		Invariant {
			ID:String::from("Schema"),

			Ok:Output.Schema == Output_Schema,

			Detail:Output.Schema.clone(),
		},
		Invariant {
			ID:String::from("Types"),

			Ok:Types_Ok,

			Detail:format!(
				"types={} contracts={}",
				Output.Types.len(),
				Contracts.len()
			),
		},
		Invariant {
			ID:String::from("Checks"),

			Ok:Errors == 0,

			Detail:format!(
				"pass={Pass} errors={Errors} warnings={}",
				Count(Output, "warning")
			),
		},
	]
}
