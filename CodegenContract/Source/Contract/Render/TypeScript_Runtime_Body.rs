//! # Contract::Render::TypeScript_Runtime_Body: one authored Contract renderer constant
//!
//! ## Contract
//!
//! - `Const`: the former `Contract::Render::TypeScript_Runtime_Body` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Contract::Render` router; rendered bytes are unchanged.

/// Shared compact positional codec runtime body.
pub(super) const Const: &str = r#"import {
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

import {
	type Container,
	type Kind,
	type NoticeID,
} from "@codeeditorland/common/Target/Function/Container.js";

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

/** Build one strict Container-row struct codec: flat wire JSON <-> Container<Subject>. */
export function Define_Container_Codec<Subject extends Kind>(
	Name: string,
	Rows: readonly FieldRow[],
	Create: (NoticeID: NoticeID, Body: Subject["Body"]) => Container<Subject>,
): Codec<Container<Subject>> {
	const Body = Define_Codec<Subject["Body"]>(Name, Rows);
	return {
		encode(Row: Container<Subject>): JSONValue {
			return Body.encode(Row.Body);
		},
		decode(Wire: unknown): Container<Subject> {
			return Create(Name, Body.decode(Wire));
		},
	};
}

/** Build one strict Container-row tuple codec: flat wire tuple <-> Container<Subject>. */
export function Define_Tuple_Container_Codec<Subject extends Kind>(
	Name: string,
	Types: readonly FieldType[],
	Create: (NoticeID: NoticeID, Body: Subject["Body"]) => Container<Subject>,
): Codec<Container<Subject>> {
	const Body = Define_Tuple_Codec<Subject["Body"]>(Name, Types);
	return {
		encode(Row: Container<Subject>): JSONValue {
			return Body.encode(Row.Body);
		},
		decode(Wire: unknown): Container<Subject> {
			return Create(Name, Body.decode(Wire));
		},
	};
}
"#;


use super::super::{
	Facts,
	Model::{Field, Output, Output_Schema, Type_Def, Type_Expr},
};

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
