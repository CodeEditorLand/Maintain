//! # Test::DispatchRoutes::Support::VocabularyConstant: The module-path key when `Node` is `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const`.

/// The module-path key when `Node` is
/// `Store::Foundation::Vocabulary::IPC::<Category>::<Name>::Const`.
pub(crate) fn Fn(Node: &Path) -> Option<String> {
	let Segments: Vec<String> =
		Node.segments.iter().map(|Each| Each.ident.to_string()).collect();

	if Segments.len() < 6 {
		return None;
	}

	if Segments[0] != "Store"
		|| Segments[1] != "Foundation"
		|| Segments[2] != "Vocabulary"
		|| Segments[3] != "IPC"
	{
		return None;
	}

	let Tail = &Segments[4..];

	if Tail.last().map(String::as_str) != Some("Const") {
		return None;
	}

	Some(format!("IPC::{}", Tail[..Tail.len() - 1].join("::")))
}

use syn::Path;
