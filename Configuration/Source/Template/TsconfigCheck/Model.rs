//! # Template::TsconfigCheck::Model: the per-Element decisions substituted into the shared source

/// The per-Element decisions substituted into the shared source.
pub struct Struct {

	/// The `compilerOptions.rootDir` value.
	pub RootDir:&'static str,

	/// The `include` array values.
	pub Include:&'static [&'static str],

	/// Whether the declaration fields are present.
	pub Declaration:Option<bool>,

	/// Whether `emitDeclarationOnly` is present.
	pub EmitDeclarationOnly:Option<bool>,

	/// The optional `types` array.
	pub Types:Option<&'static [&'static str]>,

	/// The optional `typeRoots` array.
	pub TypeRoots:Option<&'static [&'static str]>,
}
