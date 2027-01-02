//! # Test::Oracle::Declaration::ClassMembersIncludeConstructorStaticAndProperty: assert a class reports its constructor, static method, property and instance method

/// Assert a class reports its constructor, static method, property and
/// instance method.
#[test]
fn ClassMembersIncludeConstructorStaticAndProperty() {
	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	let Client = crate::Support::Named::Fn(&Report, "Client");

	assert_eq!(
		crate::Support::Member::Fn(Client, "constructor").Kind,
		Oracle::Record::MemberKind::RecordMemberKind::Constructor
	);

	assert_eq!(
		crate::Support::Member::Fn(Client, "create").Kind,
		Oracle::Record::MemberKind::RecordMemberKind::Method
	);

	assert_eq!(crate::Support::Member::Fn(Client, "create").Static, true);

	assert_eq!(
		crate::Support::Member::Fn(Client, "create").Type.as_deref(),
		Some("Client")
	);

	assert_eq!(
		crate::Support::Member::Fn(Client, "channel").Kind,
		Oracle::Record::MemberKind::RecordMemberKind::Property
	);

	assert_eq!(crate::Support::Member::Fn(Client, "channel").Static, false);

	assert_eq!(
		crate::Support::Member::Fn(Client, "channel").Type.as_deref(),
		Some("string")
	);

	let Stat = crate::Support::Member::Fn(Client, "stat");

	assert_eq!(Stat.Parameters.len(), 1);

	assert_eq!(Stat.Parameters[0].Name, "resource");

	assert_eq!(Stat.Type.as_deref(), Some("Promise<number>"));
}

use Oracle;
