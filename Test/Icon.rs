//! # LibraryMaintain::Test::Icon: the one-SVG variant pipeline

use std::path::Path;

use LibraryMaintain::Icon::{Raster, Set, Svg, Variant};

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

	assert_eq!(rust, Variant::Enum::RustOnly);

	assert_eq!(node, Variant::Enum::NodeFirst);

	assert_eq!(
		Variant::Enum::Of_Flavors(&[String::from("Full")]),
		Variant::Enum::Full
	);

	assert_eq!(
		Variant::Enum::Of_Flavors(&[
			String::from("Full"),
			String::from("Bundled"),
		]),
		Variant::Enum::Bundled
	);

	assert_ne!(rust, node);
}

#[test]
fn one_svg_renders_the_variant_accent() {
	let text = std::fs::read_to_string(source()).expect("app icon source");

	let rust = Svg::Render(&text, Variant::Enum::RustOnly).expect("rust SVG");

	assert!(rust.contains("#CE422B"));

	assert!(
		Svg::Render(&text, Variant::Enum::NodeFirst)
			.expect("node SVG")
			.contains("#68A063")
	);

	assert!(!rust.contains("data-icon-role"));

	assert!(Raster::Tree(&rust).is_ok());
}

#[test]
fn generation_is_deterministic_and_variant_specific() {
	let rust = std::env::temp_dir()
		.join(format!("land-icon-rust-{}", std::process::id()));

	let node = std::env::temp_dir()
		.join(format!("land-icon-node-{}", std::process::id()));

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

	assert_eq!(first.Set.Tray, "Target/Icon/rustonly/icon.png");

	for name in &first.Set.Files {
		assert!(rust.join(name).is_file(), "missing generated file {name}");
	}

	assert!(
		Set::Generate(
			&source(),
			Variant::Enum::RustOnly,
			&rust,
			"Target/Icon/rustonly",
			Set::Mode::Write,
		)
		.expect("repeat set")
		.Changed
		.is_empty()
	);

	assert!(
		Set::Generate(
			&source(),
			Variant::Enum::RustOnly,
			&rust,
			"Target/Icon/rustonly",
			Set::Mode::Check,
		)
		.expect("check set")
		.Changed
		.is_empty()
	);

	let _ = Set::Generate(
		&source(),
		Variant::Enum::NodeFirst,
		&node,
		"Target/Icon/nodefirst",
		Set::Mode::Write,
	)
	.expect("node set");

	assert_ne!(
		std::fs::read(rust.join("icon.png")).expect("rust PNG"),
		std::fs::read(node.join("icon.png")).expect("node PNG")
	);

	let _ = std::fs::remove_dir_all(&rust);

	let _ = std::fs::remove_dir_all(&node);
}
