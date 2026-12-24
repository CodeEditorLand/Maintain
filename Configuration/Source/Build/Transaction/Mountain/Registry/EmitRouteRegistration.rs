//! # Build::Transaction::Mountain::Registry::EmitRouteRegistration: Emit the route registration into `Generated()`.

/// Emit the route registration into `Generated()`.
///
/// # Errors
///
/// Returns an error when the store cannot be read or the table cannot be
/// written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	if !crate::Build::Contract::Fact::Legacy::Fn()
		|| !std::path::Path::new("../../Target/Knowledge.redb").is_file()
	{
		println!(
			"note: registry store absent or legacy disabled; keeping existing \
			 Generated routes"
		);

		return Ok(());
	}

	Constructive::Emit::Cfg::Emit_Route_Registration::Fn(
		Directives,
		std::path::Path::new("../../Target/Knowledge.redb"),
		Some(&Generated()),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as EmitRouteRegistration;
use crate::Build::Transaction::Mountain::Registry::SettleExpandedRegistries::Fn as SettleExpandedRegistries;
use crate::Build::Transaction::Mountain::Registry::SettleRegistries::Fn as SettleRegistries;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
