//! # StateAuthority::Constant::Source::MainThreadProtocolRows: store-relative label of the typed MainThreadProtocol derived rows

/// Store-relative label of the typed MainThreadProtocol derived rows read from
/// `Target/Knowledge.redb`.
pub(crate) fn Value() -> String {
	Common::Profile::Layout::Build::StoreFile::Selector(
		"DerivedMainThreadProtocol",
	)
}
