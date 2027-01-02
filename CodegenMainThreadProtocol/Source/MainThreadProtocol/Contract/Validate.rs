//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract::Validate: validate one derived MainThread method contract
//!
//! ## Contract
//!
//! - `Fn(Key:&str, Row:&Value, Errors:&mut Vec<String>)`: enforce the owner,
//!   stock-reply, mountain-reply, side-effect, event-forwarding, origin,
//!   raw-relay, mountain-forward, reply-routing, split, refresh, provider-id,
//!   object-key and guard rules and append every refusal to `Errors`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Contract`; the
//!   parent module owns the shared contract.

/// Validate one derived MainThread method contract.
pub fn Fn(Key: &str, Row: &Value, Errors: &mut Vec<String>) {
	let Owner = Str(Row, "Owner");

	let RawRelay =
		Row.get("RawRelay").and_then(Value::as_bool).unwrap_or(false);

	let MountainForward =
		Row.get("MountainForward").and_then(Value::as_bool).unwrap_or(false);

	let StockReply = Str(Row, "StockReply");

	let MountainReply = Str(Row, "MountainReply");

	let RequiresReplyRouting = Row
		.get("RequiresReplyRouting")
		.and_then(Value::as_bool)
		.unwrap_or(false);

	let SideEffect = Str(Row, "SideEffect");

	let EventForwarding = Str(Row, "EventForwarding");

	let Origin = Str(Row, "Origin");

	let ObjectKey = Str(Row, "ObjectKey");

	let Returns_Value = Str(Row, "ReturnType") != "void";

	let EventLike = Row.get("Event").and_then(Value::as_bool).unwrap_or(false)
		|| Str(Row, "Method").starts_with("$emit");

	let Register =
		Row.get("Register").and_then(Value::as_bool).unwrap_or(false);

	if !IsOwner(&Owner) {
		Errors.push(format!("contract for {Key}: invalid Owner {Owner}"));
	}

	if !matches!(StockReply.as_str(), "None" | "AwaitRenderer") {
		Errors.push(format!(
			"contract for {Key}: invalid StockReply {StockReply}"
		));
	}

	if !matches!(MountainReply.as_str(), "None" | "RelayResult") {
		Errors.push(format!(
			"contract for {Key}: invalid MountainReply {MountainReply}"
		));
	}

	if !Is_Valid_Side_Effect(&SideEffect) {
		Errors.push(format!(
			"contract for {Key}: invalid SideEffect {SideEffect}"
		));
	}

	if !Is_Valid_Event_Forwarding(&EventForwarding) {
		Errors.push(format!(
			"contract for {Key}: invalid EventForwarding {EventForwarding}"
		));
	}

	if !Is_Valid_Origin(&Origin) {
		Errors.push(format!("contract for {Key}: invalid Origin {Origin}"));
	}

	if RawRelay != (Owner != "Mountain") {
		Errors.push(format!(
			"contract for {Key}: RawRelay must be true iff Owner is not Mountain"
		));
	}

	if MountainForward != (Owner == "Mountain" || Owner == "Split") {
		Errors.push(format!(
			"contract for {Key}: MountainForward must be true iff Owner is Mountain or Split"
		));
	}

	if StockReply == "AwaitRenderer"
		&& !(Owner == "StockRenderer" && Returns_Value)
	{
		Errors.push(format!(
			"contract for {Key}: StockReply AwaitRenderer requires a non-void ReturnType StockRenderer row"
		));
	}

	if MountainReply == "RelayResult"
		&& !(Owner == "Mountain" || Owner == "Split")
	{
		Errors.push(format!(
			"contract for {Key}: MountainReply RelayResult requires a Mountain or Split row"
		));
	}

	if RequiresReplyRouting
		!= (StockReply == "AwaitRenderer"
			|| (MountainReply == "RelayResult" && Returns_Value))
	{
		Errors.push(format!(
			"contract for {Key}: RequiresReplyRouting disagrees with StockReply/MountainReply"
		));
	}

	if RawRelay
		&& MountainForward
		&& !(Owner == "Split" && SideEffect == "NonOverlapping")
	{
		Errors.push(format!(
			"contract for {Key}: RawRelay and MountainForward are both true without an explicit non-overlapping side-effect contract (Owner=Split, SideEffect=NonOverlapping)"
		));
	}

	if Owner == "Split"
		&& !(RawRelay && MountainForward && SideEffect == "NonOverlapping")
	{
		Errors.push(format!(
			"contract for {Key}: Split requires RawRelay, MountainForward and SideEffect NonOverlapping"
		));
	}

	if Owner == "StockRenderer"
		&& !matches!(SideEffect.as_str(), "None" | "StockOnly")
	{
		Errors.push(format!(
			"contract for {Key}: StockRenderer requires SideEffect None or StockOnly"
		));
	}

	if Owner == "Mountain"
		&& !matches!(SideEffect.as_str(), "None" | "MountainOnly")
	{
		Errors.push(format!(
			"contract for {Key}: Mountain requires SideEffect None or MountainOnly"
		));
	}

	if EventLike && EventForwarding == "None" {
		Errors.push(format!(
			"contract for {Key}: event/emit row requires an EventForwarding decision"
		));
	}

	if !EventLike && EventForwarding != "None" {
		Errors.push(format!(
			"contract for {Key}: non-event row must have EventForwarding None"
		));
	}

	if (EventForwarding == "RefreshRoute")
		!= Row.get("Refresh").map(|Each| !Each.is_null()).unwrap_or(false)
	{
		Errors.push(format!(
			"contract for {Key}: Refresh must be present exactly when EventForwarding is RefreshRoute"
		));
	}

	if EventForwarding == "RefreshRoute" {
		if let Some(Route) = Row.get("Refresh") {
			Validate_Refresh_Route(Key, Route, Errors);
		}
	}

	let Has_Provider =
		Row.get("ProviderIDOwner").map(|Each| !Each.is_null()).unwrap_or(false);

	if Register != Has_Provider {
		Errors.push(format!(
			"contract for {Key}: ProviderIDOwner must be present exactly for Register rows"
		));
	}

	if Has_Provider {
		if let Some(Provider) = Row.get("ProviderIDOwner") {
			if Str(Provider, "Namespace").is_empty()
				|| Str(Provider, "Key").is_empty()
			{
				Errors.push(format!(
					"contract for {Key}: ProviderIDOwner needs Namespace and Key"
				));
			}

			if !matches!(
				Str(Provider, "MintedBy").as_str(),
				"Stock" | "Mountain" | "Sky"
			) {
				Errors.push(format!(
					"contract for {Key}: ProviderIDOwner.MintedBy must be Stock, Mountain or Sky"
				));
			}
		}
	}

	if ObjectKey.is_empty() {
		Errors.push(format!("contract for {Key}: ObjectKey must be non-empty"));
	}

	let Guard = Row.get("Guard").cloned().unwrap_or(Value::Null);

	if Owner == "Split" {
		if !Guard.is_null() {
			Errors.push(format!(
				"contract for {Key}: Split rows must not carry a yield Guard"
			));
		}
	} else if Guard.is_null() {
		Errors.push(format!(
			"contract for {Key}: Owner {Owner} requires a generated Guard"
		));
	} else {
		let Condition = Str(&Guard, "Condition");

		let YieldTo = Str(&Guard, "YieldTo");

		if !matches!(
			Condition.as_str(),
			"NativeExtensionHostRPC" | "OriginExtHost"
		) {
			Errors.push(format!(
				"contract for {Key}: Guard.Condition invalid {Condition}"
			));
		}

		if !matches!(YieldTo.as_str(), "Stock" | "Mountain") {
			Errors.push(format!(
				"contract for {Key}: Guard.YieldTo invalid {YieldTo}"
			));
		}
	}
}

use serde_json::Value;

use crate::MainThreadProtocol::{
	Contract::{
		EventForwarding::Fn as Is_Valid_Event_Forwarding,
		Origin::Fn as Is_Valid_Origin,
		Owner::Fn as IsOwner,
		RefreshRoute::Fn as Validate_Refresh_Route,
		SideEffect::Fn as Is_Valid_Side_Effect,
	},
	Derive::Field::Str::Fn as Str,
};
