//! # CodegenMainThreadProtocol::MainThreadProtocolInference::Validate_Ownership_Policy: one helper leaf of MainThread protocol inference
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `MainThreadProtocolInference::Validate_Ownership_Policy` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `MainThreadProtocolInference` router; behavior and inferred rows are unchanged.

pub(super) fn Fn(
	Upstream: &BBTreeMap<String, (String, String, Method_Fact)>,

	Policy: &ProtocolPolicy::MainThreadProtocolPolicy,

	Result: &mut Inference,
) {
	let Ownership = &Policy.Ownership;

	for Row in Ownership.Exceptions.iter() {
		let Key = Row.Key;

		let Provenance =
			format!("{}#Ownership.Exceptions.{Key}", ProtocolPolicy::Path);

		if !Upstream.contains_key(Key) {
			Result.Errors.push(format!(
				"Ownership.Exceptions.{Key}: stale exception; no upstream MainThread method matches"
			));

			continue;
		}

		let Owner = Row.Owner;

		let Reason = Row.Reason;

		if !matches!(Owner, "StockRenderer" | "Mountain" | "Split") {
			Result.Errors.push(format!(
				"Ownership.Exceptions.{Key}: Owner must be StockRenderer, Mountain or Split"
			));
		}

		if Reason.is_empty() {
			Result.Errors.push(format!(
				"Ownership.Exceptions.{Key}: exception needs a Reason"
			));
		}

		if Owner == "Split" && Row.SideEffect != Some("NonOverlapping") {
			Result.Errors.push(format!(
				"Ownership.Exceptions.{Key}: Split requires SideEffect NonOverlapping and a documented non-overlapping side-effect contract"
			));
		}

		if let Some(SideEffect) = Row.SideEffect {
			if !matches!(
				SideEffect,
				"None" | "StockOnly" | "MountainOnly" | "NonOverlapping"
			) {
				Result.Errors.push(format!(
					"Ownership.Exceptions.{Key}: unknown SideEffect {SideEffect}"
				));
			}
		}

		Result.AuthoredOwnershipCount += 1;

		Result.Exceptions.push(Exception {
			Key: Key.to_string(),
			Kind: "OwnershipException".to_string(),
			Value: Owner.to_string(),
			Reason: Reason.to_string(),
			Provenance,
		});
	}

	for Route in Ownership.RefreshRoutes.iter() {
		let Key = Route.Key;

		let Provenance =
			format!("{}#Ownership.RefreshRoutes.{Key}", ProtocolPolicy::Path);

		let Some((_, Method, Fact)) = Upstream.get(Key) else {
			Result.Errors.push(format!(
				"Ownership.RefreshRoutes.{Key}: stale route; no upstream MainThread method matches"
			));

			continue;
		};

		let Reason = Route.Reason;

		if Reason.is_empty() {
			Result.Errors.push(format!(
				"Ownership.RefreshRoutes.{Key}: route needs a Reason"
			));
		}

		if !(Fact.Event || Method.starts_with("$emit")) {
			Result.Errors.push(format!(
				"Ownership.RefreshRoutes.{Key}: Refresh route is only valid for Event=true or $emit* rows"
			));
		}

		for (Field, Value) in [
			("Feature", Route.Feature),
			("SkyChannel", Route.SkyChannel),
			("MountainEffect", Route.MountainEffect),
		] {
			if Value.is_empty() {
				Result.Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: {Field} must be a non-empty string"
				));
			}
		}

		Result.AuthoredOwnershipCount += 1;

		Result.Exceptions.push(Exception {
			Key: Key.to_string(),
			Kind: "RefreshRoute".to_string(),
			Value: Route.SkyChannel.to_string(),
			Reason: Reason.to_string(),
			Provenance,
		});
	}

	for Contract in Ownership.RawMethodContracts.iter() {
		let Name = Contract.Name;

		let Provenance = format!(
			"{}#Ownership.RawMethodContracts.{Name}",
			ProtocolPolicy::Path
		);

		if !Upstream.values().any(|(_, Method, _)| {
			Method.strip_prefix('$').unwrap_or(Method) == Name
		}) {
			Result.Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: stale contract; no upstream MainThread method has that bare name"
			));

			continue;
		}

		let Owner = Contract.Owner;

		let Reason = Contract.Reason;

		if !matches!(Owner, "StockRenderer" | "Mountain" | "Split") {
			Result.Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: Owner must be StockRenderer, Mountain or Split"
			));
		}

		if Reason.is_empty() {
			Result.Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: contract needs a Reason"
			));
		}

		let RawRelay = Contract.RawRelay;

		let MountainForward = Contract.MountainForward;

		let SideEffect = Contract.SideEffect;

		if RawRelay
			&& MountainForward
			&& !Contract.RequiresReplyRouting
			&& SideEffect != "NonOverlapping"
		{
			Result.Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: raw relay and Mountain forwarding both true without RequiresReplyRouting or explicit NonOverlapping side-effect contract"
			));
		}

		if Owner == "Split"
			&& !(RawRelay && MountainForward && SideEffect == "NonOverlapping")
		{
			Result.Errors.push(format!(
				"Ownership.RawMethodContracts.{Name}: Split requires RawRelay, MountainForward and SideEffect NonOverlapping"
			));
		}

		Result.AuthoredOwnershipCount += 1;

		Result.Exceptions.push(Exception {
			Key: Name.to_string(),
			Kind: "RawMethodContract".to_string(),
			Value: Owner.to_string(),
			Reason: Reason.to_string(),
			Provenance,
		});
	}
}


use super::Exception::Struct as Exception;
use super::Inference::Struct as Inference;
use super::Method_Fact::Type as Method_Fact;

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde_json::{Map, Value, json};

use crate::MainThreadProtocol::Policy as ProtocolPolicy;
