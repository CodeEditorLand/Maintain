//! # Template::Tests::Registry::Render_Refuses_An_Unknown_Name: Assert an unregistered Element name is refused instead of rendering an invented card.

/// Assert an unknown Element name is refused instead of rendering an invented
/// card.
#[test]
fn Render_Refuses_An_Unknown_Name() {
	let Model = ::TemplateCore::Model::TemplateCoreModelRow {
		Element: String::from("NoSuchElement"),

		Emoji: String::new(),

		Name: String::from("NoSuchElement"),

		URL: String::from("https://example.invalid/NoSuchElement"),
	};

	let Error = crate::Template::Registry::Render("NoSuchElement", &Model)
		.expect_err("an Element with no exported template is refused");

	assert!(
		Error.contains("no Element exports a template"),
		"the refusal names the missing template: {Error}"
	);
}
