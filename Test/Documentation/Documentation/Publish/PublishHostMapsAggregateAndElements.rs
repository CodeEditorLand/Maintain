//! # Test::Documentation::Documentation::Publish::PublishHostMapsAggregateAndElements: PublishHostMapsAggregateAndElements

#[test]
fn Fn() {
	use LibraryMaintain::Documentation::Publish::Host;

	assert_eq!(Host::Fn("aggregate"), "https://rust.documentation.editor.land/");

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
}
