//! # Test::Substitute::Render: Render cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `contract_renders_a_trait_from_the_boundary_schema_members`,
//!   `contract_renders_the_pilot_contract_from_the_editor_plan`,
//!   `lower_renders_a_provider_impl_for_a_trait_contract`,
//!   `lower_renders_the_provider_from_the_contract`,
//!   `wire_refuses_when_no_channel_reaches_and_renders_the_reaching_channels`,
//!   `wire_renders_an_in_process_note_for_a_node_service_with_node_consumers`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Render/contract_renders_a_trait_from_the_boundary_schema_members.rs"]
pub mod contract_renders_a_trait_from_the_boundary_schema_members;

#[path = "Render/contract_renders_the_pilot_contract_from_the_editor_plan.rs"]
pub mod contract_renders_the_pilot_contract_from_the_editor_plan;

#[path = "Render/lower_renders_a_provider_impl_for_a_trait_contract.rs"]
pub mod lower_renders_a_provider_impl_for_a_trait_contract;

#[path = "Render/lower_renders_the_provider_from_the_contract.rs"]
pub mod lower_renders_the_provider_from_the_contract;

#[path = "Render/wire_refuses_when_no_channel_reaches_and_renders_the_reaching_channels.rs"]
pub mod wire_refuses_when_no_channel_reaches_and_renders_the_reaching_channels;

#[path = "Render/wire_renders_an_in_process_note_for_a_node_service_with_node_consumers.rs"]
pub mod wire_renders_an_in_process_note_for_a_node_service_with_node_consumers;
