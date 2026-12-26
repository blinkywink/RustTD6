use tracing::warn;

use super::DefaultRouteDetails;
pub(super) use super::netdev_impl::{get_state, home_router};

// RustTD6: the default route comes from the IP Helper API (netdev, as the interface list), not
// WMI's Win32_IP4RouteTable. A slow or stuck WMI service held Endpoint::bind (and so opening or
// joining a co-op room) for a minute; WMI's route Name was also the destination ("0.0.0.0"), not
// an interface in the list. The lookup is bounded in time all the same.
const DEFAULT_ROUTE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

pub async fn default_route() -> Option<DefaultRouteDetails> {
    let lookup = tokio::task::spawn_blocking(|| netdev::get_default_interface().map(|i| i.name));
    match tokio::time::timeout(DEFAULT_ROUTE_TIMEOUT, lookup).await {
        Ok(Ok(Ok(interface_name))) => Some(DefaultRouteDetails { interface_name }),
        Ok(Ok(Err(err))) => {
            warn!("failed to retrieve default route: {err}");
            None
        }
        Ok(Err(err)) => {
            warn!("default route task panicked: {:#?}", err);
            None
        }
        Err(_) => {
            warn!("default route lookup timed out");
            None
        }
    }
}
