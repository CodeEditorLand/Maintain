//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy/Registry.rs
//=============================================================================//
// Module: Registry
//
// Brief Description: Where each chained dependency's version comes from.
//
// WHY THIS EXISTS:
// ================
//
// Some dependencies Land does not take from the public registry, because
// it patches or vendors them. For those, the newest published version is
// the wrong answer and Land's own decision is the only version a pass may
// write. This type holds that decision per crate, so a verb looks a name
// up instead of reasoning about forks.
//
// WHAT IT REFUSES:
// ================
//
// - A version outside the chain: a name that is not in `Chain` is public
//   and goes to the availability layer, never to `EffectiveLatest`.
// - A chain entry with no decision: `EffectiveLatest` is what a write may
//   use, and a missing entry means the pass may not write that name.
// - A guessed provider: `Providers` names the organisations that own the
//   fork, not a URL a verb assembles.
//=============================================================================//

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Where each chained dependency's version comes from.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Registry {
	/// The workspace package that names the protocol Land targets.
	#[serde(default)]
	pub ProtoOrdinate:String,

	/// The organisations that own the forks in the chain.
	#[serde(default)]
	pub Providers:Vec<String>,

	/// The dependencies Land does not take from the public registry.
	#[serde(default)]
	pub Chain:Vec<String>,

	/// Land's own decision for each chained dependency's version.
	#[serde(default)]
	pub EffectiveLatest:BTreeMap<String, String>,

	/// The lookup used for everything outside the chain.
	#[serde(default)]
	pub Fallback:String,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,
}
