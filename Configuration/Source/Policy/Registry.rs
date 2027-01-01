//! # Policy::Registry: where a chained dependency's version comes from
//!
//! ## Contract
//!
//! - `PolicyRegistry`: the dependencies Land does not take from the public
//!   registry, the organisations that own their forks, Land's own decision per
//!   name, and the lookup used outside the chain.
//! - `Chain` names the dependencies Land decides: a crate whose name is in
//!   `Chain` takes its version from `EffectiveLatest` or does not move
//!   (mechanism:
//!   `Update::Planning::Plan::Run::Build::Manifest::Cargo::Governed::Fn`).
//! - `EffectiveLatest` MUST hold the only version a chained dependency may be
//!   written to; a name in `Chain` with no entry is reported and left alone
//!   (mechanism: `match` on the map lookup).
//! - A name outside `Chain` is public and takes the expansion rule
//!   (`Cargo::PolicyCargo::ExpandVersions`) (mechanism:
//!   `Update::Planning::Plan::Run::Build::Write::Pin::Fn`).
//!
//! ## Limits
//!
//! - `ProtoOrdinate`, `Providers` and `Fallback` are carried in the schema and
//!   the default policy; no verb reads them yet.
//! - Does not assemble a URL or contact a registry: it holds names and versions
//!   only.
//!
//! Because: for a patched or vendored dependency the newest published version
//! is the wrong answer, and Land's own decision is the only one a pass may
//! write.

/// Where each chained dependency's version comes from.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Registry")]
#[serde(rename_all = "camelCase")]
pub struct PolicyRegistry {
	/// The workspace package that names the protocol Land targets.
	#[serde(default)]
	pub ProtoOrdinate: String,

	/// The organisations that own the forks in the chain.
	#[serde(default)]
	pub Providers: Vec<String>,

	/// The dependencies Land does not take from the public registry.
	#[serde(default)]
	pub Chain: Vec<String>,

	/// Land's own decision for each chained dependency's version.
	#[serde(default)]
	#[schemars(with = "std::collections::BTreeMap<String, String>")]
	pub EffectiveLatest: BBTreeMap<String, String>,

	/// The lookup used for everything outside the chain.
	#[serde(default)]
	pub Fallback: String,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment: Option<String>,
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
