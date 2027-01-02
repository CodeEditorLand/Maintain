//! # StateAuthority::Support::Registration: Sky bridge registration scanning and channel normalization

#[path = "Registration/DeriveChannels.rs"]
pub(crate) mod DeriveChannels;

#[path = "Registration/HasRegistration.rs"]
pub(crate) mod HasRegistration;

#[path = "Registration/NormalizeChannels.rs"]
pub(crate) mod NormalizeChannels;

#[path = "Registration/ScanRegistrations.rs"]
pub(crate) mod ScanRegistrations;
