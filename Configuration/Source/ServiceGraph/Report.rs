//! # ServiceGraph::Report: machine-readable report projection
//!
//! ## Contract
//!
//! - `JSON::Fn(Validation, Disabled, Sides) -> serde_json::Value`: the
//!   CheckServiceGraph-shaped report with keys `ok`, `summary`, `findings`,
//!   `unused`, `dynamicOnly`, `duplicateIDs`, `duplicateSymbols`,
//!   `multiRegistrant`, `bag`, `tauri`, `disabledImpact` and `profile`.
//!   `profile` is `null` when `Sides` is empty; `disabledImpact` is computed
//!   from `Disabled`.
//!
//! ## Limits
//!
//! - Object key order follows `serde_json`'s map; JSON values are identical to
//!   the retired report, whitespace is not.

pub mod JSON {
	//! # ServiceGraph::Report::JSON: the JSON report value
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
			"bag":{
				"declaredNotPopulated":Validation.Bag.DeclaredNotPopulated,
				"exposed":Validation.Bag.Exposed,
				"undeclaredReads":Validation.Bag.UndeclaredReads,
				"unpopulatedReads":Validation.Bag.UnpopulatedReads,
				"unreadAccessorKeys":Validation.Bag.UnreadAccessorKeys,
			},
			"disabledImpact":DisabledImpact,
			"duplicateIDs":Validation.Analysis.DuplicateIDs,
			"duplicateSymbols":Validation.Analysis.DuplicateSymbols,
			"dynamicOnly":Validation.Analysis.DynamicOnly,
			"findings":Validation.Findings,
			"multiRegistrant":Validation.Analysis.MultiRegistrant,
			"ok":Errors == 0,
			"profile":Profile,
			"summary":Validation.Summary,
			"tauri":{
				"managedWithoutConsumers":Validation.Tauri.ManagedWithoutConsumers,
				"missingProviders":Validation.Tauri.MissingProviders,
				"providers":Validation.Tauri.Providers,
				"unresolvedProviders":Validation.Tauri.UnresolvedProviders,
			},
			"unused":Validation.Analysis.Unused,
		})
	}
}
