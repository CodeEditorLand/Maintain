//! # Performance::Metrics::Savings::Summary: one-line selection and cache savings summary
//!
//! ## Contract
//!
//! - `Fn(Report::Row::Struct, Selection_JSON, Prefix) -> String`: one-line selection/cache savings summary for text reports, appending Impact closure counts when present.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// One-line selection/cache savings summary for text reports; appends the
/// Impact closure counts when the report carries them, leaving the existing
/// text unchanged otherwise.
pub fn Fn(
	Report: &Report,

	Selection_JSON: Option<serde_json::Value>,

	Prefix: &str,
) -> String {
	let Cache = Cache_Savings(Report);

	let Run = Run_Savings(Report, Prefix);

	let Selection_Text = match Selection_JSON {
		Some(Savings) => {
			format!(
				"selection={} validators={}/{} gates={}/{} rows={}/{}",
				Savings["mode"].as_str().unwrap_or("-"),
				Savings["validators"]["selected"].as_u64().unwrap_or(0),
				Savings["validators"]["total"].as_u64().unwrap_or(0),
				Savings["gates"]["selected"].as_u64().unwrap_or(0),
				Savings["gates"]["total"].as_u64().unwrap_or(0),
				Savings["rows"]["selected"].as_u64().unwrap_or(0),
				Savings["rows"]["total"].as_u64().unwrap_or(0),
			)
		},

		None => String::from("selection=full"),
	};

	let Impact_Text = match Report
		.Selection
		.as_ref()
		.and_then(|Each| Each.Selection.Impact.as_ref())
	{
		Some(Impact) => {
			format!(
				" impact_total={} impact_owners={} impact_fact_families={} impact_producers={} impact_artifacts={} impact_stages={} impact_shards={} impact_cross_owner={} impact_cross_shard={}",
				Impact.Total.Value(),
				Impact.Owners.Value(),
				Impact.Fact_Families.Value(),
				Impact.Producers.Value(),
				Impact.Artifacts.Value(),
				Impact.Stages.Value(),
				Impact.Shards.Value(),
				Impact.Cross_Owner.Value(),
				Impact.Cross_Shard.Value(),
			)
		},

		None => String::new(),
	};

	format!(
		"{Selection_Text} cache_total={} cache_hits={} cache_misses={} run_stages={} run_hits={} run_misses={} run_uncached={}{Impact_Text}",
		Cache["total"].as_u64().unwrap_or(0),
		Cache["hits"].as_u64().unwrap_or(0),
		Cache["misses"].as_u64().unwrap_or(0),
		Run["runs"].as_u64().unwrap_or(0),
		Run["hits"].as_u64().unwrap_or(0),
		Run["misses"].as_u64().unwrap_or(0),
		Run["uncached"].as_u64().unwrap_or(0),
	)
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Savings::Cache::Fn as Cache_Savings;
use crate::Performance::Metrics::Savings::Run::Fn as Run_Savings;
