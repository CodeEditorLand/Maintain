//! # Test::Knowledge::Channel::Support::SkyChannelRows: Parse the generated `SkyChannels` JSON array literal.

/// Parse the generated `SkyChannels` JSON array literal.
pub(crate) fn Fn(Text:&str) -> Vec<crate::Model::SkyChannelRow::Struct> {
	let Start =
		Text.find("export const SkyChannels").expect("the rows declaration");

	let Open =
		Text[Start..].find("= [").expect("the rows array opener") + Start + 2;

	let End = Text.rfind("] as const;").expect("the rows array terminator");

	{
		let Eliminated:serde_json::Value =
			serde_json::from_str(&Text[Open..=End])
				.expect("the generated rows are JSON");

		Eliminated
	}
	.as_array()
	.expect("the generated rows are an array")
	.iter()
	.map(|Each| {
		crate::Model::SkyChannelRow::Struct {
			Name:Each["Name"].as_str().expect("the row Name").to_string(),

			EmittedFrom:Each["EmittedFrom"]
				.as_array()
				.expect("the row EmittedFrom")
				.iter()
				.map(|Path| {
					Path.as_str().expect("the emitter path").to_string()
				})
				.collect(),

			ListenedFromSky:Each["ListenedFromSky"]
				.as_bool()
				.expect("the row ListenedFromSky"),
		}
	})
	.collect()
}

use std::{collections::BTreeSet, path::PathBuf};
use LibraryMaintain::Codegen::Sync::Registry::Channel as ChannelMirror;
use LibraryMaintain::Codegen::Sync::Registry::SkyEvent as SkyEventMirror;
use LibraryMaintain::Codegen::Sync::Relative;
use LibraryMaintain::Codegen::Sync::Walk;
use Derive::Channel::Extract;
use Derive::Handler::Extract as HandlerExtract;
use Derive::SkyChannel::Extract as SkyChannelExtract;
