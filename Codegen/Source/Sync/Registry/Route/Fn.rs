//! # Codegen::Sync::Registry::Route::Fn: render the channel route metadata mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact::Struct>`: read the `Route::Alias`,
//!   `Route::Predicate`, `Route::Tier` and `Route::Swallow` constants through
//!   `Derive::Channel::Extract::RouteTable::Fn::Fn`, render
//!   `ChannelRouteMap.ts` and return its path and text.
//! - `MUST` refuse empty alias, predicate, tier or swallow sets naming the
//!   source path (mechanism: empty check mapped to `Enum::Manifest`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not resolve a channel prefix to a wire; Wind's `ChannelRoute.ts` owns
//!   that.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// Render the channel route metadata mirror as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, either
/// metadata constant is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::super::super::Artefact::Struct> {
	let At = LandRoot.join(super::Constants::Source::Const);

	let Text = super::super::super::Read::Fn(&At)?;

	let (Aliases, Predicates, Tiers, Swallows) =
		::Derive::Channel::Extract::RouteTable::Fn::Fn(
			LandRoot,
			&Text,
			super::Constants::Source::Const,
		)
		.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	if Aliases.is_empty()
		|| Predicates.is_empty()
		|| Tiers.is_empty()
		|| Swallows.is_empty()
	{
		return Err(Enum::Manifest(format!(
			"{}: no route metadata rows found",
			At.display()
		)));
	}

	Ok(super::super::super::Artefact::Struct {
		Path:LandRoot.join(super::Constants::Destination::Const),
		Text:super::Render::Fn(&Aliases, &Predicates, &Tiers, &Swallows)?,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
