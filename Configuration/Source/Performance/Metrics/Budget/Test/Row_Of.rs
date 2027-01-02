//! # Performance::Metrics::Budget::Test::Row_Of: find one budget verdict JSON row by ID

/// Find the budget verdict JSON row with `ID`.
pub(crate) fn Fn<'a>(
	Rows_JSON: &'a [serde_json::Value],

	ID: &str,
) -> &'a serde_json::Value {
	Rows_JSON
		.iter()
		.find(|Each| Each["id"] == ID)
		.unwrap_or_else(|| panic!("budget row {ID} missing"))
}
