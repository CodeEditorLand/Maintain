//! # Template::Tests::Run::Constants_Name_The_Index_And_Repositories: Assert the index file and repository URL constants name the generated layout.

/// Assert the index file and repository URL constants name the generated
/// layout.
#[test]
fn Constants_Name_The_Index_And_Repositories() {
	assert_eq!(
		crate::Template::Run::IndexFile::Const,
		"Element/README.md",
		"the index file is the Element README"
	);

	assert_eq!(
		crate::Template::Run::Repository::Const,
		"https://github.com/CodeEditorLand",
		"every Element link uses the CodeEditorLand repository prefix"
	);

	assert_eq!(
		crate::Template::Run::Repository::Editor,
		"https://github.com/DependencyCodeEditorLand/Editor",
		"every Editor link uses the upstream Editor repository"
	);
}
