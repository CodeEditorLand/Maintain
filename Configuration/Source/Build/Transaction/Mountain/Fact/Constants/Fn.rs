//! # Build::Transaction::Mountain::Fact::Constants::Fn: Render the generated module from the fact file.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Fact::Constants::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Constants::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Constants::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst;
use crate::Build::Transaction::Mountain::Fact::Constants::EmitConstants::Fn as EmitConstants;
use crate::Build::Transaction::Mountain::Fact::Constants::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or
/// naming a selected symbol that the fact does not carry.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Parsed:Vec<Rest::Fact::Upstream::Constants::Row::Struct> =
		serde_json::from_str(&Text)
			.map_err(|Each| format!("{}: {Each}", At.display()))?;

	// Rest merges per-file scans in walk order; sort so a duplicated symbol
	// (e.g. FOLDER_SETTINGS_PATH in configuration.ts and preferences.ts)
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Name.cmp(&B.Name).then(A.Origin.cmp(&B.Origin)));

	let mut Out = Hosted::Text::Builder::Struct::New();

	Out.Line(
		"// Upstream constants derived by Maintain Build Mountain from \
		 Rest's",
	);

	Out.Line("// constants fact.");

	for (Symbol, Name) in Selected {
		let Row = Find(&Parsed, Symbol, At)?;

		Out.Line(&Hosted::Rust::Blank::Fn());

		Out.Line(&Hosted::Rust::Doc::Fn(&format!(
			"`{Symbol}` from `{}` ({}).",
			Row.Family, Row.Origin
		)));

		Out.Line(&format!(
			"pub const {Name}:&str = {};",
			Hosted::Rust::Quote::Fn(&Row.Value)
		));
	}

	let PathRow = Find(&Parsed, ManagedSettingsPathSymbol, At)?;

	let FileName =
		PathRow.Value.rsplit(['/', '\\']).next().unwrap_or(&PathRow.Value);

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::Doc::Fn(&format!(
		"Basename of `{ManagedSettingsPathSymbol}` ({}).",
		PathRow.Origin
	)));

	Out.Line(&format!(
		"pub const {ManagedSettingsFileNameConst}:&str = {};",
		Hosted::Rust::Quote::Fn(FileName)
	));

	Ok(Out.Finish())
}
