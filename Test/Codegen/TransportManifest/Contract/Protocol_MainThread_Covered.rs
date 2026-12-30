//! # Test::Codegen::TransportManifest::Contract::Protocol_MainThread_Covered: derived protocol RPC rows, route rows and MainThreadProtocol rows are covered.

/// Derived protocol RPC rows, route rows and MainThreadProtocol rows are
/// covered.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Protocol = crate::Support::Protocol::Fn();

	assert!(
		!Protocol.Handlers.is_empty(),
		"derived RPC handlers are present"
	);

	assert!(
		!Protocol.Methods.is_empty(),
		"derived RPC methods are present"
	);

	assert!(
		!Protocol.Dispatch.is_empty(),
		"derived RPC dispatch rows are present"
	);

	let Channels:BBTreeSet<&str> = Model
		.Channels
		.iter()
		.filter(|Each| Each.ID.AsStr().starts_with("ExtHostRPC/"))
		.map(|Each| Each.ID.AsStr())
		.collect();

	let Expected_Channels:usize = Protocol
		.Handlers
		.iter()
		.filter(|Handler| {
			Protocol
				.Methods
				.iter()
				.any(|Each| Each.Shape == Handler.Shape)
		})
		.count();

	assert_eq!(
		Channels.len(),
		Expected_Channels,
		"every ExtHostRPC handler shape with methods has a channel row"
	);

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

	let Handler_Shapes:BBTreeSet<&str> =
		Protocol.Handlers.iter().map(|Each| Each.Shape.as_str()).collect();

	let Method_Surfaces:BBTreeSet<&str> =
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

	let Routes =
		Extract::Entry::CommonRoute::Fn().expect("Common Domain Route rows");

	assert!(!Routes.is_empty(), "Common Domain Route rows are present");

	let mut Kinds:BBTreeMap<&str, usize> = BBTreeMap::new();

	for Row in &Routes {
		*Kinds.entry(Row.Kind.as_str()).or_default() += 1;

		assert!(
			Model
				.Classified
				.iter()
				.any(|Each| Each.Source == "CommonRoute" && Each.ID == Row.ID),
			"route {} is not classified",
			Row.ID
		);
	}

	assert_eq!(
		Kinds.values().copied().sum::<usize>(),
		Routes.len(),
		"every Common Domain Route row is counted by kind"
	);

	let Store_Path = crate::Support::Root::Fn()
		.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Main_Rows = ::Store::Derived::Read::Fn(
		&Store_Path,
		::Store::Derived::Kind::Enum::MainThreadProtocol,
	)
	.expect("derived MainThreadProtocol rows");

	assert!(
		!Main_Rows.is_empty(),
		"derived MainThreadProtocol rows are published"
	);

	let mut Main_Shapes:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Row in &Main_Rows {
		let Shape = Cell(Row, "Shape");

		let Method = Cell(Row, "Method");

		if Method.is_empty() {
			continue;
		}

		Main_Shapes.entry(Shape).or_default().insert(Method);
	}

	assert!(
		!Main_Shapes.is_empty(),
		"MainThreadProtocol shapes with methods are present"
	);

	let Main_Methods:usize = Main_Shapes.values().map(|Each| Each.len()).sum();

	assert!(Main_Methods > 0, "MainThreadProtocol methods are present");

	let Dispatch:BBTreeSet<(String, String)> = Protocol
		.Dispatch
		.iter()
		.map(|Each| (Each.Shape.clone(), Each.Method.clone()))
		.collect();

	for (Shape, Methods) in &Main_Shapes {
		let ID = format!("ExtHostRPC/{Shape}");

		if !Model.Channels.iter().any(|Each| Each.ID.AsStr() == ID) {
			assert!(
				Model.Classified.iter().any(|Each| {
					Each.Source == "MainThreadProtocol" && Each.ID == ID
				}),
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
	path::{Path, PathBuf},
	sync::OnceLock,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use Generator::Fact;
use LibraryMaintain::Codegen::Engine::{All, Run, Verb};
use ::CodegenTransport::Output::Transport as TransportCodegen;
use ::Derive::{Relay};
use ::DeriveTransport::{Transport, Transport::{Extract, Policy, Project}};
