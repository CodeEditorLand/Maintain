//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Support::ModuleSource: the concatenated production source of the generator leaves
//!
//! ## Contract
//!
//! - `Const`: every production leaf source of
//!   `CodegenMainThreadProtocol::MainThreadProtocol` in the original item
//!   order, read by the source-text tests as the module source.
//!
//! ## Limits
//!
//! - Test support only; the test leaves are never included.

/// Every production leaf source in the original item order.
pub(crate) const Const: &str = concat!(
	include_str!("../../Constants/Facts.rs"),
	include_str!("../../Constants/Target.rs"),
	include_str!("../../Constants/Producer.rs"),
	include_str!("../../Constants/Renderer.rs"),
	include_str!("../../Constants/Provenance.rs"),
	include_str!("../../Constants/Direction.rs"),
	include_str!("../../Constants/StockRoot.rs"),
	include_str!("../../Fn.rs"),
	include_str!("../../Derive/Field/Str.rs"),
	include_str!("../../Contract/Owner.rs"),
	include_str!("../../Derive/Shape/BareMethod.rs"),
	include_str!("../../Derive/Shape/EventLike.rs"),
	include_str!("../../Derive/Shape/WordParts.rs"),
	include_str!("../../Derive/Shape/ShapeCore.rs"),
	include_str!("../../Derive/Shape/ObjectKey.rs"),
	include_str!("../../Derive/Shape/SideEffect.rs"),
	include_str!("../../Derive/Shape/EventForwarding.rs"),
	include_str!("../../Derive/Shape/Guard.rs"),
	include_str!("../../Contract/SideEffect.rs"),
	include_str!("../../Contract/EventForwarding.rs"),
	include_str!("../../Contract/Origin.rs"),
	include_str!("../../Contract/RefreshRoute.rs"),
	include_str!("../../Contract/Validate.rs"),
	include_str!("../../Derive/Field/Params.rs"),
	include_str!("../../Contract/Payload.rs"),
	include_str!("../../Derive/Output.rs"),
	include_str!("../../Derive/Collect.rs"),
	include_str!("../../Derive/Rows.rs"),
	include_str!("../../Render/TypeScript.rs"),
	include_str!("../../Derive/Field/Column.rs"),
	include_str!("../../Derive/Text/Parameter.rs"),
	include_str!("../../Derive/Text/Async.rs"),
	include_str!("../../Derive/Text/Payload.rs"),
	include_str!("../../Derive/Row.rs"),
	include_str!("../../Derive/Text/Refresh.rs"),
	include_str!("../../Derive/Text/Provider.rs"),
	include_str!("../../Derive/Text/Guard.rs"),
	include_str!("../../Publish/Explicit.rs"),
	include_str!("../../Publish/Shared.rs"),
	include_str!("../../Derive/Infer/Customer.rs"),
	include_str!("../../Derive/Infer/MatchBrace.rs"),
	include_str!("../../Derive/Infer/ExtractClassMethods.rs"),
	include_str!("../../Derive/Infer/StockCustomers.rs"),
	include_str!("../../Render/Pool/Field/JSONRow.rs"),
	include_str!("../../Render/Pool/Field/RowField.rs"),
	include_str!("../../Render/Pool/State.rs"),
	include_str!("../../Render/Pool/Count/AddString.rs"),
	include_str!("../../Render/Pool/Count/RowStrings.rs"),
	include_str!("../../Render/Pool/Count/ArrayStrings.rs"),
	include_str!("../../Render/Pool/Count/ParameterStrings.rs"),
	include_str!("../../Render/Pool/Count/ObjectStrings.rs"),
	include_str!("../../Render/Pool/Build.rs"),
	include_str!("../../Render/Pool/String/Ref.rs"),
	include_str!("../../Render/Pool/String/RowRef.rs"),
	include_str!("../../Render/Pool/String/ArrayPositional.rs"),
	include_str!("../../Render/Pool/Row/Parameters.rs"),
	include_str!("../../Render/Pool/Row/Payload.rs"),
	include_str!("../../Render/Pool/Row/Guard.rs"),
	include_str!("../../Render/Pool/Row/Provider.rs"),
	include_str!("../../Render/Pool/Row/Refresh.rs"),
	include_str!("../../Render/Pool/Row/Method.rs"),
	include_str!("../../Render/Pool/Row/RawContract.rs"),
	include_str!("../../Render/Pool/Line.rs"),
	include_str!("../../Render/JSON.rs")
);
