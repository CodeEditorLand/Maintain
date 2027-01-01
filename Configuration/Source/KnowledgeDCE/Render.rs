//! # KnowledgeDCE::Render: the generated static route-dispatch helper
//!
//! ## Contract
//!
//! - `RouteDispatch(Values, Digests) -> String`: the TypeScript helper Wind's
//!   `_ResolveTierForRoute.ts` and Sky's define block consume:
//!   `MountainOwnedRoutes` is the sorted pinned prefix list and
//!   `RouteDispatchOf(Tiers)` projects every `ChannelRouteTier` prefix through
//!   `Tiers[Capability] ?? "Mountain"`, then forces every pinned prefix to
//!   `"Mountain"`.
//! - `MUST` name the short input digests in the header so the generated helper
//!   states which mirror it came from (mechanism:
//!   `Render/RouteDispatch.template` real template asset filled through
//!   `::Generator::Render::Template::Fill`).
//! - `MUST` emit the static TypeScript helper from the real template asset, not
//!   from Rust string literals.
//!
//! ## Limits
//!
//! - Emits text only; `Run` owns the write-if-changed decision.

use bbtree::unsync::BBTreeMap;

use ::Generator::KnowledgeDCE::{
	Contract::{
		ChannelRegistrySource,
		ChannelRouteMapSource,
		MountainOwnedSource,
	},
	JSON::Literal,
};

use super::Values::Values;

/// The generated static dispatch helper for Wind/Sky.
pub fn RouteDispatch(
	Values:&Values,

	Digests:&BBTreeMap<String, String>,
) -> String {

	let Short = |Path:&str| -> String {
		Digests
			.get(Path)
			.map(|Each| Each.chars().take(12).collect())
			.unwrap_or_default()
	};

	let ChannelRouteMap = Short(ChannelRouteMapSource);

	let Channel = Short(ChannelRegistrySource);

	let MountainOwned = Short(MountainOwnedSource);

	let mut Pins = String::new();

	for Prefix in &Values.MountainOwnedRoutes {
		let _ = write!(Pins, "\t{},\n", Literal(Prefix));
	}

	::Generator::Render::Template::Fill(
		include_str!("Render/RouteDispatch.template"),

		&[
			("CHANNEL_ROUTE_MAP", ChannelRouteMap.as_str()),

			("CHANNEL", Channel.as_str()),

			("MOUNTAIN_OWNED_ROUTE", MountainOwned.as_str()),

			("PINS", Pins.as_str()),
		],
	)
}

use std::fmt::Write as _;
