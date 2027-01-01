//! # CodegenReverse::Reverse::RenderProtocol: render the typed ExtHost protocol projection
//!
//! ## Contract
//!
//! - `Fn(Protocol:&Project::Protocol::Struct) -> Type<String>`: render the
//!   typed `ReverseProtocolProxyRow`, `ReverseProtocolShapeRow`,
//!   `ReverseProtocolProxies` and `ReverseProtocolShapes` projection from the
//!   derived ExtHost protocol projection as one shared string pool
//!   (`ReverseProtocolStrings`) plus positional numeric rows (`[ID, Interface]`
//!   proxy rows and `[Name, ...Methods]` shape rows) decoded at load by thin
//!   `DecodeReverseProtocol*Row` helpers. The exported row interfaces, arrays,
//!   row order and values are unchanged; the shared write stage gates the
//!   emitted `.ts` once at its real path.
//! - `MUST` render rows in the deterministic order the derivation produced and
//!   never re-filter, re-order or de-duplicate rows (mechanism: one pass over
//!   the projection; only repeated strings are interned in the shared pool).
//! - Refuses a non-`String` refusal as `Enum::Manifest`; the write stage owns
//!   the TypeScript gate.
//!
//! ## Limits
//!
//! - Renders only the ExtHost proxy rows and `$` method names; MainThread
//!   shapes, signatures, holes and inherited members stay out of the
//!   projection.

/// Render the typed ExtHost protocol projection.
///
/// Never fails; the caller's write stage gates the emitted TypeScript.
pub fn Fn(Protocol: &Projection) -> ErrorResultType<String> {
	let mut Pool: Vec<String> = Vec::new();

	let mut Pool_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Proxy_Indexed: Vec<(usize, usize)> =
		Vec::with_capacity(Protocol.Proxies.len());

	for Row in &Protocol.Proxies {
		let ID = Intern(&mut Pool, &mut Pool_Index, &Row.ID);

		let Interface = Intern(&mut Pool, &mut Pool_Index, &Row.Interface);

		Proxy_Indexed.push((ID, Interface));
	}

	let mut Shape_Indexed: Vec<(usize, Vec<usize>)> =
		Vec::with_capacity(Protocol.Shapes.len());

	for Row in &Protocol.Shapes {
		let Name = Intern(&mut Pool, &mut Pool_Index, &Row.Name);

		let mut Methods: Vec<usize> = Vec::with_capacity(Row.Methods.len());

		for Method in &Row.Methods {
			Methods.push(Intern(&mut Pool, &mut Pool_Index, Method));
		}

		Shape_Indexed.push((Name, Methods));
	}

	let Proxy_Values: Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Proxy_Indexed,
		|Entry: &(usize, usize)| -> ErrorResultType<String> {
			let (ID, Interface) = *Entry;

			Ok(format!("\t[{ID}, {Interface}],"))
		},
	)?;

	let Shape_Values: Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Shape_Indexed,
		|Entry: &(usize, Vec<usize>)| -> ErrorResultType<String> {
			let (Name, Methods) = Entry;

			let mut Parts: Vec<String> = Vec::with_capacity(Methods.len() + 1);

			Parts.push(Name.to_string());

			for Method in Methods {
				Parts.push(Method.to_string());
			}

			Ok(format!("\t[{}],", Parts.join(", ")))
		},
	)?;

	let Pool_Lines: Vec<String> =
		Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let mut Out = String::new();

	Out.push_str(
		"// Source facts: Target/Knowledge.redb#Store::Contract::Proxy and Target/Knowledge.redb#Store::Contract::Schema\n",
	);

	Out.push_str(
		"// Do not edit by hand; edit the Reverse generator and run `Maintain Codegen Reverse`.\n\n",
	);

	Out.push_str(
		"export interface ReverseProtocolProxyRow {\n\
\treadonly ID: string;\n\n\
\treadonly Interface: string;\n\
}\n\n\
export interface ReverseProtocolShapeRow {\n\
\treadonly Name: string;\n\n\
\treadonly Methods: readonly string[];\n\
}\n\n\
// Shared string pool for the proxy ID/Interface and shape Name/Method columns.\n\
const ReverseProtocolStrings: readonly string[] = [\n",
	);

	Out.push_str(&Pool_Lines.join("\n"));

	Out.push_str(
		"\n];\n\n\
// Positional proxy rows: [ID index, Interface index].\n\
const ReverseProtocolProxyValues: readonly (readonly [number, number])[] = [\n",
	);

	Out.push_str(&Proxy_Values.join("\n"));

	Out.push_str(
		"\n];\n\n\
// Positional shape rows: [Name index, ...Method indexes].\n\
const ReverseProtocolShapeValues: readonly (readonly [number, ...number[]])[] = [\n",
	);

	Out.push_str(&Shape_Values.join("\n"));

	Out.push_str(
		"\n];\n\n\
const DecodeReverseProtocolProxyRow = (Values: readonly [number, number]): ReverseProtocolProxyRow => {\n\
\tconst [ID, Interface] = Values;\n\n\
\treturn {\n\
\t\tID: ReverseProtocolStrings[ID]!,\n\
\t\tInterface: ReverseProtocolStrings[Interface]!,\n\
\t};\n\
};\n\n\
const DecodeReverseProtocolShapeRow = (Values: readonly [number, ...number[]]): ReverseProtocolShapeRow => {\n\
\tconst [Name, ...Methods] = Values;\n\n\
\treturn {\n\
\t\tName: ReverseProtocolStrings[Name]!,\n\
\t\tMethods: Methods.map((Each) => ReverseProtocolStrings[Each]!),\n\
\t};\n\
};\n\n\
export const ReverseProtocolProxies: readonly ReverseProtocolProxyRow[] = ReverseProtocolProxyValues.map(DecodeReverseProtocolProxyRow);\n\n\
export const ReverseProtocolShapes: readonly ReverseProtocolShapeRow[] = ReverseProtocolShapeValues.map(DecodeReverseProtocolShapeRow);\n",
	);

	Ok(Out)
}

/// Intern one string in the shared pool, returning its index.
fn Intern(
	Pool: &mut Vec<String>,

	Index: &mut BBTreeMap<String, usize>,

	Text: &str,
) -> usize {
	if let Some(At) = Index.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Index.insert(Text.to_string(), At);

	At
}

/// Quote one string as a JSON/TypeScript string literal.
fn Quote(Text: &str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| "\"\"".to_string())
}

use bbtree::unsync::BBTreeMap;
use ::DeriveReverse::Reverse::Project::Protocol::Struct::ProjectProtocol as Projection;
use ::Generator::Runtime::Error::Result::ErrorResultType;
