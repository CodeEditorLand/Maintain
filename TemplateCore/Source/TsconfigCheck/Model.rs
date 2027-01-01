//! # Template::TsconfigCheck::Model: the per-Element decisions substituted into the shared source

/// The per-Element decisions substituted into the shared source.
#[derive(Clone)]
pub struct TsconfigCheckModelRow {
	/// The `compilerOptions.rootDir` value.
	pub RootDir: &'static str,

	/// The `include` array values.
	pub Include: &'static [&'static str],

	/// Whether the declaration fields are present.
	pub Declaration: Option<bool>,

	/// Whether `emitDeclarationOnly` is present.
	pub EmitDeclarationOnly: Option<bool>,

	/// The optional `types` array.
	pub Types: Option<&'static [&'static str]>,

	/// The optional `typeRoots` array.
	pub TypeRoots: Option<&'static [&'static str]>,
}

/// Validates one TsconfigCheckModelRow row: RootDir is required.
pub fn Validate_TsconfigCheckModelRow(
	Body: &TsconfigCheckModelRow,
) -> Result<(), String> {
	if Body.RootDir.trim().is_empty() {
		return Err(String::from(
			"TemplateCoreTsconfigCheckModelRow: RootDir is required",
		));
	}

	Ok(())
}

// Canonical TemplateCoreTsconfigCheckModelRow Container kind (`Body =
// TsconfigCheckModelRow`).
Carrier::Define_Container_Kind!(
	TsconfigCheckModelRowKind,
	"TemplateCoreTsconfigCheckModelRow",
	TsconfigCheckModelRow,
	Columns = [
		"RootDir",
		"Include",
		"Declaration",
		"EmitDeclarationOnly",
		"Types",
		"TypeRoots"
	],
	Validate = Validate_TsconfigCheckModelRow
);

/// Canonical Container row for one TsconfigCheckModelRow.
pub type TsconfigCheckModelRowContainer =
	Carrier::Row<TsconfigCheckModelRowKind>;

impl TsconfigCheckModelRow {
	/// Wraps this TsconfigCheckModelRow row as one canonical Container row.
	pub fn As_Container(&self) -> TsconfigCheckModelRowContainer {
		TsconfigCheckModelRowContainer::From_Body(
			format!("TemplateCoreTsconfigCheckModelRow:{}", self.RootDir),
			self.clone(),
		)
	}
}
