//! # Test::Oracle::Declaration::ExternalHeritageIsNamedNotDescribed: Assert external heritage names are recorded and reported as unresolved.

/// Assert external heritage names are recorded and reported as unresolved.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "Client").Heritage,

		vec!["BaseClient".to_string(), "IDisposable".to_string()]
	);

	assert!(Report.Unresolved.contains(
		&"heritage BaseClient not declared in this file".to_string()
	));

	assert!(Report.Unresolved.contains(
		&"heritage IDisposable not declared in this file".to_string()
	));
}

use std::path::Path;

use LibraryMaintain::Oracle;
