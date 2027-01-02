//! # Performance::Metrics::Savings::JSON: combined selection and cache savings object
//!
//! ## Contract
//!
//! - `Fn(Report::Row::Struct, Selection_JSON, Prefix) -> serde_json::Value`: combined selection/cache savings object for JSON report extras, with an additive `impact` object when the report carries Impact closure counts.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Combined selection/cache savings object for JSON report extras; when the
/// report carries Impact closure counts, an additive `impact` object is
/// included and the existing `cache`/`run`/`selection` keys are unchanged.
pub fn Fn(
	Report: &Report,

	Selection_JSON: Option<serde_json::Value>,

	Prefix: &str,
) -> serde_json::Value {
	let mut Out = serde_json::json!({
		"cache":Cache_Savings(Report),
		"run":Run_Savings(Report, Prefix),
		"selection":Selection_JSON,
	});

	if let Some(Impact) = Report
		.Selection
		.as_ref()
		.and_then(|Each| Each.Selection.Impact.as_ref())
	{
		if let Some(Object) = Out.as_object_mut() {
			Object.insert(
				String::from("impact"),
				serde_json::to_value(Impact).unwrap_or(serde_json::Value::Null),
			);
		}
	}

	Out
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Savings::Cache::Fn as Cache_Savings;
use crate::Performance::Metrics::Savings::Run::Fn as Run_Savings;
