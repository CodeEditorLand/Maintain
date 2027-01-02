//! # StateAuthority::Support::Event: SkyEvent and DOM mirror event table helpers

pub(crate) mod DeriveDomMirrorTable;

pub(crate) mod DomMirrorFor;

pub(crate) mod DomMirrorsFor;

pub(crate) mod ParseEventNames;

use crate::Support::Event::DeriveDomMirrorTable::Fn as DeriveDomMirrorTable;
use crate::Support::Event::DomMirrorFor::Fn as DomMirrorFor;
use crate::Support::Event::DomMirrorsFor::Fn as DomMirrorsFor;
use crate::Support::Event::ParseEventNames::Fn as ParseEventNames;
