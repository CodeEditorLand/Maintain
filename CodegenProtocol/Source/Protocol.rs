//! # CodegenProtocol::Protocol: emit the Mountain/Vine RPC tables and Vine proto from Upstream.VSCodeProtocol
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol fact (`Store::Upstream::VSCodeProtocol` in
//!   `Target/Knowledge.redb`) and the typed policy
//!   (`CodegenProtocol::Protocol::Policy::Authored`), derive one
//!   `ExtHostRPC/<Shape>` handler row set plus its method, dispatch and gap
//!   rows and digests (`Rows::Derive`), render Mountain's
//!   `Configuration/Generated/Surface/RPC.rs`, Vine's
//!   `Configuration/Generated/RPC.rs`, `Module.rs` and `Protocol.proto` from
//!   that one row set (`Render`), write each missed file through
//!   `Output::Batch::Bytes` (shared `Emit::Skip::Begin`/`Emit::Write` with
//!   ordered writes) only when bytes differ and `DryRun` is false, and publish
//!   the same rows as typed `Store::Derived::Kind::Protocol` rows after a real
//!   emit.
//! - `MUST` derive every row from the upstream protocol fact and the typed
//!   policy, never from the committed generated modules or a probe ledger
//!   (mechanism: only facts and policy are read).
//! - `MUST` emit Mountain's handler table, Vine's handler table and Vine's
//!   proto service from the same handler rows and digest (mechanism: one
//!   `Rows::ProtocolRows` passed to every renderer).
//! - Each rendered file probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical
//!   protocol-fact/policy material (the serialized upstream protocol fact
//!   digest and the `Policy::Path` source digest), its renderer
//!   identity/version and the generator producer before rendering; a hit whose
//!   existing output still has its recorded SHA-256 skips rendering and
//!   writing, missed files render concurrently on the bounded ordered pool,
//!   then write through the one write stage in declaration order and record
//!   their pre-render markers on a real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Skip::Fn` receives
//!   `DryRun`, `Ticket::Record` is a no-op on a dry run, and the derived store
//!   is published only when `DryRun` is false).
//! - Refuses an absent or malformed protocol fact, an invalid policy row, a
//!   duplicate or malformed surface and a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not derive `MainThreadProtocol` ownership, wire or payload rows;
//!   `CodegenMainThreadProtocol::MainThreadProtocol` owns those.
//! - Does not emit Mountain's surface table, contract or route files; those
//!   stay with their own owners.
//! - Does not compile the proto; Vine's build script compiles it.
//!
//! Schema index: `Protocol` declares its children and owns no definition of
//! its own.

mod Constants;

pub mod Derived;

pub mod Fn;

pub mod Policy;

pub mod Render;

pub mod Row;

pub mod Rows;

#[cfg(test)]
mod Test {
	use super::{Derived, Policy, Render, Row, Rows};

	const Native_Override: [Policy::ProviderOverride; 1] =
		[Policy::ProviderOverride {
			Surface: "ExtHostRPC/ExtHostAlphaShape",

			Provider: "Native",
		}];

	const Unknown_Override: [Policy::ProviderOverride; 1] =
		[Policy::ProviderOverride {
			Surface: "ExtHostRPC/UnknownShape",

			Provider: "Native",
		}];

	fn Facts() -> Store::Upstream::VSCodeProtocol::Fact {
		Store::Upstream::VSCodeProtocol::Fact {
			Channels: Vec::new(),

			Shapes: Vec::new(),

			Methods: Vec::new(),

			Aliases: Vec::new(),

			ProxyOrder: vec![
				Store::Upstream::VSCodeProtocolProxyOrder::Type {
					Index: 0,

					Name: String::from("MainThreadBetaShape"),
				},

				Store::Upstream::VSCodeProtocolProxyOrder::Type {
					Index: 1,

					Name: String::from("MainThreadEmptyShape"),
				},
			],

			Proxies: Vec::new(),

			Inventory: Store::Upstream::VSCodeProtocolInventory::Type {
				Key: String::from("protocol"),

				Shapes: 2,

				ShapeNames: vec![
					String::from("ExtHostAlphaShape"),

					String::from("MainThreadEmptyShape"),
				],

				ShapeMethods: [
					(
						String::from("ExtHostAlphaShape"),

						vec![String::from("$ping"), String::from("$pong")],
					),

					(
						String::from("MainThreadBetaShape"),

						vec![String::from("$go")],
					),

					(String::from("MainThreadEmptyShape"), Vec::new()),
				]
				.into_iter()
				.collect(),

				DollarMethods: 3,

				RegisterMethods: 0,

				ProxyIdentifiers: 0,
			},
		}
	}

	#[test]
	fn Derives_Handler_Method_Dispatch_And_Gap_Rows() {
		let Rows =
			Rows::Derive(&Facts(), &Policy::Authored).expect("derive rows");

		assert_eq!(Rows.Handlers.len(), 3, "handler rows");

		assert_eq!(Rows.Methods.len(), 3, "method rows");

		assert_eq!(Rows.Dispatch.len(), 1, "dispatch rows");

		assert_eq!(Rows.Gaps.len(), 1, "gap rows");

		assert_eq!(Rows.Gaps[0].Surface, "ExtHostRPC/MainThreadEmptyShape");

		assert_eq!(Rows.Gaps[0].Reason, "EmptyShapeMethods");

		assert_eq!(Rows.Handlers[0].Surface, "ExtHostRPC/ExtHostAlphaShape");

		assert_eq!(Rows.Handlers[0].Side, "ExtHost");

		assert_eq!(
			Rows.Handlers[0].Tile,

			"Mountain/ExtHostRPC/ExtHostAlphaShape"
		);

		assert_eq!(Rows.Handlers[1].Side, "MainThread");

		assert_eq!(Rows.Digests.Handler.len(), 64);

		assert_eq!(Rows.Digests.Method.len(), 64);

		assert_eq!(Rows.Digests.Dispatch.len(), 64);

		assert_eq!(Rows.Digests.Gap.len(), 64);
	}

	#[test]
	fn Applies_Policy_Overrides_And_Exclusions() {
		let Policy = Policy::ProtocolPolicy {
			DefaultProvider: "Passthrough",

			DefaultMatch: "exact",

			DefaultState: "ProductTile",

			TilePrefix: "Mountain",

			ProviderOverrides: &Native_Override,

			ExcludedShapes: &["MainThreadBetaShape"],
		};

		let Rows = Rows::Derive(&Facts(), &Policy).expect("derive rows");

		assert_eq!(Rows.Handlers.len(), 2, "excluded shape removed");

		assert_eq!(Rows.Handlers[0].Provider, "Native", "provider override");

		assert!(Rows.Dispatch.is_empty(), "excluded shape has no dispatch");
	}

	#[test]
	fn Refuses_Invalid_Policy() {
		let Invalid = Policy::ProtocolPolicy {
			DefaultProvider: "Bogus",

			DefaultMatch: "exact",

			DefaultState: "ProductTile",

			TilePrefix: "Mountain",

			ProviderOverrides: &[],

			ExcludedShapes: &[],
		};

		assert!(Rows::Derive(&Facts(), &Invalid).is_err());

		let Unknown = Policy::ProtocolPolicy {
			DefaultProvider: "Passthrough",

			DefaultMatch: "exact",

			DefaultState: "ProductTile",

			TilePrefix: "Mountain",

			ProviderOverrides: &Unknown_Override,

			ExcludedShapes: &[],
		};

		assert!(Rows::Derive(&Facts(), &Unknown).is_err());
	}

	#[test]
	fn Renders_One_Row_Set_With_Shared_Handler_Digest() {
		let Rows =
			Rows::Derive(&Facts(), &Policy::Authored).expect("derive rows");

		let Mountain = Render::Mountain_RPC(&Rows);

		let Vine = Render::Vine_RPC(&Rows);

		let Proto = Render::Vine_Proto(&Rows);

		let Module = Render::Vine_Module();

		assert!(Mountain.contains("COUNT: usize = 3usize"));

		assert!(Mountain.contains("METHOD_COUNT: usize = 3usize"));

		assert!(Mountain.contains("DISPATCH_COUNT: usize = 1usize"));

		assert!(Mountain.contains("GAP_COUNT: usize = 1usize"));

		let Digest = format!("DIGEST:&str = \"{}\"", Rows.Digests.Handler);

		assert!(Mountain.contains(&Digest.replace(":&str", ": &str")));

		assert!(Vine.contains(&Digest.replace(":&str", ": &str")));

		assert!(Proto.contains(
			"rpc ExtHostAlphaShape(RPCRequest) returns (RPCResponse);"
		));

		assert!(Proto.contains(
			"rpc MainThreadBetaShape(RPCRequest) returns (RPCResponse);"
		));

		assert!(!Proto.contains("MainThreadEmptyShape(RPCRequest)"));

		assert!(Module.contains("pub mod RPC;"));

		assert!(
			Mountain.contains("const STRINGS: &[&'static str] = &[")
				&& Mountain.contains(
					"const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize)"
				)
				&& Mountain
					.contains("const fn Build_Handlers() -> [Handler; 3usize]")
				&& Mountain
					.contains("const fn Build_Methods() -> [Method; 3usize]")
				&& Mountain.contains(
					"const fn Build_Dispatch() -> [Dispatch; 1usize]"
				)
				&& Mountain.contains("const fn Build_Gaps() -> [Gap; 1usize]")
				&& Mountain.contains(
					"pub const HANDLERS: &[Handler] = &Build_Handlers();"
				)
				&& Mountain.contains(
					"pub const METHODS: &[Method] = &Build_Methods();"
				)
				&& Mountain.contains(
					"pub const DISPATCH: &[Dispatch] = &Build_Dispatch();"
				)
				&& Mountain.contains("pub const GAPS: &[Gap] = &Build_Gaps();"),

			"Mountain RPC tables must be pooled columns decoded by const builders"
		);

		assert!(
			Mountain.contains("HANDLERS")
				&& Mountain.contains(
					".binary_search_by(|Each| Each.Surface.cmp(Surface))"
				)
				&& Mountain.contains(
					"Each.Shape.cmp(Shape).then_with(|| Each.Method.cmp(Method))"
				)
				&& Mountain.contains("Each.Shape.cmp(Shape)"),

			"Mountain RPC lookups must binary-search sorted rows"
		);

		assert!(
			Vine.contains("const STRINGS: &[&'static str] = &[")
				&& Vine
					.contains("const fn Build_Handlers() -> [Handler; 3usize]")
				&& Vine.contains(
					"pub const HANDLERS: &[Handler] = &Build_Handlers();"
				)
				&& Vine.contains(
					".binary_search_by(|Each| Each.Surface.cmp(Surface))"
				),

			"Vine RPC table must be pooled columns with binary-search lookup"
		);
	}

	#[test]
	fn Projects_Valid_Derived_Protocol_Rows() {
		let Rows =
			Rows::Derive(&Facts(), &Policy::Authored).expect("derive rows");

		let Derived = Derived::Rows(&Rows, &"a".repeat(64));

		assert_eq!(Derived.len(), 3 + 3 + 1 + 1 + 1);

		for Each in &Derived {
			assert_eq!(
				Each.Kind,

				Store::Derived::Kind::DerivedKindEnum::Protocol
			);

			assert_eq!(Each.Provenance, "Maintain.Codegen.Protocol");

			Store::Derived::Schema::Validate::Fn(Each)
				.expect("derived Protocol row validates");

			let Bytes =
				Store::Derived::Codec::Encode(Each).expect("encode row");

			let Decoded =
				Store::Derived::Codec::Decode(&Bytes).expect("decode row");

			assert_eq!(&Decoded, Each);
		}

		let Summary = Derived
			.iter()
			.find(|Each| Each.Key == "Summary")
			.expect("summary row");

		assert!(Summary.Values.iter().any(|Each| {
			Each.Name == "HandlerCount"
				&& Each.Value
					== Store::Derived::Value::DerivedValueEnum::Unsigned(3)
		}));
	}

	#[test]
	fn Classifies_Sides_And_Method_Names() {
		assert_eq!(Row::Side_Of("MainThreadFooShape"), "MainThread");

		assert_eq!(Row::Side_Of("ExtHostFooShape"), "ExtHost");

		assert_eq!(Row::Side_Of("IExtHostFooShape"), "ExtHost");

		assert_eq!(Row::Side_Of("OtherShape"), "Other");

		assert!(Row::Valid_Method("$ping"));

		assert!(!Row::Valid_Method("ping"));

		assert!(!Row::Valid_Method("$"));
	}
}
