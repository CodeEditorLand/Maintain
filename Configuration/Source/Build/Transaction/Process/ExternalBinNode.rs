//! # Build::Transaction::Process::ExternalBinNode: the bundled Node sidecar path from Rest's Tauri config fact, falling back to `Binary/node`

/// The bundled Node sidecar path, read from Rest's Tauri config fact
/// (`bundle.externalBin[0]`) with `Binary/node` as the fallback when the fact
/// is absent or unreadable.
pub(crate) fn Fn() -> String {
	let Fallback = "Binary/node".to_string();

	let Ok(Root) = ::Runtime::Root::Fn::Fn() else {
		return Fallback;
	};

	let At = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Ok(Rows) = Store::Upstream::TauriConfig::Read(&At) else {
		return Fallback;
	};

	Rows.iter()
		.find(|Each| {
			Each.Key == "bundle.externalBin[0]" && Each.Kind == "string"
		})
		.map(|Each| Each.Value.clone())
		.unwrap_or(Fallback)
}

use self::Fn as ExternalBinNode;
