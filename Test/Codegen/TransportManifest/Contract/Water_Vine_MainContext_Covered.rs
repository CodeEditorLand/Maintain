//! # Test::Codegen::TransportManifest::Contract::Water_Vine_MainContext_Covered: Water RPC, route, Vine parity and MainContext rows are covered.

/// Water RPC, route, Vine parity and MainContext rows are covered.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Water = crate::Support::Water::Fn();

	assert_eq!(Water.Handlers.len(), 172, "Water RPC handlers");

	assert_eq!(Water.Methods.len(), 1037, "Water RPC methods");

	assert_eq!(Water.Dispatch.len(), 565, "Water RPC dispatch rows");

	assert_eq!(Water.Gaps.len(), 3, "Water RPC gaps");

	let Channels:BTreeSet<&str> = Model
		.Channels
		.iter()
		.filter(|Each| Each.ID.AsStr().starts_with("ExtHostRPC/"))
		.map(|Each| Each.ID.AsStr())
		.collect();

	assert_eq!(Channels.len(), 167, "ExtHostRPC channels");

	for Handler in &Water.Handlers {
		let ID = format!("ExtHostRPC/{}", Handler.Shape);

		if Water
			.Methods
			.iter()
			.filter(|Each| Each.Shape == Handler.Shape)
			.count()
			== 0
		{
			assert!(
				Model.Classified.iter().any(|Each| {
					Each.Source == "WaterRPC" && Each.ID == Handler.Surface
				}),
				"empty shape {} is not classified",
				Handler.Surface
			);
		} else {
			assert!(
				Channels.contains(ID.as_str()),
				"shape {} has no channel row",
				Handler.Shape
			);
		}
	}

	let Water_Shapes:BTreeSet<String> =
		Water.Handlers.iter().map(|Each| Each.Shape.clone()).collect();

	let Vine_Shapes:BTreeSet<String> =
		Extract::Entry::VineShapes::Fn(&crate::Support::Root::Fn())
			.expect("vine shapes")
			.into_iter()
			.collect();

	let Proto_Shapes:BTreeSet<String> =
		Extract::Entry::ProtoShapes::Fn(&crate::Support::Root::Fn())
			.expect("proto rpcs")
			.into_iter()
			.collect();

	assert_eq!(Vine_Shapes, Water_Shapes, "Vine RPC shapes equal Water RPC");

	assert_eq!(Proto_Shapes, Water_Shapes, "Water.proto rpcs equal Water RPC");

	let Routes = Extract::Entry::WaterRoute::Fn(&crate::Support::Root::Fn())
		.expect("water routes");

	assert_eq!(Routes.len(), 176, "Water route rows");

	let mut Kinds:BTreeMap<&str, usize> = BTreeMap::new();

	for Row in &Routes {
		*Kinds.entry(Row.Kind.as_str()).or_default() += 1;

		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "WaterRoute" && Each.ID == Row.ID),
			"route {} is not classified",
			Row.ID
		);
	}

	assert_eq!(Kinds.get("Route"), Some(&4), "route rows");

	assert_eq!(Kinds.get("Combination"), Some(&120), "combination rows");

	assert_eq!(Kinds.get("Profile"), Some(&39), "profile rows");

	assert_eq!(Kinds.get("Overlay"), Some(&13), "overlay rows");

	let Main_Path =
		"Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts";

	let Main = Relay::Source::MainContext::Fn::Fn(
		&crate::Support::Read::Fn(&crate::Support::Root::Fn().join(Main_Path)),
		Main_Path,
	)
	.expect("main thread protocol inventory");

	assert_eq!(Main.Shapes.len(), 86, "MainThreadProtocol shapes with methods");

	assert_eq!(Main.Methods, 565, "MainThreadProtocol methods");

	let Dispatch:BTreeSet<(String, String)> = Water
		.Dispatch
		.iter()
		.map(|Each| (Each.Shape.clone(), Each.Method.clone()))
		.collect();

	for (Shape, Methods) in &Main.Shapes {
		let ID = format!("ExtHostRPC/{Shape}");

		if !Model.Channels.iter().any(|Each| Each.ID.AsStr() == ID) {
			assert!(
				Model
					.Classified
					.iter()
					.any(|Each| Each.Source == "MainContext" && Each.ID == ID),
				"MainThreadProtocol shape {Shape} is neither a channel nor classified"
			);
		}

		for Method in Methods {
			assert!(
				Dispatch.contains(&(Shape.clone(), Method.clone())),
				"MainThreadProtocol method {Shape}/{Method} has no dispatch row"
			);
		}
	}

	for Row in &Water.Dispatch {
		assert!(
			Model.Entries.iter().any(|Each| {
				Each.ID == format!("Water/Dispatch/{}", Row.Surface)
			}),
			"dispatch {} has no entry",
			Row.Surface
		);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use LibraryMaintain::Build::Contract::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use LibraryMaintain::Derive::Transport;
use LibraryMaintain::Derive::Transport::Extract;
use LibraryMaintain::Derive::Transport::Policy;
use LibraryMaintain::Derive::Transport::Project;
