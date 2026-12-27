//! # Icon::SVG: render one SVG variant from the Land-local source

/// Render the selected variant from its Land-local SVG source.
///
/// `data-icon-role="accent"` elements receive the variant's accent. An
/// element carrying `data-icon-role="mark"` receives the variant's mark fill
/// and fill-opacity. An element carrying `data-icon-role="accent-stroke"`
/// receives the variant's accent on its `stroke`. An
/// element carrying `data-icon-when="Bundled"` is kept only when the variant
/// matches; comma-separated values are ORed and a leading `!` negates.
pub fn Render(
	Source:&str,

	Variant:crate::Icon::Variant::Enum,
) -> Result<String, String> {
	let Document = roxmltree::Document::parse(Source)
		.map_err(|Cause| format!("icon SVG: {Cause}"))?;

	let Root = Document.root_element();

	if Root.tag_name().name() != "svg" {
		return Err(String::from("icon SVG: root element must be <svg>"));
	}

	Render_Node(Root, Variant)
}

fn Render_Node(
	Node:roxmltree::Node<'_, '_>,

	Variant:crate::Icon::Variant::Enum,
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

			let mut Attributes:Vec<Hosted::HTML::Attribute::Struct> =
				Vec::new();

			for Attribute in Node.attributes() {
				let Name = Attribute.name();

				if Name == "data-icon-role" || Name == "data-icon-when" {
					continue;
				}

				let mut Value = Attribute.value().to_string();

				if Accent && Name == "fill" {
					Value = Variant.Accent().to_string();

					Has_Fill = true;
				} else if Accent_Stroke && Name == "stroke" {
					Value = Variant.Accent().to_string();

					Has_Stroke = true;
				} else if Mark && Name == "fill" {
					Value = Variant.Mark_Fill().to_string();

					Has_Fill = true;
				} else if Mark && Name == "fill-opacity" {
					Value = Variant.Mark_Opacity().to_string();

					Has_Opacity = true;
				}

				Attributes.push(Hosted::HTML::Attr::Fn(Name, &Value));
			}

			if Accent && !Has_Fill {
				Attributes
					.push(Hosted::HTML::Attr::Fn("fill", Variant.Accent()));
			}

			if Accent_Stroke && !Has_Stroke {
				Attributes
					.push(Hosted::HTML::Attr::Fn("stroke", Variant.Accent()));
			}

			if Mark && !Has_Fill {
				Attributes
					.push(Hosted::HTML::Attr::Fn("fill", Variant.Mark_Fill()));
			}

			if Mark && !Has_Opacity {
				Attributes.push(Hosted::HTML::Attr::Fn(
					"fill-opacity",
					Variant.Mark_Opacity(),
				));
			}

			let mut Children:Vec<String> = Vec::new();

			for Child in Node.children() {
				Children.push(Render_Node(Child, Variant)?);
			}

			Ok(Hosted::HTML::Tag::Fn(
				Node.tag_name().name(),
				&Attributes,
				&Hosted::HTML::Fragment::Fn(&Children),
			))
		},

		roxmltree::NodeType::Text => {
			Ok(Hosted::HTML::Text::Fn(Node.text().unwrap_or("")))
		},

		roxmltree::NodeType::Comment => {
			let mut Out = Hosted::Text::Builder::Struct::New();

			Out.Text("<!--").Text(Node.text().unwrap_or("")).Text("-->");

			Ok(Out.Finish())
		},

		_ => Ok(String::new()),
	}
}

fn When_Matches(When:&str, Variant:crate::Icon::Variant::Enum) -> bool {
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
