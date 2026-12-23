//! # Derive::Reverse: the reverse route rows for the Phase 0 parity manifest
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Vec<Route::Struct>>`: read the committed
//!   `Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` table, validate
//!   every `RouteFacts` row against `Element/Rest/Generated/Fact/proxies.json`
//!   and the policy's dynamic selector unions, scan the Mountain Rust source
//!   through `Sender::Fn` for sender evidence, and return one row per table
//!   entry with `Key`, `Kind`, `Shape`, `Proxy`, `Family`, `HandlerId` and
//!   `Source`, sorted by `Key` then `Kind`.
//! - `MUST` reject a duplicate `(Key, Kind)` row, an unknown `Kind`, an empty
//!   `Shape` or `Proxy`, a `Shape` that is not an `ExtHost*` proxy shape in the
//!   Rest facts, and a dynamic selector union that disagrees with
//!   `DynamicShapeTargets` / `DynamicProxyTargets` (mechanism: validation loop).
//! - `MUST` keep `Source` derived: the first sorted Mountain sender file that
//!   witnesses the key, else `Policy:LegacyAlias` for a legacy alias key, else
//!   `HandTable` (mechanism: `Sender::Fn` map).
//! - Refuses an unreadable policy or Rest fact file, a malformed table, or a
//!   validation failure as `Enum::Manifest` naming the cause.
//!
//! ## Limits
//!
//! - Phase 0 only: `RouteFacts` is a committed snapshot of the live hand tables
//!   in `Protocol/Reverse.ts`, not yet derived from the Rest protocol facts and
//!   sender scan. The parity test in `Element/Cocoon/Test/Protocol` proves the
//!   snapshot still equals the live tables; Phase 1 replaces it with derivation.
//! - `Sender::Fn` is a Phase 0 witness scan: a file counts as a sender file when
//!   it names a send helper, and a key counts as sent when its quoted literal
//!   appears in that file. It does not resolve the exact call argument the way
//!   `ReverseAudit.test.ts` does.
//! - Does not execute a route handler or verify the generated TypeScript;
//!   `Codegen::Reverse` validates the rendered text through OXC.
//!
//! Because: the hand tables stay authoritative in Phase 0 while the generator,
//! the audit and the parity test share one committed policy/fact table.

pub mod Extract;

pub mod Project;

pub mod Sender;

use std::collections::BTreeSet;
use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

use Project::Route;

/// The committed policy and Phase 0 route facts table.
const PolicyPath:&str = "Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

/// The Rest protocol proxy facts used to validate every `Shape`.
const ProxiesPath:&str = "Element/Rest/Generated/Fact/proxies.json";

/// Derive the reverse route rows for the Phase 0 parity manifest.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the policy or Rest facts cannot be read or
/// parsed, when a route fact fails validation, or when a dynamic selector
/// union disagrees with the policy table.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Route::Struct>> {
	let PolicyFile = LandRoot.join(PolicyPath);

	let Text = std::fs::read_to_string(&PolicyFile).map_err(|Why| {
		Enum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			PolicyFile.display()
		))
	})?;

	let Policy = Extract::Fn(&Text, PolicyPath)
		.map_err(|Errors| Enum::Manifest(format!("reverse: {}", Errors.join("; "))))?;

	let ProxiesFile = LandRoot.join(ProxiesPath);

	let ProxyText = std::fs::read_to_string(&ProxiesFile).map_err(|Why| {
		Enum::Manifest(format!(
			"reverse: cannot read `{}`: {Why}",
			ProxiesFile.display()
		))
	})?;

	let Shapes = Extract::Shapes(&ProxyText, ProxiesPath)
		.map_err(|Errors| Enum::Manifest(format!("reverse: {}", Errors.join("; "))))?;

	let Keys:Vec<String> =
		Policy.RouteFacts.iter().map(|Each| Each.Key.clone()).collect();

	let Senders = Sender::Fn(LandRoot, &Keys)
		.map_err(|Why| Enum::Manifest(format!("reverse: {Why}")))?;

	let Legacy:BTreeSet<String> = Policy.LegacyAlias.iter().cloned().collect();

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	let mut Rows:Vec<Route::Struct> = Vec::with_capacity(Policy.RouteFacts.len());

	for Fact in &Policy.RouteFacts {
		if Fact.Kind != "Notification" && Fact.Kind != "Request" {
			return Err(Enum::Manifest(format!(
				"reverse: `{}` has unknown kind `{}`",
				Fact.Key, Fact.Kind
			)));
		}

		if !Seen.insert(format!("{}|{}", Fact.Key, Fact.Kind)) {
			return Err(Enum::Manifest(format!(
				"reverse: duplicate row `{}` ({})",
				Fact.Key, Fact.Kind
			)));
		}

		if Fact.Shape.is_empty() || Fact.Proxy.is_empty() {
			return Err(Enum::Manifest(format!(
				"reverse: `{}` has an empty shape or proxy",
				Fact.Key
			)));
		}

		for Shape in Fact.Shape.split('|') {
			if !Shapes.contains(Shape) {
				return Err(Enum::Manifest(format!(
					"reverse: `{}` shape `{Shape}` is not an ExtHost proxy shape in {ProxiesPath}",
					Fact.Key
				)));
			}
		}

		if Fact.Shape.contains('|') {
			let Expected = Policy
				.DynamicShape
				.get(&Fact.Key)
				.map(|Each| Each.join("|"));

			if Expected.as_deref() != Some(Fact.Shape.as_str()) {
				return Err(Enum::Manifest(format!(
					"reverse: `{}` dynamic shape `{}` disagrees with DynamicShapeTargets",
					Fact.Key, Fact.Shape
				)));
			}
		}

		if Fact.Proxy.contains('|') {
			let Expected = Policy
				.DynamicProxy
				.get(&Fact.Key)
				.map(|Each| Each.join("|"));

			if Expected.as_deref() != Some(Fact.Proxy.as_str()) {
				return Err(Enum::Manifest(format!(
					"reverse: `{}` dynamic proxy `{}` disagrees with DynamicProxyTargets",
					Fact.Key, Fact.Proxy
				)));
			}
		}

		let Family = FamilyOf(&Fact.Shape);

		let HandlerId = format!("Reverse.ts#{}", Fact.Key);

		let Source = match Senders.get(&Fact.Key) {
			Some(Files) if !Files.is_empty() => {
				format!("Mountain:{}", Files[0])
			},

			_ => match Legacy.contains(&Fact.Key) {
				true => String::from("Policy:LegacyAlias"),

				false => String::from("HandTable"),
			},
		};

		Rows.push(Route::Struct {
			Key:Fact.Key.clone(),

			Kind:Fact.Kind.clone(),

			Shape:Fact.Shape.clone(),

			Proxy:Fact.Proxy.clone(),

			Family,

			HandlerId,

			Source,
		});
	}

	for Key in Policy.DynamicShape.keys() {
		let Prefix = format!("{Key}|");

		if !Seen.iter().any(|Each| Each.starts_with(Prefix.as_str())) {
			return Err(Enum::Manifest(format!(
				"reverse: DynamicShapeTargets names `{Key}` but no route fact exists"
			)));
		}
	}

	for Key in Policy.DynamicProxy.keys() {
		let Prefix = format!("{Key}|");

		if !Seen.iter().any(|Each| Each.starts_with(Prefix.as_str())) {
			return Err(Enum::Manifest(format!(
				"reverse: DynamicProxyTargets names `{Key}` but no route fact exists"
			)));
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Key.cmp(&Right.Key).then(Left.Kind.cmp(&Right.Kind))
	});

	Ok(Rows)
}

/// The family name for one shape union: the first `ExtHost*` target without
/// its prefix.
fn FamilyOf(Shape:&str) -> String {
	let First = Shape.split('|').next().unwrap_or(Shape);

	First.strip_prefix("ExtHost").unwrap_or(First).to_string()
}
