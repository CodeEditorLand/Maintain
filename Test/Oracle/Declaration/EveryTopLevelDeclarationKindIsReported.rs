//! # Test::Oracle::Declaration::EveryTopLevelDeclarationKindIsReported: Assert every top-level declaration kind is reported with schema, status,

use std::path::Path;

use LibraryMaintain::Oracle;

/// Assert every top-level declaration kind is reported with schema, status,
/// language and source digest.
#[test]
fn Fn() {
	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert_eq!(crate::Support::Named::Fn(&Report, "HoverShape").Kind, Oracle::Kind::Interface);

	assert_eq!(crate::Support::Named::Fn(&Report, "BaseShape").Kind, Oracle::Kind::Interface);

	assert_eq!(crate::Support::Named::Fn(&Report, "Client").Kind, Oracle::Kind::Class);

	assert_eq!(crate::Support::Named::Fn(&Report, "FileType").Kind, Oracle::Kind::Enum);

	assert_eq!(crate::Support::Named::Fn(&Report, "Position").Kind, Oracle::Kind::TypeAlias);

	assert_eq!(crate::Support::Named::Fn(&Report, "MainContext").Kind, Oracle::Kind::Variable);

	assert_eq!(Report.Schema, "Maintain.Oracle/2");

	assert_eq!(Report.Status, "ObservedSyntaxPlusSameFileHeritage");

	assert_eq!(Report.Language, "typescript");

	assert_eq!(Report.SourceSha256.len(), 64);
}
