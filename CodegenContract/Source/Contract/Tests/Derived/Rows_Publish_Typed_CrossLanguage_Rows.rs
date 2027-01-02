//! # Contract::Tests::Derived::Rows_Publish_Typed_CrossLanguage_Rows: typed cross-language rows are published and read back with the DTO provenance

/// Typed cross-language rows are published and read back with the DTO provenance.
#[test]
fn Derived_Rows_Publish_Typed_CrossLanguage_Rows() {
	let Output = Sample_Output::Fn();

	let Rows = Derived::Rows(&Output);

	assert_eq!(Rows.len(), 77);

	assert!(
		Rows.iter()
			.all(|Row| Row.Kind == Store::Derived::Kind::DerivedKindEnum::CrossLanguage)
	);

	assert!(Rows.iter().any(|Row| Row.Key == "StatusBarItemDTO"));

	assert!(Rows.iter().any(|Row| Row.Key == "StorageEntryDTO"));

	assert!(Rows.iter().all(|Row| {
		Row.Provenance
			== format!(
				"Maintain Codegen DTO@{}",
				::CodegenDTOModel::Model::Domain_Version
			)
			&& Row.Source_Digest == Output.Source_Digest
			&& Row.Values.iter().any(|Column| Column.Name == "Fields")
	}));

	let Root = Temp_Root::Fn("derived");

	let StorePath = Root.join("Knowledge.redb");

	assert_eq!(
		Derived::Publish_To(&StorePath, &Output)
			.expect("publish cross-language rows"),
		77
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&StorePath,
			Store::Derived::Kind::DerivedKindEnum::CrossLanguage,
		)
		.expect("read cross-language rows")
		.len(),
		77
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

use crate::Contract::Derived;

use crate::Contract::Tests::Support::{Sample_Output, Temp_Root};
