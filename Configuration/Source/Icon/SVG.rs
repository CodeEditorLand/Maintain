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

	let mut Out = String::new();

	Render_Node(Root, Variant, &mut Out)?;

	Ok(Out)
}

fn Render_Node(
	Node:roxmltree::Node<'_, '_>,

	Variant:crate::Icon::Variant::Enum,

	Out:&mut String,
) -> Result<(), String> {
	if let Some(When) = Node.attribute("data-icon-when") {
		if !When_Matches(When, Variant) {
			return Ok(());
		}
	}

	match Node.node_type() {
		roxmltree::NodeType::Element => {
			Out.push('<');

			Out.push_str(Node.tag_name().name());

			let Role = Node.attribute("data-icon-role");

			let Accent = Role == Some("accent");

			let Accent_Stroke = Role == Some("accent-stroke");

			let Mark = Role == Some("mark");

			let mut Has_Fill = false;

			let mut Has_Opacity = false;

			let mut Has_Stroke = false;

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

				Out.push(' ');

				Out.push_str(Name);

				Out.push_str("=\"");

				Out.push_str(&Escape_Attribute(&Value));

				Out.push('"');
			}

			if Accent && !Has_Fill {
				Out.push_str(" fill=\"");

				Out.push_str(Variant.Accent());

				Out.push('"');
			}

			if Accent_Stroke && !Has_Stroke {
				Out.push_str(" stroke=\"");

				Out.push_str(Variant.Accent());

				Out.push('"');
			}

			if Mark && !Has_Fill {
				Out.push_str(" fill=\"");

				Out.push_str(Variant.Mark_Fill());

				Out.push('"');
			}

			if Mark && !Has_Opacity {
				Out.push_str(" fill-opacity=\"");

				Out.push_str(Variant.Mark_Opacity());

				Out.push('"');
			}

			if Node.children().next().is_none() {
				Out.push_str("/>");
			} else {
				Out.push('>');

				for Child in Node.children() {
					Render_Node(Child, Variant, Out)?;
				}

				Out.push_str("</");

				Out.push_str(Node.tag_name().name());

				Out.push('>');
			}
		},

		roxmltree::NodeType::Text => {
			Out.push_str(&Escape_Text(Node.text().unwrap_or("")));
		},

		roxmltree::NodeType::Comment => {
			Out.push_str("<!--");

			Out.push_str(Node.text().unwrap_or(""));

			Out.push_str("-->");
		},

		_ => {},
	}

	Ok(())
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

fn Escape_Text(Value:&str) -> String {
	Value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn Escape_Attribute(Value:&str) -> String {
	Value
		.replace('&', "&amp;")
		.replace('"', "&quot;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
}
