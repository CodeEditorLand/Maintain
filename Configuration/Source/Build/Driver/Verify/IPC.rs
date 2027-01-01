//! # Build::Driver::Verify::IPC: IPC expectations recorded in the verification manifest.

/// IPC expectations recorded in the verification manifest.
#[derive(Debug, Serialize)]
pub(crate) struct VerifyIPC<'a> {
	/// DEV:IPC done names allowed to log `ok=false`.
	pub(super) AllowNoop: &'a [String],
}

use serde::Serialize;

use self::VerifyIPC as IPC;
