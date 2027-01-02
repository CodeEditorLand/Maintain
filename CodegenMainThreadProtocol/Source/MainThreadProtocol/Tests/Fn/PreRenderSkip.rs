//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Fn::PreRenderSkip: the pre-render skip wraps only the TypeScript render; rows derive before the probe and publish after a hit or miss

/// The pre-render skip wraps only the TypeScript render; rows derive before the
/// probe and publish after a hit or miss
#[test]
fn Pre_Render_Skip_Wraps_Only_The_TypeScript_Render() {
	let Fn_Source = include_str!("../../Fn.rs");

	let Rows_Source = include_str!("../../Derive/Rows.rs");

	let Output_Source = include_str!("../../Derive/Output.rs");

	let Render_Source = include_str!("../../Render/TypeScript.rs");

	let Renderer_Source = include_str!("../../Constants/Renderer.rs");

	assert!(Output_Source.contains(concat!("pub struct ", "Struct {")));

	assert!(Rows_Source.contains(concat!("pub fn ", "Fn(")));

	assert!(
		Render_Source
			.contains(concat!("pub fn Fn(Derived: &Derived) -> ", "String {"))
	);

	assert!(Fn_Source.contains(concat!(
		"Derived_Rows(LandRoot, &Facts, ",
		"&Policy::Authored, &Source_Digest)"
	)));

	assert!(Fn_Source.contains(concat!(
		"::Generator::Codegen::Engine::Emit::",
		"Skip::Fn("
	)));

	assert!(Renderer_Source.contains(concat!(
		"\"Codegen::Generator::MainThreadProtocol::",
		"Render/2\""
	)));

	assert!(Fn_Source.contains(concat!(
		"Producer,",
		"\n\t\tRenderer,",
		"\n\t\t&Source_Digest,",
		"\n\t\tDryRun,",
		"\n\t\t|| Ok(Render(&Derived).into_bytes()),"
	)));

	assert!(Fn_Source.contains(concat!(
		"if !DryRun {",
		"\n\t\tPublish(&Store_Path, &Derived.Store_Rows)"
	)));

	let Derive = Fn_Source
		.find(concat!(
			"Derived_Rows(LandRoot, &Facts, ",
			"&Policy::Authored, &Source_Digest)"
		))
		.expect("derived rows step");

	let Skip = Fn_Source
		.find(concat!("Emit::", "Skip::Fn("))
		.expect("pre-render probe");

	let Render = Fn_Source
		.find(concat!("|| Ok(Render(", "&Derived).into_bytes())"))
		.expect("render closure");

	let Publish = Fn_Source
		.find(concat!("Publish(&Store_Path, ", "&Derived.Store_Rows)"))
		.expect("row publish");

	assert!(Derive < Skip, "rows derive before the pre-render probe");

	assert!(Skip < Render, "the pre-render probe wraps the text render");

	assert!(
		Render < Publish,
		"real runs publish derived rows after a hit or miss"
	);
}
