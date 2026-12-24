//! # LibraryMaintain::Test::Icon: the one-SVG variant pipeline

use std::path::Path;

use LibraryMaintain::Icon::{
	Raster, Set, Svg, Variant,
};

fn source() -> std::path::PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("Mountain")
		.join("app-icon.svg")
}

#[test]
fn flavours_select_distinct_icon_variants() {
	let rust = Variant::Enum::Of_Flavors(&[String::from("RustOnly")]);

	let node = Variant::Enum::Of_Flavors(&[String::from("NodeFirst")]);

	let full = Variant::Enum::Of_Flavors(&[String::from("Full")]);

	let bundled = Variant::Enum::Of_Flavors(&[
		String::from("Full"),
		String::from("Bundled"),
	]);

	assert_eq!(rust, Variant::Enum::RustOnly);

	assert_eq!(node, Variant::Enum::NodeFirst);

	assert_eq!(full, Variant::Enum::Full);

	assert_eq!(bundled, Variant::Enum::Bundled);

	assert_ne!(rust, node);
}

#[test]
fn one_svg_renders_the_variant_accent() {
	let text = std::fs::read_to_string(source()).expect("app icon source");

	let rust = Svg::Render(&text, Variant::Enum::RustOnly).expect("rust SVG");

	let node = Svg::Render(&text, Variant::Enum::NodeFirst).expect("node SVG");

	assert!(rust.contains("#CE422B"));

	assert!(node.contains("#68A063"));

	assert!(!rust.contains("data-icon-role"));

	assert!(Raster::Tree(&rust).is_ok());
}

#[test]
fn generation_is_deterministic_and_variant_specific() {
	let rust = std::env::temp_dir().join(format!(
		"land-icon-rust-{}",
		std::process::id()
	));

	let node = std::env::temp_dir().join(format!(
		"land-icon-node-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&rust);

	let _ = std::fs::remove_dir_all(&node);

	let first = Set::Generate(
		&source(),
		Variant::Enum::RustOnly,
		&rust,
		"Target/Icon/rustonly",
		Set::Mode::Write,
	)
	.expect("rust set");

	assert!(
		first
			.Set
			.Bundle
			.contains(&String::from("Target/Icon/rustonly/32x32.png"))
	);

	assert_eq!(
		first.Set.Tray,
		"Target/Icon/rustonly/icon.png"
	);

	for name in &first.Set.Files {
		assert!(
			rust.join(name).is_file(),
			"missing generated file {name}"
		);
	}

	let repeat = Set::Generate(
		&source(),
		Variant::Enum::RustOnly,
		&rust,
		"Target/Icon/rustonly",
		Set::Mode::Write,
	)
	.expect("repeat set");

	assert!(repeat.Changed.is_empty());

	let check = Set::Generate(
		&source(),
		Variant::Enum::RustOnly,
		&rust,
		"Target/Icon/rustonly",
		Set::Mode::Check,
	)
	.expect("check set");

	assert!(check.Changed.is_empty());

	let _ = Set::Generate(
		&source(),
		Variant::Enum::NodeFirst,
		&node,
		"Target/Icon/nodefirst",
		Set::Mode::Write,
	)
	.expect("node set");

	let rust_png = std::fs::read(rust.join("icon.png")).expect("rust PNG");

	let node_png = std::fs::read(node.join("icon.png")).expect("node PNG");

	assert_ne!(rust_png, node_png);

	let _ = std::fs::remove_dir_all(&rust);

	let _ = std::fs::remove_dir_all(&node);
}
