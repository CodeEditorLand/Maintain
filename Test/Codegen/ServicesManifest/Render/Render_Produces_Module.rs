//! # Test::Codegen::ServicesManifest::Render::Render_Produces_Module: The OXC TypeScript renderer produces the service-bag declarations.

/// The OXC TypeScript renderer produces the service-bag declarations.
#[test]
fn Fn() {
	let (_Root, Manifest) = crate::Support::Load::Fn();

	let Rendered = Services::Render::Fn(&Manifest).expect("services render");

	assert!(
		Rendered.contains("interface CelServicesProbe"),
		"the bag interface is rendered"
	);

	assert!(
		Rendered.contains(
			"declare var __CEL_SERVICES__: CelServicesProbe | undefined;"
		),
		"the global declare var is rendered"
	);
}

use std::collections::BTreeSet;

use ::Codegen::Generator::Services;
use ::Runtime::Root;
use LibraryMaintain::{Gate};
