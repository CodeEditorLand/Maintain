//! # StateAuthority::Support::Event::DomMirrorsFor: resolve channel tokens to DOM mirror rows

pub(crate) fn Fn(
	Channels: &[String],

	EventByChannel: &BBTreeMap<String, String>,

	Mirrors: &[(String, String)],
) -> Vec<DomMirror> {
	Channels
		.iter()
		.map(|Channel| {
			DomMirror {
				Channel: Channel.clone(),

				DomEvent: DomMirrorFor(Channel, EventByChannel, Mirrors),
			}
		})
		.collect()
}

use bbtree::unsync::BBTreeMap;

use crate::Model::Entry::DomMirror::Struct::Struct as DomMirror;
use crate::Support::Event::DomMirrorFor::Fn as DomMirrorFor;
