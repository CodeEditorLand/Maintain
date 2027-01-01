//! # DeriveReverse::Reverse::Fn: Derive the reverse route rows and ExtHost protocol projection from the protocol facts, senders and policy.
//!
//! ## Contract
//!
//! - `Derive(LandRoot:&Path) -> Type<Project::Derived::Struct::Struct>`: derive
//!   the reverse route rows and select the ExtHost protocol projection
//!   (`ExtHost*` proxy rows and `ExtHost*` interface `$` method rows) from the
//!   one redb read of the Rest `Store::Contract::Proxy` and
//!   `Store::Contract::Schema` rows. Every row also carries the derived
//!   transparent marshalling `Mode` (`Arguments`, `Single`, `Codec`, `Dynamic`
//!   or `Unresolved`) from its Rest protocol signature: a DTO codec selects
//!   `Codec`, one non-primitive non-token parameter selects `Single`, otherwise
//!   `Arguments`; a selector union is `Dynamic` and an absent signature is
//!   `Unresolved`.
//! - `Fn(LandRoot:&Path) -> Type<Vec<Route::Struct::Struct>>`: the existing
//!   row-only entry point, returning `Derive(LandRoot)?.Rows`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse`; the parent module owns the shared
//!   contract.

/// Derive the reverse route rows and the ExtHost protocol projection from the
/// protocol facts, senders and policy.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy or Rest facts cannot be read or
/// parsed, when a fact table is empty, when a route key has no derivable
/// target or kind, or when a validation fails.
pub fn Derive(
	LandRoot: &Path,
) -> ErrorResultType<Derived::Struct::ProjectDerived> {
	let PolicyFile = LandRoot.join(PolicyPath);

	let Text = Hosted::Scan::File::Text(&PolicyFile).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyFile.display()
		))
	})?;

	let Policy = Extract::Fn::Fn(&Text, PolicyPath).map_err(|Errors| {
		RuntimeErrorEnum::Manifest(format!("reverse: {}", Errors.join("; ")))
	})?;

	let Knowledge = LandRoot.join(StorePath);

	let Proxies = ::Generator::Fact::Read::Fn(
		&Knowledge,
		ProxiesName,
		Store::Contract::Proxy::Read,
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	if Proxies.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"reverse: no `{ProxiesName}` rows in the Rest fact tree"
		)));
	}

	let Schemas = ::Generator::Fact::Read::Fn(
		&Knowledge,
		SchemasName,
		Store::Contract::Schema::Read,
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	if Schemas.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"reverse: no `{SchemasName}` rows in the Rest fact tree"
		)));
	}

	let Projected = Projection::Fn::Fn(&Proxies, &Schemas);

	let Facts = Protocol::Fn::Fn(&Proxies, &Schemas).map_err(|Errors| {
		RuntimeErrorEnum::Manifest(format!("reverse: {}", Errors.join("; ")))
	})?;

	let Sender = Sender::Collect::Fn(LandRoot)
		.map_err(|Why| RuntimeErrorEnum::Manifest(format!("reverse: {Why}")))?;

	let mut Keys: BBTreeSet<String> = BBTreeSet::new();

	for Key in Sender.Keys.keys() {
		if Policy.IntentionalUnmapped.contains_key(Key) {
			continue;
		}

		Keys.insert(Key.clone());
	}

	for Key in Policy.RouteKeys.keys() {
		if !Keys.insert(Key.clone()) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: `{Key}` is both sender-derived and listed in RouteKeyGroups"
			)));
		}
	}

	for Key in Policy.RouteBindings.keys() {
		if !Keys.contains(Key) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: RouteBindings names `{Key}` but no route key exists"
			)));
		}
	}

	for Key in Policy.RouteKinds.keys() {
		if !Keys.contains(Key) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: RouteKindOverrides names `{Key}` but no route key exists"
			)));
		}
	}

	for Key in Policy.DynamicShape.keys() {
		if !Keys.contains(Key) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: DynamicShapeTargets names `{Key}` but no route key exists"
			)));
		}
	}

	for Key in Policy.DynamicProxy.keys() {
		if !Keys.contains(Key) {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: DynamicProxyTargets names `{Key}` but no route key exists"
			)));
		}
	}

	let Legacy: BBTreeSet<String> =
		Policy.LegacyAlias.iter().cloned().collect();

	let KeyList: Vec<String> = Keys.iter().cloned().collect();

	let Witness = Sender::Fn::Fn(LandRoot, &KeyList)
		.map_err(|Why| RuntimeErrorEnum::Manifest(format!("reverse: {Why}")))?;

	let mut Rows: Vec<Route::Struct::ProjectRoute> = Vec::new();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Key in &Keys {
		let (Shape, Proxy, Authored) =
			Validate::TargetOf::Fn(Key, &Policy, &Facts)?;

		if Shape.is_empty() || Proxy.is_empty() {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: `{Key}` has an empty shape or proxy"
			)));
		}

		let Shapes: Vec<&str> = Shape.split('|').collect();

		let Proxies: Vec<&str> = Proxy.split('|').collect();

		if Shapes.len() != Proxies.len() {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: `{Key}` has {} shapes and {} proxies",
				Shapes.len(),
				Proxies.len()
			)));
		}

		for One in &Shapes {
			if !Facts.Shapes.contains(*One) {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"reverse: `{Key}` shape `{One}` is not an ExtHost proxy shape in the Store::Contract::Proxy rows"
				)));
			}
		}

		if !Authored {
			for (One, Method) in Shapes.iter().zip(Proxies.iter()) {
				if !Facts
					.Members
					.get(*One)
					.map(|Each| Each.contains_key(*Method))
					.unwrap_or(false)
				{
					return Err(RuntimeErrorEnum::Manifest(format!(
						"reverse: `{Key}` method `{Method}` is not declared on `{One}`"
					)));
				}
			}
		}

		let Kinds = Validate::KindsOf::Fn(
			Key, &Policy, &Sender, &Facts, &Shapes, &Proxies,
		)?;

		for Kind in Kinds {
			if !Seen.insert(format!("{Key}|{Kind}")) {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"reverse: duplicate row `{Key}` ({Kind})"
				)));
			}

			let Family = Validate::FamilyOf::Fn(&Shape);

			let HandlerID = format!("Reverse.ts#{Key}");

			let Source = match Witness.get(Key) {
				Some(Files) if !Files.is_empty() => {
					format!("Mountain:{}", Files[0])
				},

				_ => {
					match Legacy.contains(Key) {
						true => String::from("Policy:LegacyAlias"),

						false => String::from("HandTable"),
					}
				},
			};

			let Signature = Facts
				.Members
				.get(Shape.as_str())
				.and_then(|Each| Each.get(Proxy.as_str()));

			let (Parameters, Codecs, Single) = match Signature {
				Some(Signature) => Parameters_And_Codecs(Signature),

				None => (Vec::new(), Vec::new(), false),
			};

			let Mode = if Shape.contains('|') || Proxy.contains('|') {
				String::from("Dynamic")
			} else if Signature.is_none() {
				String::from("Unresolved")
			} else if Codecs
				.iter()
				.any(|Codec| Codec != "Value" && Codec != "Token")
			{
				String::from("Codec")
			} else if Single {
				String::from("Single")
			} else {
				String::from("Arguments")
			};

			Rows.push(Route::Struct::ProjectRoute {
				Key: Key.clone(),

				Kind,

				Shape: Shape.clone(),

				Proxy: Proxy.clone(),

				Family,

				HandlerID,

				Source,

				Parameters,

				Codecs,

				Mode,
			});
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Key.cmp(&Right.Key).then(Left.Kind.cmp(&Right.Kind))
	});

	Ok(Derived::Struct::ProjectDerived { Rows, Protocol: Projected })
}

/// Derive the reverse route rows from the protocol facts, senders and policy.
///
/// # Errors
///
/// Returns `Enum::Manifest` when `Derive` refuses.
pub fn Fn(
	LandRoot: &Path,
) -> ErrorResultType<Vec<Route::Struct::ProjectRoute>> {
	Ok(Derive(LandRoot)?.Rows)
}

/// Read the parameter names, DTO codecs and single-DTO marshalling flag from
/// one Rest protocol signature.
fn Parameters_And_Codecs(Signature: &str) -> (Vec<String>, Vec<String>, bool) {
	let Start = match Signature.find('(') {
		Some(Index) => Index,

		None => return (Vec::new(), Vec::new(), false),
	};

	let Chars: Vec<char> = Signature[Start + 1..].chars().collect();

	let mut Names: Vec<String> = Vec::new();

	let mut Codecs: Vec<String> = Vec::new();

	let mut Types: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Depth: i32 = 0;

	for Char in Chars {
		match Char {
			'(' | '<' | '[' | '{' => {
				Depth += 1;

				Current.push(Char);
			},

			')' if Depth == 0 => break,

			')' | '>' | ']' | '}' => {
				Depth = (Depth - 1).max(0);

				Current.push(Char);
			},

			',' if Depth == 0 => {
				Push_Parameter(&Current, &mut Names, &mut Codecs, &mut Types);

				Current.clear();
			},

			_ => Current.push(Char),
		}
	}

	Push_Parameter(&Current, &mut Names, &mut Codecs, &mut Types);

	let Non_Token: Vec<usize> = Codecs
		.iter()
		.enumerate()
		.filter(|(_, Codec)| *Codec != "Token")
		.map(|(Index, _)| Index)
		.collect();

	let Single = Non_Token.len() == 1
		&& !Primitive_Type(
			Types.get(Non_Token[0]).map(String::as_str).unwrap_or(""),
		);

	(Names, Codecs, Single)
}

/// Push one parameter name, its DTO codec and its decoded type when the
/// segment names a real argument.
fn Push_Parameter(
	Text: &str,

	Names: &mut Vec<String>,

	Codecs: &mut Vec<String>,

	Types: &mut Vec<String>,
) {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() || Trimmed.starts_with("...") {
		return;
	}

	let Name: String = Trimmed
		.chars()
		.take_while(|Each| {
			Each.is_ascii_alphanumeric() || *Each == '_' || *Each == '$'
		})
		.collect();

	if !Name.is_empty() {
		let Type = Trimmed
			.strip_prefix(Name.as_str())
			.unwrap_or("")
			.trim_start_matches('?')
			.trim_start_matches(':')
			.trim();

		let Codec = Codec_Of(&Name, Type);

		Names.push(Name);

		Codecs.push(Codec);

		Types.push(Type.to_string());
	}
}

/// Whether one decoded protocol parameter type is a primitive whose payload
/// stays in `Arguments` mode instead of whole-DTO `Single` mode.
fn Primitive_Type(Type: &str) -> bool {
	let Head = Type
		.trim()
		.trim_start_matches('|')
		.split(|Char: char| {
			Char.is_whitespace()
				|| Char == '|'
				|| Char == '&'
				|| Char == '<'
				|| Char == '['
		})
		.next()
		.unwrap_or("");

	matches!(
		Head,
		"string"
			| "number"
			| "boolean"
			| "void"
			| "undefined"
			| "null"
			| "never"
			| "symbol"
			| "bigint"
	)
}

/// Select the existing DTO codec for one protocol parameter name and type.
fn Codec_Of(Name: &str, Type: &str) -> String {
	match (Name, Type) {
		("sourceControlHandle", "number") => String::from("SCMHandle"),

		("historyItemId", "string") => String::from("SCMHistoryItemID"),

		("historyItemParentId", Each) if Each.starts_with("string") => {
			String::from("SCMHistoryParentID")
		},

		("historyItemRefs", Each) if Each.starts_with("string[]") => {
			String::from("SCMHistoryRefs")
		},

		("path", "string") => String::from("RequiredPath"),

		_ if Name == "token"
			|| Name == "cancellation"
			|| Name == "cancellationToken"
			|| Type.contains("CancellationToken") =>
		{
			String::from("Token")
		},

		_ => String::from("Value"),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Reverse::{
	Extract,
	Path::{
		PolicyPath::Const as PolicyPath,
		ProxiesName::Const as ProxiesName,
		SchemasName::Const as SchemasName,
		StorePath::Const as StorePath,
	},
	Project::{Derived, Policy, Protocol as Projection, Route},
	Protocol,
	Sender,
	Validate,
};
