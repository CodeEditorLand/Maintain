//! # Test::Oracle::Module::ImportsRecordSpecifierNamesAndTypeOnly: Assert imports record specifier names and whether they are type-only.

/// Assert imports record specifier names and whether they are type-only.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert_eq!(Report.Imports.len(), 2);

	assert_eq!(Report.Imports[0].Specifier, "../../base/common/uri.js");

	assert_eq!(Report.Imports[0].Names, vec!["Uri".to_string()]);

	assert_eq!(Report.Imports[0].TypeOnly, false);

	assert_eq!(Report.Imports[1].Specifier, "../../base/common/lifecycle.js");

	assert_eq!(Report.Imports[1].Names, vec!["IDisposable".to_string()]);

	assert_eq!(Report.Imports[1].TypeOnly, true);
}

use std::path::Path;

use LibraryMaintain::Oracle;
