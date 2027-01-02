//! # Template::Tests::Registry::Render_Produces_Each_Card: Assert every registered name renders one card carrying the model name, URL and declared emoji.

/// Assert every registered name renders one card carrying the model's name,
/// URL and declared emoji.
#[test]
fn Render_Produces_Each_Card() {
	let Names = crate::Template::Registry::Names;

	assert!(!Names.is_empty(), "every Element exports a template");

	for Name in Names {
		let Emoji = crate::Template::Registry::Emoji(Name).unwrap_or("");

		let Model = ::TemplateCore::Model::TemplateCoreModelRow {
			Element: (*Name).to_string(),

			Emoji: Emoji.to_string(),

			Name: (*Name).to_string(),

			URL: format!(
				"{}/{Name}",
				crate::Template::Run::Repository::Const
			),
		};

		let Card = crate::Template::Registry::Render(Name, &Model)
			.expect("a registered Element renders its card");

		assert!(Card.contains(*Name), "the card names {Name}: {Card}");

		assert!(
			Card.contains(Model.URL.as_str()),
			"the card links {Name}: {Card}"
		);

		assert!(
			Card.contains(Emoji),
			"the card leads with the declared emoji of {Name}: {Card}"
		);
	}
}
