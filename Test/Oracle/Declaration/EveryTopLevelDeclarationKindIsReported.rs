//! # Test::Oracle::Declaration::EveryTopLevelDeclarationKindIsReported: Assert every top-level declaration kind is reported with schema, status,

/// Assert every top-level declaration kind is reported with schema, status,
/// language and source digest.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "HoverShape").Kind,

		Oracle::Record::Kind::Enum::Interface
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "BaseShape").Kind,

		Oracle::Record::Kind::Enum::Interface
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "Client").Kind,

		Oracle::Record::Kind::Enum::Class
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "FileType").Kind,

		Oracle::Record::Kind::Enum::Enum
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "Position").Kind,

		Oracle::Record::Kind::Enum::TypeAlias
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "MainContext").Kind,

		Oracle::Record::Kind::Enum::Variable
	);

	assert_eq!(Report.Schema, "Maintain.Oracle/2");

	assert_eq!(Report.Status, "ObservedSyntaxPlusSameFileHeritage");

	assert_eq!(Report.Language, "typescript");

	assert_eq!(Report.SourceSHA256.len(), 64);
}

use std::path::Path;

use LibraryMaintain::Oracle;
