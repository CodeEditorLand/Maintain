//! # Test::Validate::Extractor::Descriptor::icon_variant_derivation_follows_of_environment_precedence: Icon variant derivation follows of environment precedence.

/// Icon variant derivation follows of environment precedence.
#[test]
fn icon_variant_derivation_follows_of_environment_precedence() {

	let mut Keys:Vec<String> = ::Icon::Variant::IconVariant::All
		.iter()
		.map(|Each| Each.Key().to_string())
		.collect();

	Keys.sort();

	assert_eq!(
		Keys,

		vec![
			"bundled",

			"default",

			"embedded",

			"full",

			"nodefirst",

			"reactor",

			"rustonly"
		]
	);

	for Variant in ::Icon::Variant::IconVariant::All {
		assert_eq!(
			::Icon::Variant::IconVariant::From_Key(Variant.Key()),

			Some(*Variant)
		);
	}

	let Base:BBTreeMap<String, String> =
		[("LandPreset", "Sidecar"), ("Pack", ""), ("Variant", "Mountain")]
			.into_iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect();

	let Derive = |Environment:&BBTreeMap<String, String>| {
		::Icon::Variant::IconVariant::Of_Environment(Environment).Key()
	};

	assert_eq!(Derive(&Base), "rustonly");

	let Mutate = |Key:&str, Value:&str| {
		let mut Environment = Base.clone();

		Environment.insert(Key.to_string(), Value.to_string());

		Environment
	};

	assert_eq!(Derive(&Mutate("IconVariant", "reactor")), "reactor");

	assert_eq!(
		Derive(&Mutate("CargoFeatures", "ReactorBackend,RouteWindow")),

		"reactor"
	);

	assert_eq!(Derive(&Mutate("CargoFeatures", "RestReactorBuild")), "reactor");

	assert_eq!(Derive(&Mutate("LandPreset", "Minimal")), "embedded");

	assert_eq!(Derive(&Mutate("LandPreset", "Embedded")), "embedded");

	assert_eq!(Derive(&Mutate("Pack", "workbench")), "bundled");

	assert_eq!(Derive(&Mutate("Variant", "Bundled/Sessions")), "bundled");

	assert_eq!(Derive(&Mutate("Variant", "Node")), "nodefirst");

	assert_eq!(Derive(&Mutate("Variant", "Electron")), "full");

	assert_eq!(Derive(&Mutate("Variant", "Other")), "default");
}

use bbtree::unsync::BBTreeMap;
