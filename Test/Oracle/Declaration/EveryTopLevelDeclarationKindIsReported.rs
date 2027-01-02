//! # Test::Oracle::Declaration::EveryTopLevelDeclarationKindIsReported: assert every top-level declaration kind is reported with schema, status, language and source digest

/// Assert every top-level declaration kind is reported with schema, status,
/// language and source digest.
#[test]
fn EveryTopLevelDeclarationKindIsReported() {
	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "HoverShape").Kind,
		Oracle::Record::Kind::RecordKindEnum::Interface
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "BaseShape").Kind,
		Oracle::Record::Kind::RecordKindEnum::Interface
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "Client").Kind,
		Oracle::Record::Kind::RecordKindEnum::Class
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "FileType").Kind,
		Oracle::Record::Kind::RecordKindEnum::Enum
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "Position").Kind,
		Oracle::Record::Kind::RecordKindEnum::TypeAlias
	);

	assert_eq!(
		crate::Support::Named::Fn(&Report, "MainContext").Kind,
		Oracle::Record::Kind::RecordKindEnum::Variable
	);

	assert_eq!(Report.Schema, "Maintain.Oracle/2");

	assert_eq!(Report.Status, "ObservedSyntaxPlusSameFileHeritage");

	assert_eq!(Report.Language, "typescript");

	assert_eq!(Report.SourceSHA256.len(), 64);
}

use Oracle;
