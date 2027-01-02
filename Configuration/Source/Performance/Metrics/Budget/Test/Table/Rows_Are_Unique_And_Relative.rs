//! # Performance::Metrics::Budget::Test::Table::Rows_Are_Unique_And_Relative: Budget rows are unique and every tolerance is relative.

/// Budget rows are unique and every tolerance is relative.
#[test]
fn Rows_Are_Unique_And_Relative() {
	assert!(Validate().is_empty());

	assert!(Rows().iter().all(|Each| {
		Each.Regression_Basis_Points > 0
			&& Each.Improvement_Basis_Points > 0
	}));
}

use crate::Performance::Metrics::Budget::Rows::Fn as Rows;
use crate::Performance::Metrics::Budget::Validate::Fn as Validate;
