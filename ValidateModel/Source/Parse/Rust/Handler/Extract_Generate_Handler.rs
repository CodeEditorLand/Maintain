//! # ValidateModel::Parse::Rust::Handler::Extract_Generate_Handler: leaf

/// Extract the command list from Mountain's
/// `invoke_handler(generate_handler![…])`.
pub fn Fn(
	Source: &str,
) -> Result<Option<Generate_Handler>, String> {
	let File = syn::parse_file(Source)
		.map_err(|Error| format!("generate_handler source: {Error}"))?;

	let mut Visitor = Handler_Visitor { Entries: Vec::new(), Found: false };

	syn::visit::Visit::visit_file(&mut Visitor, &File);

	match Visitor.Found {
		true => {
			Ok(Some(Generate_Handler {
				Entries: Visitor.Entries,
				Start_Line: Source
					.find("generate_handler")
					.map(|Index| crate::Repository::Line_At(Source, Index))
					.unwrap_or(1),
			}))
		},

		false => Ok(None),
	}
}

use crate::Parse::Rust::Handler::Generate_Handler::Struct as Generate_Handler;
use crate::Parse::Rust::Handler::Handler_Visitor::Struct as Handler_Visitor;
