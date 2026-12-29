//! # Test::Boundary::Boundary::Element_Declaration_Accepts_Canonical_Plane_Owner_Forms: Canonical linked-owner and plane-owner README declarations are accepted while an undeclared README is refused.

/// Canonical linked-owner and plane-owner README declarations are accepted
/// while an undeclared README is refused.
#[test]
fn Fn() {
	let Root = crate::Support::Temp_Root::Fn("declaration");

	for (Name, Declaration) in [
		(
			"Air",
			"**Plane / Owner** - Product plane, owner [`Air`][Air].\n",
		),
		(
			"Wind",
			"**Plane: Product** \\ **Owner:** [`Wind`][Wind].\n",
		),
		(
			"Maintain",
			"**Plane / Owner** - [Maintain][Maintain] is the **Maintenance** plane, owner [`Maintain`][Maintain].\n",
		),
	] {
		let Element = crate::Support::Write_Element::Fn(&Root, Name);

		std::fs::write(
			Element.join("README.md"),
			format!("# {Name}\n\n{Declaration}"),
		)
		.expect("write README");
	}

	let Undeclared = crate::Support::Write_Element::Fn(&Root, "Broken");

	std::fs::write(Undeclared.join("README.md"), "# Broken\n")
		.expect("write undeclared README");

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	for Name in ["Air", "Wind", "Maintain"] {
		let Each = Summaries
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("missing Element {Name}"));

		assert!(Each.Declared, "{Name} declaration must be accepted");
	}

	let Broken = Summaries
		.iter()
		.find(|Each| Each.Name == "Broken")
		.expect("Broken audited");

	assert!(!Broken.Declared, "missing declaration must be refused");

	assert!(!Broken.Passed(), "{}", Broken.Detail());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
