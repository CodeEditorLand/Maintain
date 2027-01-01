//! # CodegenSync::Sync::Registry::SkyChannel::Warn: print the channels one side uses without the other
//!
//! ## Contract
//!
//! - `Fn(Found:&[Channel::Struct])`: print every channel with an emitter and no
//!   listener, or a listener and no emitter, without dropping it.

/// Print the channels one side uses without the other.
pub fn Fn(Found:&[Channel::ProjectChannelRow]) {

	let EmitterOnly:Vec<&Channel::ProjectChannelRow> = Found
		.iter()
		.filter(|Each| !Each.EmittedFrom.is_empty() && !Each.ListenedFromSky)
		.collect();

	let ListenerOnly:Vec<&Channel::ProjectChannelRow> = Found
		.iter()
		.filter(|Each| Each.EmittedFrom.is_empty() && Each.ListenedFromSky)
		.collect();

	if !EmitterOnly.is_empty() {
		println!(
			"codegen\twarn\t{} sky:// channels have emitters but no Sky \
			 listener:",
			EmitterOnly.len()
		);

		for Each in EmitterOnly {
			println!(
				"  - {} (emitted from {} site(s))",

				Each.Name,

				Each.EmittedFrom.len()
			);
		}
	}

	if !ListenerOnly.is_empty() {
		println!(
			concat!(
				"codegen\twarn\t{} sky:// channels have Sky listeners ",

				"but no Mountain emitter:"
			),

			ListenerOnly.len()
		);

		for Each in ListenerOnly {
			println!("  - {}", Each.Name);
		}
	}
}

use ::DeriveSkyChannel::SkyChannel::Project::Channel;
