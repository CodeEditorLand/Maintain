//! # Provenance::Digest::Session::Certificate::Knowledge_DCE_Digests: memoized KnowledgeDCE digests

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Knowledge_DCE_Digests(&self) -> Option<&BBTreeMap<String, String>> {
		self.Knowledge_DCE
			.get_or_init(|| {
				crate::KnowledgeDCE::Digest::Digests_Only(self.Root).ok()
			})
			.as_ref()
	}
}

use bbtree::unsync::BBTreeMap;
