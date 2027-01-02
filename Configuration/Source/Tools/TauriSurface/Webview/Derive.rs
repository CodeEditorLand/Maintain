//! # Tools::TauriSurface::Webview::Derive: derive every webview plugin permission required by authored sources.
//!
//! ## Contract
//!
//! - `Fn`: Derive every webview plugin permission required by authored sources.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Derive every webview plugin permission required by authored sources.
///
/// # Errors
///
/// Returns a message when an authored source cannot be read or contains an
/// unclassified Tauri API import.
pub fn Fn(
	Root: &std::path::Path,

	WebviewSources: &[String],
) -> Result<BBTreeMap<String, BBTreeSet<String>>, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Required: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for SourceRelative in WebviewSources {
		let SourceRoot = Root.join(SourceRelative);

		if !SourceRoot.exists() {
			continue;
		}

		let Metadata = std::fs::metadata(&SourceRoot)
			.map_err(|Cause| format!("{}: {Cause}", SourceRoot.display()))?;

		let Files = match Metadata.is_dir() {
			true => {
				WalkFiles(&SourceRoot, SOURCE_EXTENSIONS, SKIP_DIRECTORIES)?
			},

			false => vec![SourceRoot],
		};

		for File in Files {
			let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

			let Scanned = Hosted::Scan::File::Parsed::<
				Result<Vec<(String, String)>, String>,
			>("tauri-webview-source", &File, |Text| {
				let mut Pairs: Vec<(String, String)> = Vec::new();

				match ScanWebviewSource(
					Text,
					&Relative,
					&mut |Permission, Reason| {
						Pairs.push((Permission, Reason));
					},
				) {
					Ok(()) => Ok(Pairs),

					Err(Why) => Err(Why),
				}
			})
			.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Pairs = match Scanned.as_ref() {
				Ok(Pairs) => Pairs.clone(),

				Err(Why) => return Err(Why.clone()),
			};

			for (Permission, Reason) in Pairs {
				Required.entry(Permission).or_default().insert(Reason);
			}
		}
	}

	Ok(Required)
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Constant::Scan::SkipDirectories::Const as SKIP_DIRECTORIES;
use crate::Tools::TauriSurface::Constant::Scan::SourceExtensions::Const as SOURCE_EXTENSIONS;
use crate::Tools::TauriSurface::Webview::Scan::Fn as ScanWebviewSource;
use crate::Tools::TauriSurface::Webview::WalkFiles::Fn as WalkFiles;
