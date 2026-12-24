//! # Build::Contract::Decision: the one plan row a build runs
//!
//! ## Contract
//!
//! - `Struct`: the resolved plan row: `Profile`, `Route`, `LandRoute`, `Mode`,
//!   `Variant`, `Entry`, `Base`, `Shims`, `Overlays`, `BuildId`, `Release`,
//!   `Defines` and `Externals`.
//! - `Resolve(Profile, Row, Environment) -> Type<Struct>`: resolves the profile
//!   and Route row into the one plan row. `production`/`release` profiles and
//!   `*bundled*` profiles (plus a production `NODE_ENV` on a bundled Route row)
//!   resolve to `mode=bundled`; debug profiles without a bundled Route resolve
//!   to `mode=modules`. A Tauri route resolves to `variant=electron`, a browser
//!   route to `variant=browser`, sessions profiles to `variant=sessions`, and
//!   workbench profiles to `variant=workbench`; the entry is always the logical
//!   `workbench`.
//! - `MUST` accept `LandBundleMode` (`bundled` or `modules`) and
//!   `LandBundleVariant` (`electron`, `browser`, `workbench` or `sessions`) as
//!   explicit overrides and refuse any other value (mechanism: `Normalize_*`).
//! - `MUST` derive `Base` as `/RestBundle/<variant>/` and `BuildId` from the
//!   plan fields (mechanism: `Base`, `Digest`).
//! - `Env_Pairs(&Struct)` returns the `LandBundle*` environment pairs the rest
//!   of the build reads; `MUST` not infer them again from `Pack`/`Boot`.
//!
//! ## Limits
//!
//! - Does not read the Route record or profile file itself; `Build::Driver::CLI`
//!   supplies the profile name and the resolved Route row.
//! - Does not compute `sourceDigest` or `cacheKey`; `Build::Transaction::Bundle` owns those
//!   against the compiled Rest tree and request.
//! - Does not read `Pack`/`Boot` from the environment; those legacy values stay
//!   for diagnostics and old Sky compatibility only.
//!
//! Because: the Rest–Sky bundle protocol has one decision table and `Sky` MUST
//! NOT infer the workbench variant from `Pack`, `Boot` or `Bundle` flags; one
//! resolver keeps the request, the manifest handoff and the Sky page in
//! agreement.

use std::collections::{BTreeMap, HashMap};
use crate::Runtime::Error::{Enum, Result::Type};

use crate::Build::Contract::Decision::Resolve::Fn as Resolve;
use crate::Build::Contract::Decision::Env_Pairs::Fn as Env_Pairs;
use crate::Build::Contract::Decision::Summary::Fn as Summary;
use crate::Build::Contract::Decision::Normalize_Mode::Fn as Normalize_Mode;
use crate::Build::Contract::Decision::Normalize_Variant::Fn as Normalize_Variant;
use crate::Build::Contract::Decision::Variant_Plan::Fn as Variant_Plan;

/// The one resolved plan row a build runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The resolved profile name.
	pub Profile:String,

	/// The Route record's route/preset name (`Bundled`, `Sidecar`, ...).
	pub Route:String,

	/// The Wind route id (`R1`..`R43`).
	pub LandRoute:String,

	/// `bundled` or `modules`.
	pub Mode:String,

	/// `electron`, `browser`, `workbench` or `sessions`.
	pub Variant:String,

	/// The logical Rest entry name (`workbench`).
	pub Entry:String,

	/// The URL base the Sky page and manifest use (`/RestBundle/<variant>/`).
	pub Base:String,

	/// The Rest shim names for the variant, in application order.
	pub Shims:Vec<String>,

	/// The Sky overlay names for the variant, in application order.
	pub Overlays:Vec<String>,

	/// The deterministic plan build id (`<profile>-<digest12>`).
	pub BuildId:String,

	/// Whether this profile is a production/release build.
	pub Release:bool,

	/// Build defines carried by the request.
	pub Defines:BTreeMap<String, String>,

	/// Module specifiers the bundle deliberately leaves external.
	pub Externals:Vec<String>,
}

pub mod Resolve;
pub mod Env_Pairs;
pub mod Summary;
pub mod Normalize_Mode;
pub mod Normalize_Variant;
pub mod Variant_Plan;
