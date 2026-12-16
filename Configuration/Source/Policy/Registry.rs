//! # Policy::Registry: where a chained dependency's version comes from
//!
//! ## What this is
//!
//! The dependencies Land does not take from the public registry, the
//! organisations that own their forks, and Land's own decision per name.
//!
//! ## Why it exists
//!
//! For a patched or vendored dependency the newest published version is the
//! wrong answer, and Land's own decision is the only version a pass may
//! write. Holding that decision per crate means a verb looks a name up
//! instead of reasoning about forks.
//!
//! ## What it refuses
//!
//! - A version outside the chain: a name not in `Chain` is public and goes to
//!   the availability layer.
//! - A chain entry with no decision: a missing `EffectiveLatest` entry means
//!   the pass may not write that name.
//! - A guessed provider: `Providers` names organisations, not a URL a verb
//!   assembles.

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

/// Where each chained dependency's version comes from.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Registry")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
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
	#[schemars(with = "std::collections::BTreeMap<String, String>")]
	pub EffectiveLatest:BBTreeMap<String, String>,

	/// The lookup used for everything outside the chain.
	#[serde(default)]
	pub Fallback:String,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,
}
