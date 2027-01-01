//! # Test::Documentation::Documentation::Publish::PublishHostMapsAggregateAndElements: PublishHostMapsAggregateAndElements

#[test]
fn PublishHostMapsAggregateAndElements() {
	use LibraryMaintain::Documentation::Publish::Host;

	assert_eq!(
		Host::Fn("aggregate"),
		"https://rust.documentation.editor.land/"
	);

	assert_eq!(
		Host::Fn("Water"),
		"https://rust.documentation.water.editor.land/"
	);

	assert_eq!(
		Host::Fn("Mountain"),
		"https://rust.documentation.mountain.editor.land/"
	);

	assert_eq!(
		Host::Fn("Common"),
		"https://rust.documentation.common.editor.land/"
	);

	assert_eq!(
		Host::Fn("Maintain"),
		"https://rust.documentation.maintain.editor.land/"
	);

	assert_eq!(
		Host::Fn("SideCar"),
		"https://rust.documentation.sidecar.editor.land/"
	);

	for Name in
		["aggregate", "Water", "Mountain", "Common", "Maintain", "SideCar"]
	{
		Host::Validate(Name, &Host::Fn(Name)).expect("host mapping");
	}

	assert!(
		Host::Validate(
			"Water",
			"https://rust.documentation.mountain.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate("Water", "http://rust.documentation.water.editor.land/")
			.is_err()
	);

	assert!(
		Host::Validate("Water", "https://rust.documentation.water.editor.land")
			.is_err()
	);

	assert!(
		Host::Validate(
			"Water",
			"https://rust.documentation.WATER.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate(
			"aggregate",
			"https://rust.documentation.editor.land/extra"
		)
		.is_err()
	);

	assert!(
		Host::Validate("aggregate", "https://rust.documentation.editor.land")
			.is_err()
	);

	assert!(
		Host::Validate(
			"aggregate",
			"https://rust.documentation.aggregate.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate("-", "https://rust.documentation.-.editor.land/")
			.is_err()
	);

	assert!(
		Host::Validate(
			"Water-",
			"https://rust.documentation.water-.editor.land/"
		)
		.is_err()
	);

	assert!(
		Host::Validate(
			"_Water",
			"https://rust.documentation._water.editor.land/"
		)
		.is_err()
	);
}
