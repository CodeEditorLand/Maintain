//! # StateAuthority::Support::Protocol::StockMethods: derive StockRenderer methods of one shape from MainThreadProtocol rows

/// Derive the StockRenderer method list of one shape from the typed
/// `Store::Derived::MainThreadProtocol` rows.
pub(crate) fn Fn(
	Rows: &[Store::Derived::Row::DerivedRowType],

	Shape: &str,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Row in Rows {
		if Text(Row, "Shape").as_deref() != Some(Shape) {
			continue;
		}

		if Text(Row, "Owner").as_deref() != Some("StockRenderer") {
			continue;
		}

		let Some(Method) = Text(Row, "Method") else {
			continue;
		};

		let Method = Method.trim_start_matches('$').to_string();

		if !Out.contains(&Method) {
			Out.push(Method);
		}
	}

	Out
}

use crate::Support::Protocol::Text::Fn as Text;
