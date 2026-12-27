//! # ServiceGraph::Report: machine-readable report projection
//!
//! ## Contract
//!
//! - `Json::Fn(Validation, Disabled, Sides) -> serde_json::Value`: the
//!   CheckServiceGraph-shaped report with keys `ok`, `summary`, `findings`,
//!   `unused`, `dynamicOnly`, `duplicateIds`, `duplicateSymbols`,
//!   `multiRegistrant`, `bag`, `tauri`, `disabledImpact` and `profile`.
//!   `profile` is `null` when `Sides` is empty; `disabledImpact` is computed
//!   from `Disabled`.
//!
//! ## Limits
//!
//! - Object key order follows `serde_json`'s map; JSON values are identical to
//!   the retired report, whitespace is not.

pub mod Json {
	//! # ServiceGraph::Report::Json: the JSON report value
	//!
	//! ## Contract
	//!
	//! - `Fn(Validation, Disabled, Sides) -> serde_json::Value`: build the
	//!   machine-readable report from a validation result.

	/// Build the machine-readable report from a validation result.
	pub fn Fn(
		Validation:&crate::ServiceGraph::Result::Struct,
		Disabled:&[String],
		Sides:&[String],
	) -> serde_json::Value {
		let Errors = Validation
			.Findings
			.iter()
			.filter(|Finding| Finding.severity == "error")
			.count();

		let DisabledImpact = match Disabled.is_empty() {
			true => Vec::new(),

			false => {
				crate::ServiceGraph::DisabledImpact::Fn(
					&Validation.Graph,
					Disabled,
				)
			},
		};

		let Profile = match Sides.is_empty() {
			true => serde_json::Value::Null,

			false => {
				let Profile = crate::ServiceGraph::Profile::Struct {
					ReachableSides:Sides.to_vec(),

					DisabledModules:Disabled.to_vec(),

					IncludeUnknown:false,
				};

				let Result = crate::ServiceGraph::ProfileReachability::Fn(
					Validation, &Profile,
				);

				serde_json::to_value(&Result).unwrap_or(serde_json::Value::Null)
			},
		};

		serde_json::json!({
			"ok":Errors == 0,
			"summary":Validation.Summary,
			"findings":Validation.Findings,
			"unused":Validation.Analysis.Unused,
			"dynamicOnly":Validation.Analysis.DynamicOnly,
			"duplicateIds":Validation.Analysis.DuplicateIds,
			"duplicateSymbols":Validation.Analysis.DuplicateSymbols,
			"multiRegistrant":Validation.Analysis.MultiRegistrant,
			"bag":{
				"undeclaredReads":Validation.Bag.UndeclaredReads,
				"unpopulatedReads":Validation.Bag.UnpopulatedReads,
				"declaredNotPopulated":Validation.Bag.DeclaredNotPopulated,
				"unreadAccessorKeys":Validation.Bag.UnreadAccessorKeys,
				"exposed":Validation.Bag.Exposed,
			},
			"tauri":{
				"providers":Validation.Tauri.Providers,
				"missingProviders":Validation.Tauri.MissingProviders,
				"unresolvedProviders":Validation.Tauri.UnresolvedProviders,
				"managedWithoutConsumers":Validation.Tauri.ManagedWithoutConsumers,
			},
			"disabledImpact":DisabledImpact,
			"profile":Profile,
		})
	}
}
