//! # Test::Oracle::Evidence::ByteOffsetsAreUTF8NotUTF16: Assert evidence offsets count UTF-8 bytes, not UTF-16 code units.

/// Assert evidence offsets count UTF-8 bytes, not UTF-16 code units.
#[test]
fn Fn() {

	// The emoji is four UTF-8 bytes and two UTF-16 code units, so a UTF-16
	// offset would land two bytes short of the declaration.
	let Text = "// \u{1F600}\ninterface Shape {\n$ping(): void;\n}\n";

	let Report = crate::Support::Read::Fn(Text);

	let Ping = crate::Support::Member::Fn(
		crate::Support::Named::Fn(&Report, "Shape"),

		"$ping",
	);

	assert_eq!(
		Ping.Evidence.StartByte as usize,

		Text.find("$ping").expect("the fixture declares it")
	);

	assert_eq!(Ping.Evidence.StartLine, 3);
}

use std::path::Path;

use LibraryMaintain::Oracle;
