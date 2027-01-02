//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape: derive the shape, wire and ownership field values of a MainThread method
//!
//! ## Contract
//!
//! - `BareMethod::Fn`, `EventLike::Fn`, `WordParts::Fn`, `ShapeCore::Fn` and
//!   `ObjectKey::Fn`: derive the bare method name, event classification and
//!   dotted object key of a shape.
//! - `SideEffect::Fn`, `EventForwarding::Fn` and `Guard::Fn`: derive the
//!   explicit side-effect, event-forwarding and ownership-guard contract
//!   values.
//!
//! ## Limits
//!
//! - Pure field derivations only; `Rows::Fn` and `Validate::Fn` own applying
//!   and checking them.
//!
//! Schema index: `Shape` declares its children and owns no definition of its
//! own.

pub mod BareMethod;

pub mod EventForwarding;

pub mod EventLike;

pub mod Guard;

pub mod ObjectKey;

pub mod ShapeCore;

pub mod SideEffect;

pub mod WordParts;
