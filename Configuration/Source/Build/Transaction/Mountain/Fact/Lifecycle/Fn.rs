//! # Build::Transaction::Mountain::Fact::Lifecycle::Fn: Render the generated module from the fact file.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or
/// naming a selected symbol that the fact does not carry or a value that does
/// not fit `u8`.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let Parsed:Vec<Common::LifecyclePhase::Row::Row> =
		serde_json::from_str(&Text)
			.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Out = Hosted::Text::Builder::Struct::New();

	Out.Line(
		"// Upstream lifecycle phases derived by Maintain Build Mountain from \
		 Rest's",
	);

	Out.Line("// lifecyclePhase fact.");

	for Name in Selected {
		let Row = Find(&Parsed, Name, At)?;

		let Value = u8::try_from(Row.Value).map_err(|_| {
			format!(
				"{}: {Name} value {} does not fit u8",
				At.display(),
				Row.Value
			)
		})?;

		Out.Line(&Hosted::Rust::Blank::Fn());

		Out.Line(&Hosted::Rust::Doc::Fn(&format!(
			"`{Name}` from `{}`.",
			Row.Origin
		)));

		Out.Line(&format!("pub const {Name}:u8 = {Value};"));
	}

	Ok(Out.Finish())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Fact::Lifecycle::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::EmitLifecycle::Fn as EmitLifecycle;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
