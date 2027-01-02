//! # StateAuthority::Support::Event::DeriveDomMirrorTable: derive the DOMMirrorChannels event mirror table from the Common descriptor owner

/// Derive the descriptor-driven `DOMMirrorChannels` `SkyEvent.Variant -> "cel:*"` table
/// from the typed `Common::IPC::Descriptor::Table::Events()` rows.
///
/// The mirror-wire set matches Sky `DescriptorDOMMirrorChannels()` (diagnostics/changed,
/// editor/applyEdits|openDocument|saveAll, output/replace, statusbar/dispose|dispose-entry|set-entry);
/// the DOM event name derives from the descriptor wire by convention (`sky://` -> `cel:`,
/// `/` -> `:`).
pub(crate) fn Fn() -> Vec<(String, String)> {
	let mut Out = Vec::new();

	for Row in Common::IPC::Descriptor::Table::Events() {
		if !Is_Mirror_Wire(Row.Wire) {
			continue;
		}

		let Some(Rest) = Row.Wire.strip_prefix("sky://") else {
			continue;
		};

		Out.push((
			Row.Variant.to_string(),
			format!("cel:{}", Rest.replace('/', ":")),
		));
	}

	Out
}

/// Whether `Wire` is one of the descriptor-driven DOM mirror channels.
fn Is_Mirror_Wire(Wire: &str) -> bool {
	matches!(
		Wire,
		"sky://diagnostics/changed"
			| "sky://editor/applyEdits"
			| "sky://editor/openDocument"
			| "sky://editor/saveAll"
			| "sky://output/replace"
			| "sky://statusbar/dispose"
			| "sky://statusbar/dispose-entry"
			| "sky://statusbar/set-entry"
	)
}
