//! # Test::Performance::Catalog::Catalog_Covers_Every_Dimension_With_Relative_Tolerances: the catalog is structurally valid, unique and covers every performance dimension with positive basis-point tolerances and sample floors.

/// The catalog is structurally valid, unique and covers every performance dimension with positive basis-point tolerances and sample floors.
#[test]
fn Catalog_Covers_Every_Dimension_With_Relative_Tolerances() {
	assert!(::PerformanceCore::Catalog::Validate().is_empty());

	let Rows = ::PerformanceCore::Catalog::Rows();

	for Dimension in ::PerformanceCore::Model::Dimension::All() {
		assert!(
			Rows.iter().any(|Each| Each.Dimension == Dimension),
			"dimension {} has a benchmark row",
			Dimension.As_Str()
		);
	}

	for Row in Rows {
		assert!(Row.Regression_Basis_Points > 0);

		assert!(Row.Improvement_Basis_Points > 0);

		assert!(Row.Minimum_Samples >= 1);
	}

	assert!(::PerformanceCore::Catalog::Find("size.generated").is_some());

	assert!(::PerformanceCore::Catalog::Find("size.bundle").is_some());
}
