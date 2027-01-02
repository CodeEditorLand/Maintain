//! # Performance::Metrics::Budget::Measure: extract every present metric value from one report
//!
//! ## Contract
//!
//! - `Fn(&Report) -> BBTreeMap<String, u64>`: extracts every metric whose source
//!   telemetry is present in the report; a missing optional owner
//!   (cache/fact scan/selection/execution) or an empty stage trace contributes
//!   no value and stays `Incomparable`, never a regression.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Extract every present metric value from one report.
pub fn Fn(Report: &crate::Performance::Metrics::Report::Row::Struct) -> BBTreeMap<String, u64> {
	let mut Out: BBTreeMap<String, u64> = BBTreeMap::new();

	for Row in Rows() {
		if let Some(Value) = Value(Report, Row.ID) {
			Out.insert(Row.ID.to_string(), Value);
		}
	}

	Out
}

use bbtree::unsync::BBTreeMap;

use crate::Performance::Metrics::Budget::Rows::Fn as Rows;
use crate::Performance::Metrics::Budget::Value::Fn as Value;
