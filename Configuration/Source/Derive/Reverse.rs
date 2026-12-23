//! # Derive::Reverse: derive the reverse route rows from protocol facts and senders
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<Route::Struct>>`: derive one row per
//!   reverse route from four inputs:
//!   - the authored policy in
//!     `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts`
//!     (`RouteKeyGroups`, `RouteBindings`, `RouteKindOverrides`,
//!     `LegacyAliasGroups`, `DynamicShapeTargets`, `DynamicProxyTargets`,
//!     `IntentionalUnmappedSenders`);
//!   - the Rest protocol facts `proxies.json` and `schemas.json` read through
//!     `Build::Fact::Read` (`ExtHost*Shape` and `MainThread*Shape` methods);
//!   - the Mountain/Vine sender scan in `Sender::Collect` (the keys Mountain
//!     actually sends and their kinds);
//!   - the literal witness scan in `Sender::Fn` for `Source`.
//!   It returns `Key`, `Kind`, `Shape`, `Proxy`, `Family`, `HandlerId` and
//!   `Source`, sorted by `Key` then `Kind`. The current table derives 688 rows
//!   (347 notifications, 341 requests) over 684 distinct keys.
//! - `MUST` keep `RouteFacts` out of the derivation input: the committed
//!   `RouteFacts` export is a generated parity output, not a source.
//! - `MUST` derive a target from the protocol index when the key is an
//!   `ExtHost*` method name with one owner or an `ExtHost*$*` alias whose
//!   prefix and method are declared; otherwise `RouteBindings` must name it
//!   (mechanism: `TargetOf`).
//! - `MUST` derive the kind from the sender scan when the scan witnesses one
//!   kind, else from the ext-host method signature (`void` is a notification, a
//!   promise is a request); otherwise `RouteKindOverrides` must name it
//!   (mechanism: `KindsOf` / `Signature_Kinds`).
//! - `MUST` reject a duplicate `(Key, Kind)` row, an unknown `Kind`, an empty
//!   `Shape` or `Proxy`, an unknown `Shape`, a key both sender-derived and
//!   allowlisted, a binding/kind/dynamic entry for an unknown key, and a
//!   dynamic shape/proxy union that disagrees in length or presence (mechanism:
//!   validation loop).
//! - Refuses an unreadable policy or Rest fact table, an empty fact table, a
//!   malformed policy, an ambiguous protocol target, a missing signature
//!   without a kind override, or a validation failure as `Enum::Manifest`
//!   naming the cause.
//!
//! ## Limits
//!
//! - Keys with no Mountain/Vine sender witness are authored in `RouteKeyGroups`
//!   with reasons (legacy aliases, wire aliases, canonical method routes and
//!   legacy `ExtHost*$*` spellings). The sender scan resolves `format!` and
//!   `Target::Enum::<Variant>` but is not a full Rust parser.
//! - Targets whose wire name differs from the ext-host method are authored in
//!   `RouteBindings` with reasons; kinds the signature or sender scan does not
//!   determine are authored in `RouteKindOverrides` with reasons.
//! - Does not execute a route handler or verify the generated TypeScript;
//!   `Codegen::Reverse` validates the rendered text through OXC.
//!
//! Because: the reverse registry must come from the protocol declarations and
//! the senders Mountain actually has, while the hand table stays authoritative
//! for handler behaviour and the parity test proves the derived metadata still
//! equals it.

pub mod Extract;

pub mod Project;

pub mod Protocol;

pub mod Sender;

use std::{collections::BTreeSet, path::Path};

use Project::{Policy, Route};

use crate::Runtime::Error::{Enum, Result::Type};

/// The authored policy table and generated route-fact section.
const PolicyPath:&str =
	"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

/// The Rest protocol proxy facts read through `Build::Fact::Read`.
const ProxiesName:&str = "proxies";

/// The Rest protocol schema facts read through `Build::Fact::Read`.
const SchemasName:&str = "schemas";

/// The store path used to locate the Land root and the fact tree.
const StorePath:&str = "Target/Knowledge.redb";

/// Derive the reverse route rows from the protocol facts, senders and policy.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy or Rest facts cannot be read or
/// parsed, when a fact table is empty, when a route key has no derivable
/// target or kind, or when a validation fails.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Route::Struct>> {
	let PolicyFile = LandRoot.join(PolicyPath);

	let Text = std::fs::read_to_string(&PolicyFile).map_err(|Why| {
		Enum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyFile.display()
		))
	})?;

	let Policy = Extract::Fn(&Text, PolicyPath).map_err(|Errors| {
		Enum::Manifest(format!("reverse: {}", Errors.join("; ")))
	})?;

	let Knowledge = LandRoot.join(StorePath);

	let Proxies =
		crate::Build::Fact::Read(&Knowledge, ProxiesName, Store::Proxy::Read)
			.map_err(Enum::Manifest)?;

	if Proxies.is_empty() {
		return Err(Enum::Manifest(format!(
			"reverse: no `{ProxiesName}` rows in the Rest fact tree"
		)));
	}

	let Schemas =
		crate::Build::Fact::Read(&Knowledge, SchemasName, Store::Schema::Read)
			.map_err(Enum::Manifest)?;

	if Schemas.is_empty() {
		return Err(Enum::Manifest(format!(
			"reverse: no `{SchemasName}` rows in the Rest fact tree"
		)));
	}

	let Facts = Protocol::Fn(&Proxies, &Schemas).map_err(|Errors| {
		Enum::Manifest(format!("reverse: {}", Errors.join("; ")))
	})?;

	let Sender = Sender::Collect(LandRoot)
		.map_err(|Why| Enum::Manifest(format!("reverse: {Why}")))?;

	let mut Keys:BTreeSet<String> = BTreeSet::new();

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

	let Legacy:BTreeSet<String> = Policy.LegacyAlias.iter().cloned().collect();

	let KeyList:Vec<String> = Keys.iter().cloned().collect();

	let Witness = Sender::Fn(LandRoot, &KeyList)
		.map_err(|Why| Enum::Manifest(format!("reverse: {Why}")))?;

	let mut Rows:Vec<Route::Struct> = Vec::new();

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	for Key in &Keys {
		let (Shape, Proxy, Authored) = TargetOf(Key, &Policy, &Facts)?;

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
				let Declared = Facts
					.Members
					.get(*One)
					.map(|Each| Each.contains_key(*Method))
					.unwrap_or(false);

				if !Declared {
					return Err(Enum::Manifest(format!(
						"reverse: `{Key}` method `{Method}` is not declared on `{One}`"
					)));
				}
			}
		}

		let Kinds = KindsOf(Key, &Policy, &Sender, &Facts, &Shapes, &Proxies)?;

		for Kind in Kinds {
			if !Seen.insert(format!("{Key}|{Kind}")) {
				return Err(Enum::Manifest(format!(
					"reverse: duplicate row `{Key}` ({Kind})"
				)));
			}

			let Family = FamilyOf(&Shape);

			let HandlerId = format!("Reverse.ts#{Key}");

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

			Rows.push(Route::Struct {
				Key:Key.clone(),

				Kind,

				Shape:Shape.clone(),

				Proxy:Proxy.clone(),

				Family,

				HandlerId,

				Source,
			});
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Key.cmp(&Right.Key).then(Left.Kind.cmp(&Right.Kind))
	});

	Ok(Rows)
}

/// Resolve the target `(Shape, Proxy, Authored)` for one route key.
///
/// `Authored` is true when the target came from `DynamicShapeTargets`/
/// `DynamicProxyTargets` or `RouteBindings`, so the method is not required to
/// be declared on the shape interface.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the key has no derivable or authored target,
/// or when the protocol index is ambiguous.
fn TargetOf(
	Key:&str,

	Policy:&Policy::Struct,

	Facts:&Protocol::Struct,
) -> Type<(String, String, bool)> {
	if let (Some(Shapes), Some(Proxies)) =
		(Policy.DynamicShape.get(Key), Policy.DynamicProxy.get(Key))
	{
		if Shapes.is_empty()
			|| Proxies.is_empty()
			|| Shapes.len() != Proxies.len()
		{
			return Err(Enum::Manifest(format!(
				"reverse: `{Key}` dynamic shape/proxy targets are inconsistent"
			)));
		}

		return Ok((Shapes.join("|"), Proxies.join("|"), true));
	}

	if Policy.DynamicShape.contains_key(Key)
		|| Policy.DynamicProxy.contains_key(Key)
	{
		return Err(Enum::Manifest(format!(
			"reverse: `{Key}` names only one of DynamicShapeTargets/DynamicProxyTargets"
		)));
	}

	if let Some(Binding) = Policy.RouteBindings.get(Key) {
		return Ok((Binding.Shape.clone(), Binding.Proxy.clone(), true));
	}

	if let Some(Owners) = Facts.Owners.get(Key) {
		if Owners.len() == 1 {
			return Ok((Owners[0].clone(), Key.to_string(), false));
		}

		return Err(Enum::Manifest(format!(
			"reverse: `{Key}` matches methods on multiple ExtHost shapes ({}); add it to RouteBindings",
			Owners.join(", ")
		)));
	}

	if let Some((Prefix, Method)) = Split_Alias(Key) {
		if let Some(Members) = Facts.Members.get(&Prefix) {
			if Members.contains_key(&Method) {
				return Ok((Prefix, Method, false));
			}
		}
	}

	if Facts.MainThread.contains(Key) {
		return Err(Enum::Manifest(format!(
			"reverse: `{Key}` names a MainThread*Shape method; reverse targets must be ExtHost* proxies"
		)));
	}

	Err(Enum::Manifest(format!(
		"reverse: cannot derive a target for `{Key}`; add it to RouteBindings"
	)))
}

/// Split an `ExtHost*$*` legacy alias key into its prefix and `$` method.
fn Split_Alias(Key:&str) -> Option<(String, String)> {
	let Index = Key.find('$')?;

	if Index == 0 {
		return None;
	}

	let Prefix = &Key[..Index];

	if !Prefix.starts_with("ExtHost") {
		return None;
	}

	Some((Prefix.to_string(), Key[Index..].to_string()))
}

/// Resolve the route kinds for one key.
///
/// # Errors
///
/// Returns `Enum::Manifest` when no kind can be derived and no override exists,
/// or when the kind is not `Notification`/`Request`.
fn KindsOf(
	Key:&str,

	Policy:&Policy::Struct,

	Sender:&Sender::Found,

	Facts:&Protocol::Struct,

	Shapes:&[&str],

	Proxies:&[&str],
) -> Type<Vec<String>> {
	let Kinds:Vec<String> = match Policy.RouteKinds.get(Key) {
		Some(Override) => Override.Kinds.clone(),

		None => {
			match Sender.Kinds.get(Key) {
				Some(Kinds) if !Kinds.is_empty() => {
					Kinds.iter().cloned().collect()
				},

				_ => Signature_Kinds(Key, Facts, Shapes, Proxies)?,
			}
		},
	};

	if Kinds.is_empty() {
		return Err(Enum::Manifest(format!(
			"reverse: `{Key}` has no route kind; add it to RouteKindOverrides"
		)));
	}

	for Kind in &Kinds {
		if Kind != "Notification" && Kind != "Request" {
			return Err(Enum::Manifest(format!(
				"reverse: `{Key}` has unknown kind `{Kind}`"
			)));
		}
	}

	let mut Sorted = Kinds;

	Sorted.sort();

	Sorted.dedup();

	Ok(Sorted)
}

/// Derive the kind from the ext-host method signature.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a shape/method has no signature or the
/// targets disagree on the kind.
fn Signature_Kinds(
	Key:&str,

	Facts:&Protocol::Struct,

	Shapes:&[&str],

	Proxies:&[&str],
) -> Type<Vec<String>> {
	let mut Kinds:BTreeSet<String> = BTreeSet::new();

	for (Shape, Proxy) in Shapes.iter().zip(Proxies.iter()) {
		let Signature =
			Facts.Members.get(*Shape).and_then(|Each| Each.get(*Proxy));

		let Signature = match Signature {
			Some(Each) => Each,

			None => {
				return Err(Enum::Manifest(format!(
					"reverse: `{Key}` has no signature for `{Shape}.{Proxy}`; add it to RouteKindOverrides"
				)));
			},
		};

		let Return = Signature.rsplit(':').next().unwrap_or("").trim();

		if Return.starts_with("void") {
			Kinds.insert(String::from("Notification"));
		} else {
			Kinds.insert(String::from("Request"));
		}
	}

	if Kinds.len() > 1 {
		return Err(Enum::Manifest(format!(
			"reverse: `{Key}` targets mix notification and request signatures; add it to RouteKindOverrides"
		)));
	}

	Ok(Kinds.into_iter().collect())
}

/// The family name for one shape union: the first `ExtHost*` target without
/// its prefix.
fn FamilyOf(Shape:&str) -> String {
	let First = Shape.split('|').next().unwrap_or(Shape);

	First.strip_prefix("ExtHost").unwrap_or(First).to_string()
}
