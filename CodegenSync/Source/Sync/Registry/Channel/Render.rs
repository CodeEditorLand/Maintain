//! # CodegenSync::Sync::Registry::Channel::Render: render the channel barrel and compact startup projection
//!
//! ## Contract
//!
//! - `Main(Source:&str) -> Type<String>`: render the `Channel.ts` barrel text
//!   through `Syntactic::TypeScript::Emit::Module` from typed sections
//!   (comment, module glue and typed constants); existing default imports keep
//!   the full table's values and order while startup consumers import the
//!   compact module.
//! - `Compact(Source:&str, Pairs:&[(String, String)], Startup:&[(String,
//!   String)]) -> Type<String>`: render `Channel.Constants.ts` through the same
//!   typed composer with `ChannelRoutePrefixes`, `ChannelRouteMountainOwned`
//!   (from `Common::IPC::Channel::Route::Pinned`) and one typed `export const
//!   <Name>` per startup channel as `Model::Value` string literals.
//! - `MUST` derive every value from the sorted table pairs; no routing or
//!   channel data is authored here.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.
//!
//! ## Limits
//!
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the `Channel.ts` barrel text.
pub fn Main(Source: &str) -> Result<String, String> {
	let Header = format!(
		"// TS mirror of {Source} (single source of truth; add entries there, never here).\n// The compact startup projection lives in Channel.Constants.ts; the full row table lives in Channel.Table.ts.\n\n"
	);

	let Sections = vec![
		Syntactic::TypeScript::Emit::Section::Text(&Header),
		Syntactic::TypeScript::Emit::Section::Text(
			"export * from \"./Channel.Constants.js\";\n\nexport { default } from \"./Channel.Table.js\";\n",
		),
	];

	Syntactic::TypeScript::Emit::Module::Fn(Sections)
}

/// Render the compact `Channel.Constants.ts` startup projection.
pub fn Compact(
	Source: &str,

	Pairs: &[(String, String)],

	Startup: &[(String, String)],
) -> Result<String, String> {
	use Syntactic::TypeScript::Model::Value::ModelValueEnum as Value;

	let Header = format!(
		"// Compact startup projection of {Source} (single source of truth; add entries there, never here).\n// The full channel row table lives in Channel.Table.ts; startup paths import this module.\n\n"
	);

	let mut Prefixes: Vec<String> = Vec::new();

	for (_, Wire) in Pairs {
		let Prefix = match Wire.find(':') {
			Some(At) => Wire[..At].to_string(),

			None => Wire[..Wire.len().saturating_sub(1)].to_string(),
		};

		if !Prefixes.contains(&Prefix) {
			Prefixes.push(Prefix);
		}
	}

	let Pinned: Vec<Value> = Common::IPC::Channel::Route::Pinned
		.iter()
		.map(|Each| Value::String((*Each).to_string()))
		.collect();

	let Prefix_Values: Vec<Value> =
		Prefixes.iter().map(|Each| Value::String(Each.clone())).collect();

	let mut Sections = vec![
		Syntactic::TypeScript::Emit::Section::Text(&Header),
		Syntactic::TypeScript::Emit::Section::Const(
			"ChannelRoutePrefixes",
			true,
			None,
			Some("readonly string[]"),
			Value::Array_Inline(Prefix_Values),
		),
		Syntactic::TypeScript::Emit::Section::Const(
			"ChannelRouteMountainOwned",
			true,
			None,
			Some("readonly string[]"),
			Value::Array_Inline(Pinned),
		),
	];

	for (Name, Wire) in Startup {
		Sections.push(Syntactic::TypeScript::Emit::Section::Const(
			Name,
			true,
			None,
			None,
			Value::String(Wire.clone()),
		));
	}

	Syntactic::TypeScript::Emit::Module::Fn(Sections)
}
