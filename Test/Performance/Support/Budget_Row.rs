//! # Test::Performance::Support::Budget_Row: find one budget row by id or panic naming the missing id

/// Find one budget row by id or panic naming the missing id.
pub(crate) fn Fn<'a>(
	Rows: &'a [serde_json::Value],

	ID: &str,
) -> &'a serde_json::Value {
	Rows.iter()
		.find(|Each| Each["id"] == ID)
		.unwrap_or_else(|| panic!("budget row {ID} missing"))
}
