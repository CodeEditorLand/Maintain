//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::SideEffect: derive the explicit side-effect contract of a method
//!
//! ## Contract
//!
//! - `Fn(Method:&str, Fact:&Store::Upstream::VSCodeProtocolMethod::Type,
//!   Owner:&str) -> String`: `NonOverlapping` for Split, `None` for events and
//!   read-only verbs, otherwise `MountainOnly` or `StockOnly` by owner.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Derive the explicit side-effect contract for one method.
pub fn Fn(
	Method: &str,

	Fact: &Store::Upstream::VSCodeProtocolMethod::Type,

	Owner: &str,
) -> String {
	if Owner == "Split" {
		return "NonOverlapping".to_string();
	}

	if Is_Event_Like(Method, Fact) {
		return "None".to_string();
	}

	let Lower = Bare_Method(Method).to_ascii_lowercase();

	if [
		"get", "list", "search", "resolve", "compute", "count", "fetch",
		"stat", "read", "check", "is", "has", "find", "query", "select",
		"report", "provide", "tokens", "fileis", "as", "custom", "validate",
		"trystart", "load", "lookup",
	]
	.iter()
	.any(|Prefix| Lower.starts_with(*Prefix))
		&& ![
			"register",
			"unregister",
			"update",
			"set",
			"dispose",
			"delete",
			"remove",
			"save",
			"open",
			"close",
			"show",
			"hide",
			"reveal",
			"create",
			"execute",
			"start",
			"stop",
			"run",
			"write",
			"copy",
			"rename",
			"mkdir",
			"postmessage",
			"send",
			"fire",
			"apply",
			"tryapply",
			"tryset",
			"tryshow",
			"tryhide",
			"tryreveal",
			"tryinsert",
			"trycreate",
			"tryopen",
			"trysave",
			"change",
			"splice",
			"add",
			"append",
			"publish",
			"handle",
			"complete",
			"terminate",
			"acquire",
			"release",
			"transfer",
			"prompt",
			"wait",
			"fork",
			"request",
			"ensure",
			"activate",
			"deactivate",
			"initialize",
			"finish",
			"mark",
			"subscribe",
			"unsubscribe",
			"reconcile",
			"disable",
			"enable",
			"edit",
			"move",
			"swap",
			"split",
			"join",
		]
		.iter()
		.any(|Prefix| Lower.starts_with(*Prefix))
	{
		return "None".to_string();
	}

	if Owner == "Mountain" {
		"MountainOnly".to_string()
	} else {
		"StockOnly".to_string()
	}
}

use crate::MainThreadProtocol::Derive::Shape::{
	BareMethod::Fn as Bare_Method,
	EventLike::Fn as Is_Event_Like,
};
