//! # Test::Oracle::Member::FiveParameterOperationKeepsEveryParameterAndItsText: assert a five-parameter method keeps every parameter name, optionality and type text

/// Assert a five-parameter method keeps every parameter name, optionality and
/// type text.
#[test]
fn FiveParameterOperationKeepsEveryParameterAndItsText() {
	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	let Hover = crate::Support::Member::Fn(
		crate::Support::Named::Fn(&Report, "HoverShape"),
		"$provideHover",
	);

	assert_eq!(
		Hover.Kind,
		Oracle::Record::MemberKind::RecordMemberKind::Method
	);

	assert_eq!(Hover.Parameters.len(), 5);

	assert_eq!(Hover.Parameters[0].Name, "handle");

	assert_eq!(Hover.Parameters[0].Type.as_deref(), Some("number"));

	// Required, and its type is a union with undefined: two separate facts.
	assert_eq!(Hover.Parameters[3].Name, "context");

	assert_eq!(Hover.Parameters[3].Optional, false);

	assert_eq!(
		Hover.Parameters[3].Type.as_deref(),
		Some("languages.HoverContext<{ id: number }> | undefined")
	);

	assert_eq!(Hover.Parameters[4].Name, "token");

	assert_eq!(Hover.Parameters[4].Type.as_deref(), Some("CancellationToken"));

	assert_eq!(Hover.Type.as_deref(), Some("Promise<HoverWithId | undefined>"));
}

use Oracle;
