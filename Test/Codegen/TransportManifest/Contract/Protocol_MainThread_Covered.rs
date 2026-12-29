//! # Test::Codegen::TransportManifest::Contract::Protocol_MainThread_Covered: derived protocol RPC rows, route rows and MainThreadProtocol rows are covered.

/// Derived protocol RPC rows, route rows and MainThreadProtocol rows are covered.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Protocol = crate::Support::Protocol::Fn();

	assert_eq!(Protocol.Handlers.len(), 172, "derived RPC handlers");

	assert_eq!(Protocol.Methods.len(), 1037, "derived RPC methods");

	assert_eq!(Protocol.Dispatch.len(), 565, "derived RPC dispatch rows");

	assert_eq!(Protocol.Gaps.len(), 3, "derived RPC gaps");

	let Channels:BTreeSet<&str> = Model
		.Channels
		.iter()
		.filter(|Each| Each.ID.AsStr().starts_with("ExtHostRPC/"))
		.map(|Each| Each.ID.AsStr())
		.collect();

	assert_eq!(Channels.len(), 167, "ExtHostRPC channels");

	for Handler in &Protocol.Handlers {
		let ID = format!("ExtHostRPC/{}", Handler.Shape);

		if Protocol
			.Methods
			.iter()
			.filter(|Each| Each.Shape == Handler.Shape)
			.count()
			== 0
		{
			assert!(
				Model.Classified.iter().any(|Each| {
					Each.Source == "Protocol" && Each.ID == Handler.Surface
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

	let Handler_Shapes:BTreeSet<&str> =
		Protocol.Handlers.iter().map(|Each| Each.Shape.as_str()).collect();

	let Method_Surfaces:BTreeSet<&str> =
		Protocol.Methods.iter().map(|Each| Each.Surface.as_str()).collect();

	for Row in &Protocol.Methods {
		assert!(
			Handler_Shapes.contains(Row.Shape.as_str()),
			"method {} names no handler shape",
			Row.Surface
		);
	}

	for Row in &Protocol.Gaps {
		assert!(
			Protocol.Handlers.iter().any(|Each| Each.Surface == Row.Surface),
			"gap {} names no handler surface",
			Row.Surface
		);
	}

	for Row in &Protocol.Dispatch {
		assert!(
			Method_Surfaces.contains(Row.Surface.as_str()),
			"dispatch {} has no method row",
			Row.Surface
		);
	}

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

	let Store_Path = crate::Support::Root::Fn()
		.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Main_Rows = ::Store::Derived::Read::Fn(
		&Store_Path,
		::Store::Derived::Kind::Enum::MainThreadProtocol,
	)
	.expect("derived MainThreadProtocol rows");

	assert!(!Main_Rows.is_empty(), "derived MainThreadProtocol rows are published");

	let mut Main_Shapes:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for Row in &Main_Rows {
		let Shape = Cell(Row, "Shape");

		let Method = Cell(Row, "Method");

		if Method.is_empty() {
			continue;
		}

		Main_Shapes.entry(Shape).or_default().insert(Method);
	}

	assert_eq!(Main_Shapes.len(), 86, "MainThreadProtocol shapes with methods");

	let Main_Methods:usize = Main_Shapes.values().map(|Each| Each.len()).sum();

	assert_eq!(Main_Methods, 565, "MainThreadProtocol methods");

	let Dispatch:BTreeSet<(String, String)> = Protocol
		.Dispatch
		.iter()
		.map(|Each| (Each.Shape.clone(), Each.Method.clone()))
		.collect();

	for (Shape, Methods) in &Main_Shapes {
		let ID = format!("ExtHostRPC/{Shape}");

		if !Model.Channels.iter().any(|Each| Each.ID.AsStr() == ID) {
			assert!(
				Model
					.Classified
					.iter()
					.any(|Each| Each.Source == "MainThreadProtocol" && Each.ID == ID),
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

	for Row in &Protocol.Dispatch {
		assert!(
			Model.Entries.iter().any(|Each| {
				Each.ID == format!("Protocol/Dispatch/{}", Row.Surface)
			}),
			"dispatch {} has no entry",
			Row.Surface
		);
	}
}

fn Cell(Row:&::Store::Derived::Row::Type, Name:&str) -> String {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				::Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

				_ => None,
			}
		})
		.unwrap_or_default()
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
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use ::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use Derive::Transport;
use Derive::Transport::Extract;
use Derive::Transport::Policy;
use Derive::Transport::Project;

