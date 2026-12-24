//! # Derive::Projection: command, DTO, define, handler, implementation, IPC, provider and registration contexts
//!
//! ## Contract
//!
//! - Declares the `Projection` children of `Derive`: `Command`, `DTO`,
//!   `Define`, `Handler`, `Implementation`, `IPC`, `Provider` and
//!   `Registration`; each is read from `Derive/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Command.rs"]
pub mod Command;

#[path = "DTO.rs"]
pub mod DTO;

#[path = "Define.rs"]
pub mod Define;

#[path = "Handler.rs"]
pub mod Handler;

#[path = "Implementation.rs"]
pub mod Implementation;

#[path = "IPC.rs"]
pub mod IPC;

#[path = "Provider.rs"]
pub mod Provider;

#[path = "Registration.rs"]
pub mod Registration;
