//! # Codegen::Output::Tier::CargoFeatures: the tier/flag-to-Cargo-feature mapping
//!
//! ## Contract
//!
//! - `Const`: one row per resolved environment `(Key, Value, Feature)` whose
//!   value selects code that is compiled only behind a Cargo feature. Each row
//!   is derived from the code the feature actually gates, not invented:
//!   - `TierWebSocket=Mist` -> `MistWebSocket`:
//!     `Element/Mountain/Configuration/Source/Binary/Main/Entry/Setup.rs`
//!     compiles the Mist WebSocket transport only under `#[cfg(feature =
//!     "MistWebSocket")]`; without the feature it logs `MistWebSocket feature
//!     off` even though the tier names `Mist`.
//! - `Of(Lookup)`: the one derivation from a resolved environment to the Cargo
//!   features it selects. It reads `Const` plus the truthy `MistDNS` flag
//!   (`Enabled`/`enabled`/`1`/`true`/`On`/`on`, the same spellings
//!   `Mist::Function::Enabled_Value` accepts), which enables `MistDNS`
//!   (`Setup.rs`, `Binary/Build/Support.rs` gate the DNS server behind
//!   `#[cfg(feature = "MistDNS")]`).
//! - Both `Features::Fn` (the printed build environment) and the build driver's
//!   `CargoFeatures` publication read `Of`, so a flavor overlay that declares a
//!   tier cannot compile its implementation out.
//!
//! ## Limits
//!
//! - Only flags whose implementation is feature-gated are mapped.
//!   `TierWebSocket=Mountain` and `TierIPC=Node|NodeDeferred` select runtime
//!   branches, not Cargo features, and stay unmapped.
//! - An unknown or absent value contributes no feature.
//! - `ReactorBackend` and `DevLog` are selected by the profile composer, not by
//!   this table.

/// The flag-to-Cargo-feature mapping: `(Key, Value, Feature)`.
pub const Const:&[(&str, &str, &str)] =
	&[("TierWebSocket", "Mist", "MistWebSocket")];

/// The Cargo features a resolved environment selects through `Const` and the
/// truthy `MistDNS` flag. Order follows `Const`, then `MistDNS`; duplicates
/// are dropped.
pub fn Of<'a>(Lookup:impl Fn(&str) -> Option<&'a str>) -> Vec<&'static str> {
	let mut Out:Vec<&'static str> = Vec::new();

	for (Key, Value, Feature) in Const {
		if Lookup(Key) == Some(*Value) && !Out.contains(Feature) {
			Out.push(*Feature);
		}
	}

	if let Some(Value) = Lookup("MistDNS") {
		if Hosted::Text::Truthy::Fn(Value) && !Out.contains(&"MistDNS") {
			Out.push("MistDNS");
		}
	}

	Out
}
