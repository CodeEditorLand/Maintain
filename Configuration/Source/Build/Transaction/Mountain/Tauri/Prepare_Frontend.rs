//! # Build::Transaction::Mountain::Tauri::Prepare_Frontend: Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// `frontendDist`. Tauri validates the asset directory before Cargo runs the
/// Mountain build script, so the CLI must prepare the private frontend after
/// Sky has built `Sky/Target` and before it starts `tauri build`. The build
/// script refreshes the same directory during compilation.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	Materialize_Static_Application_At(&LandRoot.join("Element/Mountain"))
}

use std::fs::read_to_string;
use serde::Serialize;
use serde_json::Value;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Tauri::Configure_Tauri::Fn as Configure_Tauri;
use crate::Build::Transaction::Mountain::Tauri::Materialize_Static_Application_At::Fn as Materialize_Static_Application_At;
use crate::Build::Transaction::Mountain::Tauri::Copy_Or_Replace::Fn as Copy_Or_Replace;
use crate::Build::Transaction::Mountain::Tauri::Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
