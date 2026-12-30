//! # RunProfileModel::Config::ReloadPort: the default live-reload port

/// The default live-reload port.
pub(crate) fn Fn() -> u16 { DefaultLiveReloadPort }

use ::RunFallback::Port::DefaultLiveReloadPort::Const as DefaultLiveReloadPort;
