use super::Fill;

#[test]
fn Fn_Replaces_Every_Known_Slot() {

	let Filled = Fill(
		"head __LAND_TEMPLATE_A__ mid __LAND_TEMPLATE_B__ tail",

		&[("A", "one"), ("B", "two")],
	);

	assert_eq!(Filled, "head one mid two tail");
}

#[test]
fn Fn_Does_Not_Rescan_Inserted_Values() {

	let Filled = Fill(
		"__LAND_TEMPLATE_A____LAND_TEMPLATE_B__",

		&[("A", "__LAND_TEMPLATE_B__"), ("B", "changed")],
	);

	assert_eq!(Filled, "__LAND_TEMPLATE_B__changed");
}

#[test]
fn Fn_Keeps_Unknown_Slots_Verbatim() {

	let Filled = Fill(
		"__LAND_TEMPLATE_A__ __LAND_TEMPLATE_MISSING__",

		&[("A", "value")],
	);

	assert_eq!(Filled, "value __LAND_TEMPLATE_MISSING__");
}

#[test]
fn Fn_Handles_Empty_And_Unterminated_Text() {

	assert_eq!(Fill("", &[]), "");

	assert_eq!(Fill("plain text", &[("A", "x")]), "plain text");

	assert_eq!(
		Fill("before __LAND_TEMPLATE_OPEN", &[("A", "x")]),

		"before __LAND_TEMPLATE_OPEN"
	);
}
