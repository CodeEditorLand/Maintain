//! # Contract::Render: deterministic TypeScript codecs and Rust DTOs
//!
//! ## Contract
//!
//! - `TypeScript_Runtime(&Output)`: renders
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.
//!   ts` — the shared compact positional codec runtime (`Define_Codec`,
//!   `Define_Tuple_Codec`, primitive tags, field modes, thunked references and
//!   array type descriptors) imported by the shared and family modules. It is
//!   not re-exported by the compatibility barrel, so the barrel's export
//!   surface stays unchanged.
//! - `TypeScript_Shared(&Output)`: renders
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts` —
//!   the shared `Codec`/`JSONValue` runtime surface plus the DTO types
//!   referenced by another contract family (closed over the shared types' own
//!   references), importing `JSONValue` from the shared Common Boundary owner
//!   (`Element/Common/TypeScript/Function/Boundary.ts`) instead of inlining it;
//!   shared DTO codecs use the compact positional runtime.
//! - `TypeScript_Family(&Output, <Family>)`: renders one contract family as
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage/<Family>.ts` —
//!   only that family's generated interfaces/tuple types plus compact
//!   positional `Define_Codec`/`Define_Tuple_Codec` rows whose `encode`/
//!   `decode` bodies live in `CodecRuntime`, importing `Codec`, `JSONValue` and
//!   any shared DTO types from `./Shared.js`.
//! - `TypeScript(&Output)`: renders the compatibility barrel
//!   `Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts`
//!   re-exporting `Shared` and every family module in schema contract order, so
//!   existing exports/values/order are unchanged while consumers that need one
//!   family evaluate only that module.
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
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

/// Repository-relative path of the generated TypeScript module.
pub const TypeScript_Path:&str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage.ts";

/// Repository-relative directory of the generated per-family TypeScript
/// modules.
pub const TypeScript_Directory:&str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage";

/// Repository-relative path of the generated shared TypeScript module.
pub const TypeScript_Shared_Path:&str =
	"Element/Common/TypeScript/Generated/Contract/CrossLanguage/Shared.ts";

/// Repository-relative path of the generated shared compact codec runtime
/// module.
pub const TypeScript_Runtime_Path:&str = "Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.ts";

/// Repository-relative path of one generated contract-family TypeScript module.
pub fn TypeScript_Path_Of(Family:&str) -> String {
	format!("{TypeScript_Directory}/{Family}.ts")
}

/// Repository-relative path of the generated Rust module.
pub const Rust_Path:&str =
	"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs";

/// Repository-relative path of the generated contract module index.
pub const Module_Path:&str =
	"Element/Common/Configuration/Source/Generated/Contract.rs";

/// Render the generated contract module index.
pub fn Module() -> String {
	let mut Out = String::new();

	Line(
		&mut Out,
		"//! # Common::Generated::Contract: generated cross-language contract codecs",
	);

	Line(&mut Out, "//!");

	Line(&mut Out, "//! ## Contract");

	Line(&mut Out, "//!");

	Line(
		&mut Out,
		"//! - `CrossLanguage`: serde DTO structs generated from the one authored",
	);

	Line(
		&mut Out,
		"//!   `Element/Maintain/CodegenContract/Source/Contract/{Facts,Families}` schema",
	);

	Line(
		&mut Out,
		"//!   by `Maintain.Codegen.DTO` (`dto/7`). Rust producers construct these",
	);

	Line(
		&mut Out,
		"//!   structs instead of hand `json!` payloads; camelCase wire names (including",
	);

	Line(
		&mut Out,
		"//!   acronym suffixes such as `parentSessionID`) are generated, not maintained",
	);

	Line(&mut Out, "//!   by callers.");

	Line(&mut Out, "//!");

	Line(&mut Out, "//! ## Limits");

	Line(&mut Out, "//!");

	Line(
		&mut Out,
		"//! - Generated bytes; edit the Maintain schema/renderer and regenerate",
	);

	Line(&mut Out, "//!   `Maintain Codegen DTO` (the `dto/7` domain).");

	Line(&mut Out, "");

	Line(&mut Out, "pub mod CrossLanguage;");

	Out
}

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

				_ => String::from("JSONValue"),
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

/// Compact field mode: 0 required, 1 required nullable/JSON, 2 optional,
/// 3 optional nullable/JSON.
fn Field_Mode(Field:&Field) -> u8 {
	let JSON = Is_JSON(&Field.Type);

	if Field.Optional && (Field.Nullable || JSON) {
		3
	} else if Field.Optional {
		2
	} else if Field.Nullable || JSON {
		1
	} else {
		0
	}
}

/// Compact field type descriptor: `0` string, `1` number, `2` boolean,
/// `3` JSON, `() => <Ref>Codec` or `[<Inner>]`.
fn Ts_Type_Spec(Type:&Type_Expr) -> String {
	match Type {
		Type_Expr::Primitive(Name) => {
			match Name.as_str() {
				"string" => String::from("0"),

				"number" => String::from("1"),

				"boolean" => String::from("2"),

				_ => String::from("3"),
			}
		},

		Type_Expr::Ref { Ref } => format!("() => {Ref}Codec"),

		Type_Expr::Array { Array } => {
			format!("[{}]", Ts_Type_Spec(Array))
		},
	}
}

fn Is_JSON(Type:&Type_Expr) -> bool {
	matches!(Type, Type_Expr::Primitive(Name) if Name == "json")
}

/// Import the compact codec factories a rendered module body calls.
fn Runtime_Import(Body:&str) -> String {
	let mut Names:Vec<&str> = Vec::new();

	if Body.contains("Define_Codec<") {
		Names.push("Define_Codec");
	}

	if Body.contains("Define_Tuple_Codec<") {
		Names.push("Define_Tuple_Codec");
	}

	if Names.is_empty() {
		return String::new();
	}

	let mut Out = String::from("import {\n");

	for Name in Names {
		let _ = write!(Out, "\t{Name},\n");
	}

	Out.push_str("} from \"./CodecRuntime.js\";\n\n");

	Out
}

/// Import `type JSONValue` from the shared Boundary owner.
fn Boundary_Type_Import() -> String {
	String::from(
		"import {\n\ttype JSONValue,\n} from \"../../../Function/Boundary.js\";\n\n",
	)
}

/// Import the shared runtime surface and shared DTO types a family uses.
fn Shared_Import(
	Refs:&BBTreeSet<String>,

	Needs_Codec:bool,

	Needs_JSONValue:bool,
) -> String {
	let mut Specifiers:Vec<(String, String)> = Vec::new();

	for Ref in Refs {
		Specifiers.push((Ref.clone(), format!("{Ref}Codec")));

		Specifiers.push((Ref.clone(), format!("type {Ref}")));
	}

	if Needs_Codec {
		Specifiers.push((String::from("Codec"), String::from("type Codec")));
	}

	if Needs_JSONValue {
		Specifiers
			.push((String::from("JSONValue"), String::from("type JSONValue")));
	}

	Specifiers.sort();

	let mut Out = String::from("import {\n");

	for (_, Spec) in Specifiers {
		let _ = write!(Out, "\t{Spec},\n");
	}

	Out.push_str("} from \"./Shared.js\";\n\n");

	Out
}

fn Type_Expr_References(Type:&Type_Expr, Refs:&mut BBTreeSet<String>) {
	match Type {
		Type_Expr::Primitive(_) => {},

		Type_Expr::Ref { Ref } => {
			Refs.insert(Ref.clone());
		},

		Type_Expr::Array { Array } => Type_Expr_References(Array, Refs),
	}
}

fn Type_References(Type:&Type_Def) -> BBTreeSet<String> {
	let mut Refs:BBTreeSet<String> = BBTreeSet::new();

	for Field in &Type.Fields {
		Type_Expr_References(&Field.Type, &mut Refs);
	}

	for Item in &Type.Items {
		Type_Expr_References(&Item.Type, &mut Refs);
	}

	Refs
}

/// DTO type names emitted in the shared module: types referenced from another
/// contract family, transitively closed over the shared types' own references
/// so `Shared.ts` never imports a family module.
pub fn Shared_Names(Output:&Output) -> BBTreeSet<String> {
	let mut Owners:BBTreeMap<&str, &str> = BBTreeMap::new();

	for Type in &Output.Types {
		Owners.insert(Type.Name.as_str(), Type.Contract.as_str());
	}

	let mut Shared:BBTreeSet<String> = BBTreeSet::new();

	for Type in &Output.Types {
		for Ref in Type_References(Type) {
			if let Some(Owner) = Owners.get(Ref.as_str()) {
				if *Owner != Type.Contract.as_str() {
					Shared.insert(Ref);
				}
			}
		}
	}

	loop {
		let mut Added = false;

		for Type in &Output.Types {
			if !Shared.contains(&Type.Name) {
				continue;
			}

			for Ref in Type_References(Type) {
				if Owners.contains_key(Ref.as_str())
					&& Shared.insert(Ref.clone())
				{
					Added = true;
				}
			}
		}

		if !Added {
			break;
		}
	}

	Shared
}

/// Distinct contract families in schema order of first occurrence.
pub fn Contract_Names(Types:&[Type_Def]) -> Vec<String> {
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
	::CodegenDTOModel::Model::Provenance_Generator()
}

fn Render_Ts_Type(Out:&mut String, Type:&Type_Def) {
	if !Type.Doc.is_empty() {
		Line(Out, &format!("/** {} */", Type.Doc));
	}

	if Type.Kind == "struct" {
		Render_Ts_Struct(Out, Type);
	} else if Type.Kind == "tuple" {
		Render_Ts_Tuple(Out, Type);
	}
}

/// Render one type's TypeScript block into its own chunk.
fn Render_Ts_Chunk(Type:&Type_Def) -> String {
	let mut Chunk = String::new();

	Render_Ts_Type(&mut Chunk, Type);

	Chunk
}

/// Render independent TypeScript type chunks concurrently on the shared
/// Maintain pool and concatenate them in schema order, so the module bytes
/// equal a sequential pass.
fn Render_Ts_Chunks(Types:&[&Type_Def]) -> String {
	let Chunks:Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		Types,
		|Type| {
			Ok::<String, ::Generator::Runtime::Error::Enum>(Render_Ts_Chunk(
				Type,
			))
		},
	)
	.unwrap_or_else(|_| Types.iter().map(|Type| Render_Ts_Chunk(Type)).collect());

	Chunks.concat()
}

fn Trim_Trailing_Blank(Out:&mut String) {
	// One trailing newline; no trailing blank line (mirrors the goldens).
	while Out.ends_with("\n\n") {
		Out.pop();
	}
}

/// Render the shared TypeScript module: the `Codec`/`JSONValue` runtime surface
/// and the DTO types referenced across contract families.
pub fn TypeScript_Shared(Output:&Output) -> String {
	let Shared = Shared_Names(Output);

	let Types:Vec<&Type_Def> = Output
		.Types
		.iter()
		.filter(|Each| Shared.contains(&Each.Name))
		.collect();

	let Body = Render_Ts_Chunks(&Types);

	let mut Out = Generator().Code_Preamble(
		None,
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			String::from("Contracts: Shared."),
			String::from(
				"Shared runtime codec surface and the DTO types referenced \
				 across contract families.",
			),
		],
	);

	Out.push_str(&Boundary_Type_Import());

	Out.push_str(&Runtime_Import(&Body));

	Out.push_str("export type { JSONValue };\n\n");

	Out.push_str(
		"/** Runtime codec: encode validates and emits canonical wire JSON; \
		 decode validates and rejects drift. */\n",
	);

	Out.push_str(
		"export interface Codec<T> {\n\tencode(Value: T): JSONValue;\n\t\
		 decode(Wire: unknown): T;\n}\n\n",
	);

	Out.push_str(&Body);

	Trim_Trailing_Blank(&mut Out);

	Out
}

/// Render one contract family as a TypeScript module: that family's non-shared
/// DTO interfaces/tuples and codecs only.
pub fn TypeScript_Family(Output:&Output, Family:&str) -> String {
	let Shared = Shared_Names(Output);

	let Types:Vec<&Type_Def> = Output
		.Types
		.iter()
		.filter(|Each| Each.Contract == Family && !Shared.contains(&Each.Name))
		.collect();

	let Body = Render_Ts_Chunks(&Types);

	let mut Refs:BBTreeSet<String> = BBTreeSet::new();

	for Type in &Types {
		for Ref in Type_References(Type) {
			if Shared.contains(&Ref) {
				Refs.insert(Ref);
			}
		}
	}

	let Needs_Codec = Body.contains("Codec<");

	let Needs_JSONValue = Body.contains("JSONValue");

	let mut Out = Generator().Code_Preamble(
		None,
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			format!("Contracts: {Family}."),
		],
	);

	Out.push_str(&Runtime_Import(&Body));

	if Needs_Codec || Needs_JSONValue || !Refs.is_empty() {
		Out.push_str(&Shared_Import(&Refs, Needs_Codec, Needs_JSONValue));
	}

	Out.push_str(&Body);

	Trim_Trailing_Blank(&mut Out);

	Out
}

/// Render the compatibility barrel re-exporting the shared module and every
/// contract-family module in schema contract order.
pub fn TypeScript(Output:&Output) -> String {
	let Families = Contract_Names(&Output.Types);

	let mut Out = Generator().Code_Preamble(
		None,
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			format!("Contracts: {}.", Families.join(", ")),
			String::from(
				"Split layout: Shared.ts holds the runtime codec surface and \
				 cross-family DTO types; CodecRuntime.ts holds the compact \
				 positional codec runtime; one module per contract family; this \
				 compatibility barrel re-exports Shared and every family module.",
			),
		],
	);

	Out.push_str("export * from \"./CrossLanguage/Shared.js\";\n\n");

	for Family in &Families {
		let _ =
			write!(Out, "export * from \"./CrossLanguage/{Family}.js\";\n\n");
	}

	Trim_Trailing_Blank(&mut Out);

	Out
}

/// Shared compact positional codec runtime body.
const TypeScript_Runtime_Body:&str = r#"import {
	ExpectArray,
	ExpectBoolean,
	ExpectJSON,
	ExpectNumber,
	ExpectRecord,
	ExpectString,
	FailBoundary,
} from "../../../Function/Boundary.js";

import {
	type Codec,
	type JSONValue,
} from "./Shared.js";

/** Primitive field tags: 0 string, 1 number, 2 boolean, 3 JSON. */
export type PrimitiveTag = 0 | 1 | 2 | 3;

/** Field modes: 0 required, 1 required nullable/JSON, 2 optional, 3 optional nullable/JSON. */
export type FieldMode = 0 | 1 | 2 | 3;

/** Runtime codec shape accepted by compact field descriptors. */
export type FieldCodec = {
	encode(Value: never): JSONValue;
	decode(Wire: unknown): unknown;
};

/** One field type: primitive tag, thunked codec reference, or array element type. */
export type FieldType = PrimitiveTag | (() => FieldCodec) | readonly FieldType[];

/** One positional field row: wire name, mode, type and decode-only aliases. */
export type FieldRow = readonly [
	Name: string,
	Mode: FieldMode,
	Type: FieldType,
	Aliases?: readonly string[],
];

function Encode_Type(Type: FieldType, Value: unknown, Path: string): JSONValue {
	if (typeof Type === "number") {
		switch (Type) {
			case 0:
				return ExpectString(Value, Path);
			case 1:
				return ExpectNumber(Value, Path);
			case 2:
				return ExpectBoolean(Value, Path);
			default:
				return ExpectJSON(Value, Path);
		}
	}
	if (typeof Type === "function") return Type().encode(Value as never);
	return ExpectArray(Value, Path).map((Item, Index) =>
		Encode_Type(Type[0]!, Item, `${Path}[${Index}]`),
	);
}

function Decode_Type(Type: FieldType, Value: unknown, Path: string): unknown {
	if (typeof Type === "number") {
		switch (Type) {
			case 0:
				return ExpectString(Value, Path);
			case 1:
				return ExpectNumber(Value, Path);
			case 2:
				return ExpectBoolean(Value, Path);
			default:
				return ExpectJSON(Value, Path);
		}
	}
	if (typeof Type === "function") return Type().decode(Value);
	return ExpectArray(Value, Path).map((Item, Index) =>
		Decode_Type(Type[0]!, Item, `${Path}[${Index}]`),
	);
}

/** Build one strict struct codec from positional field rows. */
export function Define_Codec<T>(
	Name: string,
	Rows: readonly FieldRow[],
): Codec<T> {
	const Known = new Set<string>();
	for (const [Field, , , Aliases] of Rows) {
		Known.add(Field);
		if (Aliases !== undefined) {
			for (const Alias of Aliases) Known.add(Alias);
		}
	}
	return {
		encode(Value: T): JSONValue {
			const Source = Value as unknown as Record<string, unknown>;
			const Wire: Record<string, JSONValue> = {};
			for (const [Field, Mode, Type] of Rows) {
				const Item = Source[Field];
				const Path = `${Name}.${Field}`;
				if (Mode === 3) {
					if (Item !== undefined && Item !== null) {
						Wire[Field] = Encode_Type(Type, Item, Path);
					}
				} else if (Mode === 2) {
					if (Item !== undefined) {
						Wire[Field] = Encode_Type(Type, Item, Path);
					}
				} else if (Mode === 1) {
					Wire[Field] =
						Item === null ? null : Encode_Type(Type, Item, Path);
				} else {
					Wire[Field] = Encode_Type(Type, Item, Path);
				}
			}
			return Wire;
		},
		decode(Wire: unknown): T {
			const Fields = ExpectRecord(Wire, Name);
			for (const Key of Object.keys(Fields)) {
				if (!Known.has(Key)) {
					FailBoundary(
						`${Name}.${Key}`,
						"unknown field",
						"UnknownField",
					);
				}
			}
			const Out: Record<string, unknown> = {};
			for (const [Field, Mode, Type, Aliases] of Rows) {
				let Raw = Fields[Field];
				if (Aliases !== undefined) {
					for (const Alias of Aliases) {
						if (Raw === undefined) Raw = Fields[Alias];
					}
				}
				const Path = `${Name}.${Field}`;
				if (Mode === 3) {
					if (Raw !== undefined && Raw !== null) {
						Out[Field] = Decode_Type(Type, Raw, Path);
					}
				} else if (Mode === 2) {
					if (Raw === null) {
						FailBoundary(
							Path,
							"null is not allowed",
							"NullNotAllowed",
						);
					}
					if (Raw !== undefined) {
						Out[Field] = Decode_Type(Type, Raw, Path);
					}
				} else if (Mode === 1) {
					if (Raw === undefined) {
						FailBoundary(
							Path,
							"missing required field",
							"MissingField",
						);
					} else if (Raw === null) {
						Out[Field] = null;
					} else {
						Out[Field] = Decode_Type(Type, Raw, Path);
					}
				} else if (Raw === undefined) {
					FailBoundary(
						Path,
						"missing required field",
						"MissingField",
					);
				} else if (Raw === null) {
					FailBoundary(Path, "null is not allowed", "NullNotAllowed");
				} else {
					Out[Field] = Decode_Type(Type, Raw, Path);
				}
			}
			return Out as unknown as T;
		},
	};
}

/** Build one strict tuple codec from positional slot types. */
export function Define_Tuple_Codec<T>(
	Name: string,
	Types: readonly FieldType[],
): Codec<T> {
	const Count = Types.length;
	return {
		encode(Value: T): JSONValue {
			const Items = ExpectArray(Value, Name);
			if (Items.length !== Count) {
				FailBoundary(
					Name,
					`expected ${Count} slots, received ${Items.length}`,
				);
			}
			const Out: JSONValue[] = [];
			for (let Index = 0; Index < Count; Index += 1) {
				Out.push(
					Encode_Type(
						Types[Index]!,
						Items[Index],
						`${Name}[${Index}]`,
					),
				);
			}
			return Out;
		},
		decode(Wire: unknown): T {
			const Items = ExpectArray(Wire, Name);
			if (Items.length !== Count) {
				FailBoundary(
					Name,
					`expected ${Count} slots, received ${Items.length}`,
				);
			}
			const Out: unknown[] = [];
			for (let Index = 0; Index < Count; Index += 1) {
				Out.push(
					Decode_Type(
						Types[Index]!,
						Items[Index],
						`${Name}[${Index}]`,
					),
				);
			}
			return Out as unknown as T;
		},
	};
}
"#;

/// Render the shared compact positional codec runtime module.
pub fn TypeScript_Runtime(Output:&Output) -> String {
	let mut Out = Generator().Code_Preamble(
		None,
		&[
			format!(
				"Source: {} (sha256 {}).",
				Facts::Schema_Source,
				Output.Source_Digest
			),
			String::from("Contracts: Shared."),
			String::from(
				"Compact positional codec runtime shared by the \
				 CrossLanguage contract modules.",
			),
		],
	);

	Out.push_str(TypeScript_Runtime_Body);

	Trim_Trailing_Blank(&mut Out);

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
		&format!(
			"export const {}Codec: Codec<{}> = Define_Codec<{}>(\"{}\", [",
			Type.Name, Type.Name, Type.Name, Type.Name
		),
	);

	for Field in &Type.Fields {
		let Mode = Field_Mode(Field);

		let Spec = Ts_Type_Spec(&Field.Type);

		let Aliases = match Field.Alias.is_empty() {
			true => String::new(),

			false => {
				let Names:Vec<String> = Field
					.Alias
					.iter()
					.map(|Alias| format!("\"{Alias}\""))
					.collect();

				format!(", [{}]", Names.join(", "))
			},
		};

		Line(Out, &format!("\t[\"{}\", {Mode}, {Spec}{Aliases}],", Field.Name));
	}

	Line(Out, "]);\n");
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
		&format!(
			"export const {}Codec: Codec<{}> = Define_Tuple_Codec<{}>(\"{}\", [",
			Type.Name, Type.Name, Type.Name, Type.Name
		),
	);

	for Item in &Type.Items {
		Line(Out, &format!("\t{},", Ts_Type_Spec(&Item.Type)));
	}

	Line(Out, "]);\n");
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
		&format!(
			"//!   `{}` (`{}`, `{}`);",
			::CodegenDTOModel::Model::Producer,
			::CodegenDTOModel::Model::Domain_ID,
			::CodegenDTOModel::Model::Domain_Version
		),
	);

	Line(
		&mut Out,
		&format!(
			"//!   `MUST NOT` be edited by hand. Regen: `{}`.",
			::CodegenDTOModel::Model::Regen
		),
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

	let Types:Vec<&Type_Def> = Output.Types.iter().collect();

	let Chunks:Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Types,
		|Type| {
			Ok::<String, ::Generator::Runtime::Error::Enum>(
				Render_Rust_Chunk(Type),
			)
		},
	)
	.unwrap_or_else(|_| {
		Types.iter().map(|Type| Render_Rust_Chunk(Type)).collect()
	});

	for Chunk in Chunks {
		Out.push_str(&Chunk);
	}

	Out.push_str(Rust_Tests);

	Line(&mut Out, "");

	Line(&mut Out, "use serde::{Deserialize, Serialize};");

	Line(&mut Out, "use serde_json::Value;");

	Out
}

/// Render one type's Rust block into its own chunk.
fn Render_Rust_Chunk(Type:&Type_Def) -> String {
	let mut Chunk = String::new();

	if !Type.Doc.is_empty() {
		Line(&mut Chunk, &format!("/// {}", Type.Doc));
	}

	Line(
		&mut Chunk,
		"#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]",
	);

	if Type.Kind == "struct" {
		Line(&mut Chunk, "#[serde(rename_all = \"camelCase\")]");

		Render_Rust_Struct(&mut Chunk, Type);
	} else if Type.Kind == "tuple" {
		Render_Rust_Tuple(&mut Chunk, Type);
	}

	Line(&mut Chunk, "");

	Chunk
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

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
