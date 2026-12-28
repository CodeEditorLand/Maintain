//! # Derive::Reverse::Fn: Derive the reverse route rows from the protocol facts, senders and policy.
//!
//! ## Contract
//!
//! - `Fn`: Derive the reverse route rows from the protocol facts, senders and
//!   policy.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse`; the parent module owns the shared contract.

/// Derive the reverse route rows from the protocol facts, senders and policy.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy or Rest facts cannot be read or
/// parsed, when a fact table is empty, when a route key has no derivable
/// target or kind, or when a validation fails.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Route::Struct::Struct>> {
	let PolicyFile = LandRoot.join(PolicyPath);

	let Text = std::fs::read_to_string(&PolicyFile).map_err(|Why| {
		Enum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyFile.display()
		))
	})?;

	let Policy = Extract::Fn::Fn(&Text, PolicyPath).map_err(|Errors| {
		Enum::Manifest(format!("reverse: {}", Errors.join("; ")))
	})?;

	let Knowledge = LandRoot.join(StorePath);

	let Proxies = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,
		ProxiesName,
		Store::Contract::Proxy::Read,
	)
	.map_err(Enum::Manifest)?;

	if Proxies.is_empty() {
		return Err(Enum::Manifest(format!(
			"reverse: no `{ProxiesName}` rows in the Rest fact tree"
		)));
	}

	let Schemas = crate::Build::Contract::Fact::Read::Fn(
		&Knowledge,
		SchemasName,
		Store::Contract::Schema::Read,
	)
	.map_err(Enum::Manifest)?;

	if Schemas.is_empty() {
		return Err(Enum::Manifest(format!(
			"reverse: no `{SchemasName}` rows in the Rest fact tree"
		)));
	}

	let Facts = Protocol::Fn::Fn(&Proxies, &Schemas).map_err(|Errors| {
		Enum::Manifest(format!("reverse: {}", Errors.join("; ")))
	})?;

	let Sender = Sender::Collect::Fn(LandRoot)
		.map_err(|Why| Enum::Manifest(format!("reverse: {Why}")))?;

	let mut Keys:BBTreeSet<String> = BBTreeSet::new();

	for Key in Sender.Keys.keys() {
		if Policy.IntentionalUnmapped.contains_key(Key) {
			continue;
		}

		Keys.insert(Key.clone());
	}

	for Key in Policy.RouteKeys.keys() {
		if !Keys.insert(Key.clone()) {
			return Err(Enum::Manifest(format!(
				"reverse: `{Key}` is both sender-derived and listed in RouteKeyGroups"
			)));
		}
	}

	for Key in Policy.RouteBindings.keys() {
		if !Keys.contains(Key) {
			return Err(Enum::Manifest(format!(
				"reverse: RouteBindings names `{Key}` but no route key exists"
			)));
		}
	}

	for Key in Policy.RouteKinds.keys() {
		if !Keys.contains(Key) {
			return Err(Enum::Manifest(format!(
				"reverse: RouteKindOverrides names `{Key}` but no route key exists"
			)));
		}
	}

	for Key in Policy.DynamicShape.keys() {
		if !Keys.contains(Key) {
			return Err(Enum::Manifest(format!(
				"reverse: DynamicShapeTargets names `{Key}` but no route key exists"
			)));
		}
	}

	for Key in Policy.DynamicProxy.keys() {
		if !Keys.contains(Key) {
			return Err(Enum::Manifest(format!(
				"reverse: DynamicProxyTargets names `{Key}` but no route key exists"
			)));
		}
	}

	let Legacy:BBTreeSet<String> = Policy.LegacyAlias.iter().cloned().collect();

	let KeyList:Vec<String> = Keys.iter().cloned().collect();

	let Witness = Sender::Fn::Fn(LandRoot, &KeyList)
		.map_err(|Why| Enum::Manifest(format!("reverse: {Why}")))?;

	let mut Rows:Vec<Route::Struct::Struct> = Vec::new();

	let mut Seen:BBTreeSet<String> = BBTreeSet::new();

	for Key in &Keys {
		let (Shape, Proxy, Authored) =
			Validate::TargetOf::Fn(Key, &Policy, &Facts)?;

		if Shape.is_empty() || Proxy.is_empty() {
			return Err(Enum::Manifest(format!(
				"reverse: `{Key}` has an empty shape or proxy"
			)));
		}

		let Shapes:Vec<&str> = Shape.split('|').collect();

		let Proxies:Vec<&str> = Proxy.split('|').collect();

		if Shapes.len() != Proxies.len() {
			return Err(Enum::Manifest(format!(
				"reverse: `{Key}` has {} shapes and {} proxies",
				Shapes.len(),
				Proxies.len()
			)));
		}

		for One in &Shapes {
			if !Facts.Shapes.contains(*One) {
				return Err(Enum::Manifest(format!(
					"reverse: `{Key}` shape `{One}` is not an ExtHost proxy shape in proxies.json"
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
					return Err(Enum::Manifest(format!(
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
				return Err(Enum::Manifest(format!(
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

			let Parameters = match Facts
				.Members
				.get(Shape.as_str())
				.and_then(|Each| Each.get(Proxy.as_str()))
			{
				Some(Signature) => Parameter_Names(Signature),

				None => Vec::new(),
			};

			Rows.push(Route::Struct::Struct {
				Key:Key.clone(),

				Kind,

				Shape:Shape.clone(),

				Proxy:Proxy.clone(),

				Family,

				HandlerID,

				Source,

				Parameters,
			});
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Key.cmp(&Right.Key).then(Left.Kind.cmp(&Right.Kind))
	});

	Ok(Rows)
}

/// Read the parameter names from one Rest protocol method signature.
fn Parameter_Names(Signature:&str) -> Vec<String> {
	let Start = match Signature.find('(') {
		Some(Index) => Index,

		None => return Vec::new(),
	};

	let Chars:Vec<char> = Signature[Start + 1..].chars().collect();

	let mut Names:Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Depth:i32 = 0;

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
				Push_Parameter(&Current, &mut Names);

				Current.clear();
			},

			_ => Current.push(Char),
		}
	}

	Push_Parameter(&Current, &mut Names);

	Names
}

/// Push one parameter name when the segment names a real argument.
fn Push_Parameter(Text:&str, Names:&mut Vec<String>) {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() || Trimmed.starts_with("...") {
		return;
	}

	let Name:String = Trimmed
		.chars()
		.take_while(|Each| {
			Each.is_ascii_alphanumeric() || *Each == '_' || *Each == '$'
		})
		.collect();

	if !Name.is_empty() {
		Names.push(Name);
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::{
	Derive::Reverse::{
		Extract,
		Path::{
			PolicyPath::Const as PolicyPath,
			ProxiesName::Const as ProxiesName,
			SchemasName::Const as SchemasName,
			StorePath::Const as StorePath,
		},
		Project::{Policy, Route},
		Protocol,
		Sender,
		Validate,
	},
	Runtime::Error::{Enum, Result::Type},
};
