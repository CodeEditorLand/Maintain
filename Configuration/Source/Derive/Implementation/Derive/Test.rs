//! # Derive::Implementation::Derive::Test: Unit tests for the implementation-ledger parsers.

use std::collections::BTreeSet;

use crate::Derive::Implementation::{
	Parse::{ArmLiterals::Fn as ArmLiterals, UsizeConst::Fn as UsizeConst},
	Record::Table::ReverseRow::Struct as ReverseRow,
	Surface::Roots::Fn as Roots,
};

#[test]
fn UsizeConstReadsSpacedAndTightDeclarations() {
	let Text = "pub const ENTRY_COUNT: usize = 2121usize;\n\npub const OTHER:usize = 3usize;\n";

	assert_eq!(UsizeConst(Text, "ENTRY_COUNT"), 2121);

	assert_eq!(UsizeConst(Text, "OTHER"), 3);

	assert_eq!(UsizeConst(Text, "ABSENT"), 0);
}

#[test]
fn ArmLiteralsSkipsCommentsAndKeepsMultiLineArms() {
	let Text = "// \"Commented\" => nope\n/* \"Blocked\" | nope */\n\"A\" |\n\"B\" => 1,\n\"C\" => 2,\n";

	let Found = ArmLiterals(Text);

	let Expected:BTreeSet<String> =
		["A", "B", "C"].into_iter().map(String::from).collect();

	assert_eq!(Found, Expected);
}

#[test]
fn ReverseRowReadsFamilyAndHandlerId() {
	let Text = r#"{"Key":"k","Kind":"Request","Shape":"ExtHostThing","Proxy":"$p","Family":"Thing","HandlerId":"Reverse.ts#k","Source":"HandTable"}"#;

	let Row:ReverseRow = serde_json::from_str(Text).expect("reverse row");

	assert_eq!(Row.Family, "Thing");

	assert_eq!(Row.HandlerID, "Reverse.ts#k");
}

#[test]
fn RootsDropSubmoduleLeaves() {
	let All:Vec<String> = [
		"VSCodeAPI/commands/executeCommand",
		"VSCodeAPI/commands/executeCommand/Contract",
		"VSCodeAPI/commands/executeCommand/Contract/EVIDENCE",
		"VSCodeAPI/env/appHost",
		"VSCodeAPI/env/appHost/Effect",
	]
	.into_iter()
	.map(String::from)
	.collect();

	let Expected:Vec<String> =
		["VSCodeAPI/commands/executeCommand", "VSCodeAPI/env/appHost"]
			.into_iter()
			.map(String::from)
			.collect();

	assert_eq!(Roots("VSCodeAPI", &All), Expected);
}
