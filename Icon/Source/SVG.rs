//! # Icon::SVG: render one SVG variant from the Land-local source

/// The role fills and opacities one render writes into the template.
#[derive(Debug, Clone)]
pub struct Recipe {
	pub Accent: String,

	pub Accent_Opacity: Option<String>,

	pub Mark_Fill: String,

	pub Mark_Opacity: String,
}

impl Recipe {
	/// The default recipe: the variant's accent, mark fill and mark opacity.
	pub fn Of_Variant(Variant: crate::Variant::IconVariant) -> Self {
		Self {
			Accent: Variant.Accent().to_string(),

			Accent_Opacity: None,

			Mark_Fill: Variant.Mark_Fill().to_string(),

			Mark_Opacity: Variant.Mark_Opacity().to_string(),
		}
	}
}

/// Render the selected variant from its Land-local SVG source.
///
/// `data-icon-role="accent"` elements receive the variant's accent. An
/// element carrying `data-icon-role="mark"` receives the variant's mark fill
/// and fill-opacity. An element carrying `data-icon-role="accent-stroke"`
/// receives the variant's accent on its `stroke`. An
/// element carrying `data-icon-when="Bundled"` is kept only when the variant
/// matches; comma-separated values are ORed and a leading `!` negates.
pub fn Render(
	Source: &str,

	Variant: crate::Variant::IconVariant,
) -> Result<String, String> {
	Render_With(Source, Variant, &Recipe::Of_Variant(Variant))
}

/// Render the source with an explicit role recipe and restore the SVG
/// namespace the XML parser strips from the attribute list.
pub fn Render_With(
	Source: &str,

	Variant: crate::Variant::IconVariant,

	Recipe: &Recipe,
) -> Result<String, String> {
	let Document =
		M!((roxmltree::Document::parse(Source)) |> Context("icon SVG"))?;

	let Root = Document.root_element();

	if Root.tag_name().name() != "svg" {
		return Err(String::from("icon SVG: root element must be <svg>"));
	}

	let Rendered = Render_Node(Root, Variant, Recipe)?;

	// roxmltree reports `xmlns` as a namespace declaration rather than an
	// attribute, so the rendered root would otherwise be in no namespace. A
	// standalone `.svg` served as `image/svg+xml` (and loaded through CSS
	// `background-image` or `<img>`) is then rejected by the browser as an
	// image; the titlebar icon silently disappears. Put the default namespace
	// back on the root so the file is a real SVG document.
	Ok(match Rendered.strip_prefix("<svg") {
		Some(Rest)
			if !Rest.starts_with(" xmlns=\"http://www.w3.org/2000/svg\"") =>
		{
			format!("<svg xmlns=\"http://www.w3.org/2000/svg\"{Rest}")
		},

		_ => Rendered,
	})
}

fn Render_Node(
	Node: roxmltree::Node<'_, '_>,

	Variant: crate::Variant::IconVariant,

	Recipe: &Recipe,
) -> Result<String, String> {
	if let Some(When) = Node.attribute("data-icon-when") {
		if !When_Matches(When, Variant) {
			return Ok(String::new());
		}
	}

	match Node.node_type() {
		roxmltree::NodeType::Element => {
			let Role = Node.attribute("data-icon-role");

			let Accent = Role == Some("accent");

			let Accent_Stroke = Role == Some("accent-stroke");

			let Mark = Role == Some("mark");

			let mut Has_Fill = false;

			let mut Has_Opacity = false;

			let mut Has_Stroke = false;

			let mut Attributes: Vec<Hosted::HTML::Elements::Attribute::HTMLAttribute> =
				Vec::new();

			for Attribute in Node.attributes() {
				let Name = Attribute.name();

				if Name == "data-icon-role" || Name == "data-icon-when" {
					continue;
				}

				let mut Value = Attribute.value().to_string();

				if Accent && Name == "fill" {
					Value = Recipe.Accent.clone();

					Has_Fill = true;
				} else if Accent && Name == "fill-opacity" {
					if let Some(Opacity) = &Recipe.Accent_Opacity {
						Value = Opacity.clone();

						Has_Opacity = true;
					}
				} else if Accent_Stroke && Name == "stroke" {
					Value = Recipe.Accent.clone();

					Has_Stroke = true;
				} else if Mark && Name == "fill" {
					Value = Recipe.Mark_Fill.clone();

					Has_Fill = true;
				} else if Mark && Name == "fill-opacity" {
					Value = Recipe.Mark_Opacity.clone();

					Has_Opacity = true;
				}

				Attributes.push(Hosted::HTML::Elements::Attr::Fn(Name, &Value));
			}

			if Accent && !Has_Fill {
				Attributes.push(Hosted::HTML::Elements::Attr::Fn("fill", &Recipe.Accent));
			}

			if Accent && !Has_Opacity {
				if let Some(Opacity) = &Recipe.Accent_Opacity {
					Attributes
						.push(Hosted::HTML::Elements::Attr::Fn("fill-opacity", Opacity));
				}
			}

			if Accent_Stroke && !Has_Stroke {
				Attributes
					.push(Hosted::HTML::Elements::Attr::Fn("stroke", &Recipe.Accent));
			}

			if Mark && !Has_Fill {
				Attributes
					.push(Hosted::HTML::Elements::Attr::Fn("fill", &Recipe.Mark_Fill));
			}

			if Mark && !Has_Opacity {
				Attributes.push(Hosted::HTML::Elements::Attr::Fn(
					"fill-opacity",
					&Recipe.Mark_Opacity,
				));
			}

			let mut Children: Vec<String> = Vec::new();

			for Child in Node.children() {
				Children.push(Render_Node(Child, Variant, Recipe)?);
			}

			Ok(Hosted::HTML::Elements::Tag::Fn(
				Node.tag_name().name(),
				&Attributes,
				&Hosted::HTML::Elements::Fragment::Fn(&Children),
			))
		},

		roxmltree::NodeType::Text => {
			Ok(Hosted::HTML::Elements::Text::Fn(Node.text().unwrap_or("")))
		},

		roxmltree::NodeType::Comment => {
			let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

			Out.Text("<!--").Text(Node.text().unwrap_or("")).Text("-->");

			Ok(Out.Finish())
		},

		_ => Ok(String::new()),
	}
}

fn When_Matches(When: &str, Variant: crate::Variant::IconVariant) -> bool {
	for Part in When.split(',') {
		let Part = Part.trim();

		if Part == "*" {
			return true;
		}

		if let Some(Negated) = Part.strip_prefix('!') {
			if Negated.eq_ignore_ascii_case(Variant.Key()) {
				return false;
			}

			continue;
		}

		if Part.eq_ignore_ascii_case(Variant.Key()) {
			return true;
		}
	}

	false
}

/// Validates one Recipe row: Accent is required.
pub fn Validate_Recipe(Body: &Recipe) -> Result<(), String> {
	if Body.Accent.trim().is_empty() {
		return Err(String::from("IconRecipe: Accent is required"));
	}

	Ok(())
}

// Canonical IconRecipe Container kind (`Body = Recipe`).
Carrier::Define_Container_Kind!(
	RecipeKind,
	"IconRecipe",
	Recipe,
	Columns = ["Accent", "Accent_Opacity", "Mark_Fill", "Mark_Opacity"],
	Validate = Validate_Recipe
);

/// Canonical Container row for one Recipe.
pub type RecipeContainer = Carrier::Row<RecipeKind>;

impl Recipe {
	/// Wraps this Recipe row as one canonical Container row.
	pub fn As_Container(&self) -> RecipeContainer {
		RecipeContainer::From_Body(
			format!("IconRecipe:{}", self.Accent),
			self.clone(),
		)
	}
}
