//! # Intake::Record: the exchange wire types and the client
//!
//! ## Contract
//!
//! - `Context`, `Request`, `Offer`, `Observation`, `ConsumerProjection`,
//!   `Reply` and `Client`: the build identity, the three requests, the records
//!   Maintain answers with, and the development-mode exchange client.
//!
//! ## Limits
//!
//! - One category router of `Intake`; each leaf owns one type and its methods.

pub mod Client;

pub mod ConsumerProjection;

pub mod Context;

pub mod Observation;

pub mod Offer;

pub mod Reply;

pub mod Request;
