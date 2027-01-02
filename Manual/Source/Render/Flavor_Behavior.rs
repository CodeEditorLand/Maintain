//! # Manual::Render::Flavor_Behavior: one Manual render helper leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `Render::Flavor_Behavior` signature and body
//!   verbatim; sibling helper calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Manual::Render` router; behavior and rendered bytes are
//!   unchanged.

pub(super) fn Fn(Flavor: &Flavor) -> String {
	match Flavor.Name.as_str() {
		"Default" => {
			String::from(
				"No flavor overlay is applied. The base `.env.Land` tiers and the selected shell's default flavors decide routing. The Default icon is used when no shell or flavor rule selects another variant.",
			)
		},

		"RustOnly" => {
			String::from(
				"Every subsystem tier routes to Mountain. IPC, terminal, SCM, language features, search, storage, tasks, auth, encryption and the other routable services use the Rust-native path, with no Node fallback. `TierExtensionHost=Process` keeps the extension host in its own process; `TierWebSocket=Disabled`.",
			)
		},

		"NodeFirst" => {
			String::from(
				"Every subsystem tier routes to Node/Cocoon. IPC, terminal, SCM, language features, search, storage, tasks, auth, encryption and the other routable services use the Node.js waterfall. `TierExtensionHost=Process` keeps the extension host in its own process; `TierWebSocket=Disabled`.",
			)
		},

		"Full" => {
			String::from(
				"Mountain owns the Rust-native subsystems. `TierIPC=NodeDeferred` sends unknown commands to Cocoon after Mountain misses; Tasks and Auth route to Node; WebSocket uses Mist. This is the hybrid flavor intended to ship once Mist is stable.",
			)
		},

		"Bundled" => {
			String::from(
				"`Bundled` is a packaging overlay, not a tier-routing overlay. It contributes the `Bundled` icon and the pack/boot switches, and `Bundled/*` shell variants add it automatically. Pair it with a tier flavor; the shell defaults use `Full+Bundled`. The overlay file itself carries the pack/boot defaults; the shell or the Route record sets the effective `Pack` and `Boot` values.",
			)
		},

		"Reactor" => {
			String::from(
				"`Reactor` is a feature overlay, not a tier-routing or packaging overlay. It sets `CargoFeatures=ReactorBackend`, enabling every declared `Reactor*` Cargo gate: the single-owner state reactors and the completion-driven proactor slices. It includes the build-script lane `ReactorBuild`, but does not by itself turn on the separate `LAND_REACTOR_BUILD=1` caches or timings. The overlay contributes the `Reactor` icon and leaves `Tier*`, `ProductFlavor`, `Pack` and `Boot` unchanged, so it can be combined with `RustOnly`, `NodeFirst`, `Full` and `Bundled`. `RestReactorBuild` is a separate Rest Cargo gate.",
			)
		},

		_ => {
			format!(
				"Overlay `{}` is applied. The overlay table above lists the keys it contributes and the routing table lists the resolved tiers.",
				Flavor.Name
			)
		},
	}
}


use crate::Model::{Flavor};
