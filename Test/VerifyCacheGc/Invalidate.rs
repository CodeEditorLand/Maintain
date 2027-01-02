//! # Test::VerifyCacheGc::Invalidate: invalidate slot, generator and hook cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Invalidate_And_Invalidate_Generator_Heal_Output_Shape_Corrupt_Slot_Entries`,
//!   `Invalidate_Generator_Heals_Corrupt_And_Foreign_Slot_Entries_And_Keeps_Gate_Section`,
//!   `Invalidate_Hooks_Respect_Leases_And_Count_Pending_On_Removal`,
//!   `Invalidate_Slot_Heals_Corrupt_And_Foreign_Schema_Entries_And_Keeps_Gate_Section`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Invalidate/Invalidate_And_Invalidate_Generator_Heal_Output_Shape_Corrupt_Slot_Entries.rs"]
pub mod Invalidate_And_Invalidate_Generator_Heal_Output_Shape_Corrupt_Slot_Entries;

#[path = "Invalidate/Invalidate_Generator_Heals_Corrupt_And_Foreign_Slot_Entries_And_Keeps_Gate_Section.rs"]
pub mod Invalidate_Generator_Heals_Corrupt_And_Foreign_Slot_Entries_And_Keeps_Gate_Section;

#[path = "Invalidate/Invalidate_Hooks_Respect_Leases_And_Count_Pending_On_Removal.rs"]
pub mod Invalidate_Hooks_Respect_Leases_And_Count_Pending_On_Removal;

#[path = "Invalidate/Invalidate_Slot_Heals_Corrupt_And_Foreign_Schema_Entries_And_Keeps_Gate_Section.rs"]
pub mod Invalidate_Slot_Heals_Corrupt_And_Foreign_Schema_Entries_And_Keeps_Gate_Section;
