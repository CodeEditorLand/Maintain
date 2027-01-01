//! # CodegenReverse::Reverse::RenderAdapters: render the typed reverse route adapters
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Route]) -> Type<String>`: render the typed `ReverseAdapters`
//!   projection for every derived route row from its Rest protocol parameter
//!   names (`Row.Parameters`), DTO codecs (`Row.Codecs`) and derived
//!   marshalling mode (`Row.Mode`), as one shared string pool
//!   (`ReverseAdapterStrings`) plus positional numeric rows and flat
//!   parameter/codec index arrays decoded at load by `DecodeReverseAdapterRow`.
//! - `MUST` read parameter names, codecs and mode from `DeriveReverse::Reverse`
//!   rows, never from a second hand-maintained table (mechanism: one pass over
//!   `Rows`).
//! - The shared write stage gates the emitted `.ts` once at its real path; this
//!   renderer does not type-check.
//!
//! ## Limits
//!
//! - Emits contract rows only; the runtime builds a proxy call for `Arguments`,
//!   `Single` and `Codec` rows and keeps `Dynamic` selector unions and
//!   `Unresolved` missing-signature rows hand-handled.
//! - Does not write; `Fn::Fn` owns the dry-run and write decision.

/// Render the typed reverse route adapter projection.
///
/// Never fails; the caller's write stage gates the emitted TypeScript.
pub fn Fn(Rows: &[Route]) -> ErrorResultType<String> {
	let mut Pool: Vec<String> = Vec::new();

	let mut Pool_Index: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Parameters: Vec<usize> = Vec::new();

	let mut Codecs: Vec<usize> = Vec::new();

	let mut Indexed: Vec<(
		usize,
		u8,
		usize,
		usize,
		usize,
		usize,
		usize,
		usize,
		u8,
	)> = Vec::new();

	for Row in Rows {
		let Key = Intern(&mut Pool, &mut Pool_Index, &Row.Key);

		let Shape = Intern(&mut Pool, &mut Pool_Index, &Row.Shape);

		let Proxy = Intern(&mut Pool, &mut Pool_Index, &Row.Proxy);

		let Parameters_Start = Parameters.len();

		for Name in &Row.Parameters {
			Parameters.push(Intern(&mut Pool, &mut Pool_Index, Name));
		}

		let Parameters_Count = Parameters.len() - Parameters_Start;

		let Codecs_Start = Codecs.len();

		for Name in &Row.Codecs {
			Codecs.push(Intern(&mut Pool, &mut Pool_Index, Name));
		}

		let Codecs_Count = Codecs.len() - Codecs_Start;

		let Kind = if Row.Kind == "Notification" { 0u8 } else { 1u8 };

		let Mode = match Row.Mode.as_str() {
			"Single" => 1u8,

			"Codec" => 2u8,

			"Dynamic" => 3u8,

			"Unresolved" => 4u8,

			_ => 0u8,
		};

		Indexed.push((
			Key,
			Kind,
			Shape,
			Proxy,
			Parameters_Start,
			Parameters_Count,
			Codecs_Start,
			Codecs_Count,
			Mode,
		));
	}

	let Values: Vec<String> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Indexed,
			|Entry: &(
				usize,
				u8,
				usize,
				usize,
				usize,
				usize,
				usize,
				usize,
				u8,
			)|
			 -> ErrorResultType<String> {
				let (
					Key,
					Kind,
					Shape,
					Proxy,
					Parameters_Start,
					Parameters_Count,
					Codecs_Start,
					Codecs_Count,
					Mode,
				) = *Entry;

				Ok(format!(
					"\t[{Key}, {Kind}, {Shape}, {Proxy}, {Parameters_Start}, {Parameters_Count}, {Codecs_Start}, {Codecs_Count}, {Mode}],"
				))
			},
		)?;

	let Pool_Lines: Vec<String> =
		Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let Parameter_Lines = Number_Lines(&Parameters);

	let Codec_Lines = Number_Lines(&Codecs);

	let mut Out = String::new();

	Out.push_str("// Source: the derived reverse route rows\n");

	Out.push_str("// and the Rest protocol method signatures.\n");

	Out.push_str(
		"// Do not edit by hand; edit the Reverse generator and run `Maintain Codegen Reverse`.\n\n",
	);

	Out.push_str(
		"export interface ReverseAdapterRow {\n\
\treadonly Key: string;\n\n\
\treadonly Kind: \"Notification\" | \"Request\";\n\n\
\treadonly Shape: string;\n\n\
\treadonly Proxy: string;\n\n\
\treadonly Parameters: readonly string[];\n\n\
\treadonly Codecs: readonly string[];\n\n\
\treadonly Mode: \"Arguments\" | \"Single\" | \"Codec\" | \"Dynamic\" | \"Unresolved\";\n\
}\n\n\
// Shared string pool for the Key, Shape, Proxy, Parameter and Codec columns.\n\
const ReverseAdapterStrings: readonly string[] = [\n",
	);

	Out.push_str(&Pool_Lines.join("\n"));

	Out.push_str(
		"\n];\n\n\
// Positional rows: [Key index, Kind (0 Notification, 1 Request), Shape index, Proxy index, Parameters start, Parameters count, Codecs start, Codecs count, Mode (0 Arguments, 1 Single, 2 Codec, 3 Dynamic, 4 Unresolved)].\n\
const ReverseAdapterValues: readonly (readonly [number, 0 | 1, number, number, number, number, number, number, 0 | 1 | 2 | 3 | 4])[] = [\n",
	);

	Out.push_str(&Values.join("\n"));

	Out.push_str(
		"\n];\n\n\
// Flat string-pool indexes for the Parameters and Codecs columns.\n\
const ReverseAdapterParameters: readonly number[] = [\n",
	);

	if !Parameter_Lines.is_empty() {
		Out.push_str(&Parameter_Lines.join("\n"));

		Out.push('\n');
	}

	Out.push_str("];\n\nconst ReverseAdapterCodecs: readonly number[] = [\n");

	if !Codec_Lines.is_empty() {
		Out.push_str(&Codec_Lines.join("\n"));

		Out.push('\n');
	}

	Out.push_str(
		"];\n\n\
const DecodeReverseAdapterRow = (Values: readonly [number, 0 | 1, number, number, number, number, number, number, 0 | 1 | 2 | 3 | 4]): ReverseAdapterRow => {\n\
\tconst [Key, Kind, Shape, Proxy, ParametersStart, ParametersCount, CodecsStart, CodecsCount, Mode] = Values;\n\n\
\treturn {\n\
\t\tKey: ReverseAdapterStrings[Key]!,\n\
\t\tKind: Kind === 0 ? \"Notification\" : \"Request\",\n\
\t\tShape: ReverseAdapterStrings[Shape]!,\n\
\t\tProxy: ReverseAdapterStrings[Proxy]!,\n\
\t\tParameters: ReverseAdapterParameters.slice(ParametersStart, ParametersStart + ParametersCount).map((Each) => ReverseAdapterStrings[Each]!),\n\
\t\tCodecs: ReverseAdapterCodecs.slice(CodecsStart, CodecsStart + CodecsCount).map((Each) => ReverseAdapterStrings[Each]!),\n\
\t\tMode: Mode === 0 ? \"Arguments\" : Mode === 1 ? \"Single\" : Mode === 2 ? \"Codec\" : Mode === 3 ? \"Dynamic\" : \"Unresolved\",\n\
\t};\n\
};\n\n\
export const ReverseAdapters: readonly ReverseAdapterRow[] = ReverseAdapterValues.map(DecodeReverseAdapterRow);\n",
	);

	Ok(Out)
}

/// Format flat pool indexes as deterministic number lines (16 per line).
fn Number_Lines(Values: &[usize]) -> Vec<String> {
	Values
		.chunks(16)
		.map(|Chunk| {
			format!(
				"\t{},",
				Chunk
					.iter()
					.map(|Each| Each.to_string())
					.collect::<Vec<_>>()
					.join(", ")
			)
		})
		.collect()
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
use ::DeriveReverse::Reverse::Project::Route::Struct::ProjectRoute as Route;
use ::Generator::Runtime::Error::Result::ErrorResultType;
