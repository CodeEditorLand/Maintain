//! # Test::Oracle::Module::ExportsRecordNamedAndDefaultForms: Assert exports record both named and default forms.

/// Assert exports record both named and default forms.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert!(Report.Exports.contains(&"Uri".to_string()));

	assert!(Report.Exports.contains(&"default".to_string()));
}

use std::path::Path;

use LibraryMaintain::Oracle;
