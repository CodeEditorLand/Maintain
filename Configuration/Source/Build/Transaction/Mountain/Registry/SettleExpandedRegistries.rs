//! # Build::Transaction::Mountain::Registry::SettleExpandedRegistries: Write every expanded-only table into `Generated()` in one pass.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as SettleExpandedRegistries;
use crate::Build::Transaction::Mountain::Registry::EmitRouteRegistration::Fn as EmitRouteRegistration;
use crate::Build::Transaction::Mountain::Registry::SettleRegistries::Fn as SettleRegistries;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Write every expanded-only table into `Generated()` in one pass.
///
/// # Errors
///
/// Returns an error when the store cannot be read or a table cannot be
/// written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	if !crate::Build::Contract::Fact::Legacy::Fn() || !Knowledge.is_file() {
		println!(
			"note: registry store absent or legacy disabled ({}); keeping \
			 existing Generated tables",
			Knowledge.display()
		);

		return Ok(());
	}

	let Dir = Generated();

	let Count = Constructive::Emit::Settle::Settle_Expanded_Registries::Fn(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Expanded registries written: {Count}");

	Ok(())
}
