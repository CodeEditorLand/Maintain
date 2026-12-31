//! # CodegenSync::Sync::Registry::Channel::Render: render the channel barrel and compact startup projection
//!
//! ## Contract
//!
//! - `Main(Source:&str) -> String`: render the `Channel.ts` barrel text with
//!   the source header, `export * from "./Channel.Constants.js";` and `export {
//!   default } from "./Channel.Table.js";` so existing default imports keep the
//!   full table's values and order while startup consumers import the compact
//!   module.
//! - `Compact(Source:&str, Pairs:&[(String, String)], Startup:&[(String,
//!   String)]) -> String`: render `Channel.Constants.ts` with
//!   `ChannelRoutePrefixes` (the unique prefixes before `:` in wire order,
//!   matching `ChannelRoute`'s `Wire.slice(0, Wire.indexOf(":"))` projection),
//!   `ChannelRouteMountainOwned` (the prefixes pinned to Mountain from
//!   `Common::IPC::Channel::Route::Pinned`) and one
//!   `export const <Name> = "<Wire>";` per startup channel.
//! - `MUST` derive every value from the sorted table pairs; no routing or
//!   channel data is authored here.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.
//!
//! ## Limits
//!
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the `Channel.ts` barrel text.
pub fn Main(Source:&str) -> String {
	let mut Out = String::new();

	let _ = write!(
		Out,
		"// TS mirror of {Source} (single source of truth; add entries there, never here).\n// The compact startup projection lives in Channel.Constants.ts; the full row table lives in Channel.Table.ts.\n\nexport * from \"./Channel.Constants.js\";\n\nexport {{ default }} from \"./Channel.Table.js\";\n"
	);

	Out
}

/// Render the compact `Channel.Constants.ts` startup projection.
pub fn Compact(
	Source:&str,

	Pairs:&[(String, String)],

	Startup:&[(String, String)],
) -> String {
	let mut Out = String::new();

	let _ = write!(
		Out,
		"// Compact startup projection of {Source} (single source of truth; add entries there, never here).\n// The full channel row table lives in Channel.Table.ts; startup paths import this module.\n\nexport const ChannelRoutePrefixes: readonly string[] = [\n"
	);

	let mut Prefixes:Vec<String> = Vec::new();

	for (_, Wire) in Pairs {
		let Prefix = match Wire.find(':') {
			Some(At) => Wire[..At].to_string(),

			None => Wire[..Wire.len().saturating_sub(1)].to_string(),
		};

		if !Prefixes.contains(&Prefix) {
			Prefixes.push(Prefix);
		}
	}

	for Prefix in &Prefixes {
		let _ = writeln!(Out, "\t{},", Quote(Prefix));
	}

	Out.push_str("];\n");

	let Pinned:Vec<String> = Common::IPC::Channel::Route::Pinned
		.iter()
		.map(|Each| Quote(Each))
		.collect();

	let _ = writeln!(
		Out,
		"\nexport const ChannelRouteMountainOwned: readonly string[] = [{}];",
		Pinned.join(", ")
	);

	for (Name, Wire) in Startup {
		let _ = write!(Out, "\nexport const {Name} = {};\n", Quote(Wire));
	}

	Out
}

/// Quote one string as a JSON/TypeScript string literal.
fn Quote(Text:&str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| "\"\"".to_string())
}

use std::fmt::Write as _;
