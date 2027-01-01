//! # Test::Boundary::Boundary::Element_Boundary_Allows_Product_Keys_Modules_And_Refuses_Research_Keys_JSON: Element audit allows product Keys.rs modules, policy names and allowlisted shared token exceptions while refusing research Keys.json.

/// Element audit allows product `Keys.rs` modules, `*Policy.json` names and
/// the shared `TokenAllowed` exception for Rest's schema writer, while research
/// `Keys.json` references and files stay refused.
#[test]
fn Element_Boundary_Allows_Product_Keys_Modules_And_Refuses_Research_Keys_JSON() {

	let Root = crate::Support::Temp_Root::Fn("product-keys");

	let Air = crate::Support::Write_Element::Fn(&Root, "Air");

	for Relative in [
		"Configuration/Source/Key",

		"Configuration/Source/Schema/Operation",

		"Configuration/Generated",
	] {
		std::fs::create_dir_all(Air.join(Relative))
			.expect("create Element source");
	}

	std::fs::write(
		Air.join("Configuration/Source/Key/Keys.rs"),

		"pub const Policy:&str = \"FeaturePolicy.json\";\n",
	)
	.expect("write product Keys.rs");

	std::fs::write(
		Air.join("Configuration/Source/Key/Lookup.rs"),

		"#[path = \"Keys.rs\"]\npub mod Keys;\n",
	)
	.expect("write Lookup.rs");

	std::fs::write(
		Air.join("Configuration/Source/Schema/Operation/Fn_With_Model.rs"),

		"pub fn Fn() { let _ = \"Schema.json\"; }\n",
	)
	.expect("write allowlisted schema writer");

	std::fs::write(
		Air.join("Configuration/Source/ResearchRef.rs"),

		"pub const Ref:&str = \"Keys.json\";\n",
	)
	.expect("write research reference");

	std::fs::write(Air.join("Configuration/Generated/Keys.json"), "[]\n")
		.expect("write research file");

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert_eq!(Summaries.len(), 1);

	let Summary = &Summaries[0];

	assert_eq!(
		Summary.Forbidden_Files.len(),

		1,

		"{:?}",

		Summary.Forbidden_Files
	);

	assert!(
		Summary.Forbidden_Files[0]
			.replace('\\', "/")
			.ends_with("Configuration/Generated/Keys.json"),

		"{:?}",

		Summary.Forbidden_Files
	);

	assert_eq!(Summary.Forbidden_Refs.len(), 1, "{:?}", Summary.Forbidden_Refs);

	assert!(
		Summary.Forbidden_Refs[0]
			.replace('\\', "/")
			.contains("ResearchRef.rs:1: Keys.json"),

		"{:?}",

		Summary.Forbidden_Refs
	);

	assert!(Summary.Forbidden_Deps.is_empty(), "{:?}", Summary.Forbidden_Deps);

	assert!(
		Summary.Forbidden_Packages.is_empty(),

		"{:?}",

		Summary.Forbidden_Packages
	);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	let Error = Boundary::Check::Check_Elements::Fn(&Root)
		.expect_err("gate must refuse");

	assert!(Error.contains("Element boundary failure"), "{Error}");

	let _ = std::fs::remove_dir_all(&Root);
}

use ::Boundary;
