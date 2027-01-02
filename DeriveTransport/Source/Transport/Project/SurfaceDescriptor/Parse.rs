//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Parse: readers of upstream and generated transport tables
//!
//! ## Contract
//!
//! - `AirServiceRPCs`: AirService RPCs parsed from the first-party proto.
//! - `NativeHostMethodMap`: NATIVE_HOST_METHODS rows decoded from
//!   HandlerRegistry.rs.
//! - `WireOwnerMap`: WIRE_OWNERS rows decoded from HandlerRegistry.rs.
//!
//! ## Limits
//!
//! - Read-only parsing; a missing or malformed table yields empty rows or
//!   refuses exactly as each leaf's contract states.

#[path = "Parse/AirServiceRPCs.rs"]
pub mod AirServiceRPCs;

#[path = "Parse/NativeHostMethodMap.rs"]
pub mod NativeHostMethodMap;

#[path = "Parse/WireOwnerMap.rs"]
pub mod WireOwnerMap;
