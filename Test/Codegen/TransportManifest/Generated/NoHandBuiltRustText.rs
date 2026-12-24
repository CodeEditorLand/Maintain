//! # Test::Codegen::TransportManifest::Generated::NoHandBuiltRustText: The Rust transport renderer builds tokens, not text.

/// The Rust transport renderer builds `quote!` tokens, not hand-spliced text.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn();

	for Name in [
		"RenderRust.rs",
		"Entry.rs",
		"Channel.rs",
		"Classified.rs",
		"Wires.rs",
		"Names.rs",
	] {
		let Source = Root
			.join("Element/Maintain/Configuration/Source/Codegen/Output/Transport/Rust")
			.join(Name);

		let Text = std::fs::read_to_string(&Source)
			.unwrap_or_else(|Cause| panic!("{}: {Cause}", Source.display()));

		for Pattern in [".push_str(", "Hosted::Rust::"] {
			assert!(
				!Text.contains(Pattern),
				"Transport/Rust/{Name} still contains `{Pattern}`"
			);
		}

		assert!(
			Text.contains("quote!"),
			"Transport/Rust/{Name} does not build `quote!` tokens"
		);
	}

	let Renderer = std::fs::read_to_string(
		Root.join(
			"Element/Maintain/Configuration/Source/Codegen/Output/Transport/Rust/RenderRust.rs",
		),
	)
	.expect("RenderRust.rs");

	assert!(
		Renderer.contains("Hosted::Code::Pretty::Fn"),
		"RenderRust.rs does not format through Hosted::Code::Pretty"
	);
}
