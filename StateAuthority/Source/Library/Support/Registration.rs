//! # StateAuthority::Support::Registration: Sky bridge registration scanning and channel normalization

pub(crate) mod DeriveChannels;

pub(crate) mod HasRegistration;

pub(crate) mod NormalizeChannels;

pub(crate) mod ScanRegistrations;

use crate::Support::Registration::DeriveChannels::Fn as DeriveChannels;
use crate::Support::Registration::HasRegistration::Fn as HasRegistration;
use crate::Support::Registration::NormalizeChannels::Fn as NormalizeChannels;
use crate::Support::Registration::ScanRegistrations::Fn as ScanRegistrations;
