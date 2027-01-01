//! # Test::DispatchRoutes::Support::VocabularyConstant: The constant name when `Node` is `Store::Foundation::Vocabulary::IPC::<Name>`.

/// The constant name when `Node` is
/// `Store::Foundation::Vocabulary::IPC::<Name>`.
pub(crate) fn Fn(Node: &Path) -> Option<String> {
	let Segments: Vec<String> =
		Node.segments.iter().map(|Each| Each.ident.to_string()).collect();

	if Segments.len() < 5 {
		return None;
	}

	if Segments[0] != "Store"
		|| Segments[1] != "Foundation"
		|| Segments[2] != "Vocabulary"
		|| Segments[3] != "IPC"
	{
		return None;
	}

	Some(Segments[4..].join("::"))
}

use syn::Path;
