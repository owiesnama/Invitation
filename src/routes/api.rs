use laravel::prelude::*;

use crate::http::handlers::webhooks;
use crate::support::hosts::Hosts;

/// Stateless, so without a session, a cookie or a CSRF token, and at the platform's host only.
pub fn routes(route: &mut Router, hosts: &Hosts) {
    route.domain(&hosts.platform).group(|route| {
        // Paddle's notification destination: the address is set in Paddle's dashboard, per environment.
        route.post("/webhooks/payment", webhooks::payment::store);
    });
}
