//! # DeriveReverse::Reverse::Validate::TargetOf: Resolve the target `(Shape, Proxy, Authored)` for one route key.
//!
//! ## Contract
//!
//! - `Fn`: Resolve the target `(Shape, Proxy, Authored)` for one route key.
//!   `Authored` is true when the target came from `DynamicShapeTargets`/
//!   `DynamicProxyTargets` or `RouteBindings`, so the method is not required to
//!   be declared on the shape interface.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Validate`; the parent module owns the shared
//!   contract.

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
pub fn Fn(
	Key:&str,

	Policy:&Policy::Struct::ProjectPolicy,

	Facts:&Protocol,
) -> ErrorResultType<(String, String, bool)> {

	if let (Some(Shapes), Some(Proxies)) =
		(Policy.DynamicShape.get(Key), Policy.DynamicProxy.get(Key))

	{
		if Shapes.is_empty()

			|| Proxies.is_empty()

			|| Shapes.len() != Proxies.len()

		{
			return Err(RuntimeErrorEnum::Manifest(format!(
				"reverse: `{Key}` dynamic shape/proxy targets are inconsistent"
			)));
		}

		return Ok((Shapes.join("|"), Proxies.join("|"), true));
	}

	if Policy.DynamicShape.contains_key(Key)

		|| Policy.DynamicProxy.contains_key(Key)

	{
		return Err(RuntimeErrorEnum::Manifest(format!(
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

		return Err(RuntimeErrorEnum::Manifest(format!(
			"reverse: `{Key}` matches methods on multiple ExtHost shapes ({}); add it to RouteBindings",

			Owners.join(", ")
		)));
	}

	if let Some((Prefix, Method)) =
		crate::Reverse::Validate::Split_Alias::Fn(Key)

	{
		if let Some(Members) = Facts.Members.get(&Prefix) {
			if Members.contains_key(&Method) {
				return Ok((Prefix, Method, false));
			}
		}
	}

	if Facts.MainThread.contains(Key) {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"reverse: `{Key}` names a MainThread*Shape method; reverse targets must be ExtHost* proxies"
		)));
	}

	Err(RuntimeErrorEnum::Manifest(format!(
		"reverse: cannot derive a target for `{Key}`; add it to RouteBindings"
	)))
}

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use crate::Reverse::{Project::Policy, Protocol::Struct::ReverseProtocolRow as Protocol};
