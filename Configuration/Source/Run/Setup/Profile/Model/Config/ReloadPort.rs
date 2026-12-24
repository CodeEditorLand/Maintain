//! # Run::Setup::Profile::Model::Config::ReloadPort: the default live-reload port

/// The default live-reload port.
pub(crate) fn Fn() -> u16 { DefaultLiveReloadPort }

use crate::Run::Values::Fallback::Port::DefaultLiveReloadPort::Const as DefaultLiveReloadPort;
