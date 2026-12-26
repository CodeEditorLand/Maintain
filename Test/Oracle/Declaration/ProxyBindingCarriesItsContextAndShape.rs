//! # Test::Oracle::Declaration::ProxyBindingCarriesItsContextAndShape: Assert a proxy binding reports its context, property, proxy and shape.

/// Assert a proxy binding reports its context, property, proxy and shape.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	assert_eq!(Report.Proxies.len(), 1);

	assert_eq!(Report.Proxies[0].Context, "MainContext");

	assert_eq!(Report.Proxies[0].Property, "Main");

	assert_eq!(Report.Proxies[0].Proxy, "Main");

	assert_eq!(Report.Proxies[0].Shape, "HoverShape");
}

use std::path::Path;

use LibraryMaintain::Oracle;
