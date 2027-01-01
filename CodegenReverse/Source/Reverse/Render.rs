//! # CodegenReverse::Reverse::Render: render the generated reverse route manifest
//!
//! ## Contract
//!
//! - `Fn(Rows:&[Route::Struct]) -> Type<String>`: render the `ReverseRoutes`
//!   module as one shared string pool over the repeated `Shape`, `Proxy` and
//!   `Source` columns plus positional rows (`[Key, Kind, ShapeIndex,
//!   ProxyIndex, SourceIndex]`) decoded at load by a thin
//!   `DecodeReverseRouteRow` helper. `Family` is derived from the first `Shape`
//!   segment (`ExtHost` removed) and `HandlerID` is derived as
//!   `Reverse.ts#<Key>`, the same rules `DeriveReverse::Reverse` applies, so the
//!   generated rows carry the same exported names, types, order and values
//!   without repeating the per-row field names or the shared strings.
//! - `MUST` count distinct keys (`ReverseRouteCount`), notification rows,
//!   request rows and all rows from the same row list (mechanism: one pass over
//!   `Rows`).
//! - The shared write stage gates the emitted `.ts` once at its real path; this
//!   renderer does not type-check.
//!
//! ## Limits
//!
//! - Does not verify that every route key has sender evidence; `Source` records
//!   `HandTable` when no witness is found.
//! - Does not write; `Fn::Fn` owns the dry-run and write decision.

/// Render the generated reverse route manifest text.
///
/// Never fails; the caller's write stage gates the emitted TypeScript.
pub fn Fn(Rows:&[Route]) -> ErrorResultType<String> {

	let Notification = M!(Counted(Rows, |Each| Each.Kind == "Notification"));

	let Request = M!(Counted(Rows, |Each| Each.Kind == "Request"));

	let mut Keys:Vec<&str> = M!(Mapped(Rows, |Each| Each.Key.as_str()));

	Keys.sort_unstable();

	Keys.dedup();

	let mut Pool:Vec<String> = Vec::new();

	let mut Pool_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Indexed:Vec<(&str, u8, usize, usize, usize)> =
		Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Shape = Intern(&mut Pool, &mut Pool_Index, &Row.Shape);

		let Proxy = Intern(&mut Pool, &mut Pool_Index, &Row.Proxy);

		let Source = Intern(&mut Pool, &mut Pool_Index, &Row.Source);

		let Kind = if Row.Kind == "Notification" { 0 } else { 1 };

		Indexed.push((Row.Key.as_str(), Kind, Shape, Proxy, Source));
	}

	let Values:Vec<String> = ::Runtime::Pool::Ordered::Fn::Fn(
		&Indexed,

		|Entry:&(&str, u8, usize, usize, usize)| -> ErrorResultType<String> {
			let (Key, Kind, Shape, Proxy, Source) = *Entry;

			Ok(format!(
				"\t[{}, {}, {}, {}, {}],",

				Quote(Key),

				Kind,

				Shape,

				Proxy,

				Source,
			))
		},
	)?;

	let Pool_Lines:Vec<String> =
		Pool.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let mut Out = String::new();

	Out.push_str(
		"// Source: the authored\n\
// Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts policy, the Rest\n\
// protocol facts and the Mountain/Vine sender scan.\n\
// Do not edit by hand; edit ReversePolicy.ts and run `Maintain Codegen Reverse`.\n\n\
export interface ReverseRouteRow {\n\
\treadonly Key: string;\n\n\
\treadonly Kind: \"Notification\" | \"Request\";\n\n\
\treadonly Shape: string;\n\n\
\treadonly Proxy: string;\n\n\
\treadonly Family: string;\n\n\
\treadonly HandlerID: string;\n\n\
\treadonly Source: string;\n\
}\n\n\
// Shared string pool for the repeated Shape, Proxy and Source columns.\n\
const ReverseRouteStrings: readonly string[] = [\n",
	);

	Out.push_str(&Pool_Lines.join("\n"));

	Out.push_str(
		"\n];\n\n\
// Positional rows: [Key, Kind (0 Notification, 1 Request), Shape index, Proxy index, Source index].\n\
// Family and HandlerID are derived from the row exactly as the reverse derivation does.\n\
const ReverseRouteValues: readonly (readonly [string, 0 | 1, number, number, number])[] = [\n",
	);

	Out.push_str(&Values.join("\n"));

	Out.push_str(
		"\n];\n\n\
const DecodeReverseRouteRow = (Values: readonly [string, 0 | 1, number, number, number]): ReverseRouteRow => {\n\
\tconst [Key, Kind, Shape, Proxy, Source] = Values;\n\
\tconst ShapeText = ReverseRouteStrings[Shape]!;\n\n\
\treturn {\n\
\t\tKey,\n\
\t\tKind: Kind === 0 ? \"Notification\" : \"Request\",\n\
\t\tShape: ShapeText,\n\
\t\tProxy: ReverseRouteStrings[Proxy]!,\n\
\t\tFamily: ShapeText.split(\"|\")[0]!.replace(/^ExtHost/, \"\"),\n\
\t\tHandlerID: `Reverse.ts#${Key}`,\n\
\t\tSource: ReverseRouteStrings[Source]!,\n\
\t};\n\
};\n\n\
export const ReverseRoutes: readonly ReverseRouteRow[] = ReverseRouteValues.map(DecodeReverseRouteRow);\n\n",
	);

	let _ = write!(
		Out,

		"export const ReverseRowCount = {};\n\n\
export const ReverseRouteCount = {};\n\n\
export const ReverseNotificationCount = {};\n\n\
export const ReverseRequestCount = {};\n",
		Rows.len(),

		Keys.len(),

		Notification,

		Request,
	);

	Ok(Out)
}

/// Intern one string in the shared pool, returning its index.
fn Intern(
	Pool:&mut Vec<String>,

	Index:&mut BBTreeMap<String, usize>,

	Text:&str,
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
fn Quote(Text:&str) -> String {

	serde_json::to_string(Text).unwrap_or_else(|_| "\"\"".to_string())
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;

use ::DeriveReverse::Reverse::Project::Route::Struct::ProjectRoute as Route;

use ::Generator::Runtime::Error::Result::ErrorResultType;
