use laravel::prelude::*;

use crate::http::handlers::webhooks;

pub fn routes(route: &mut Router) {
    route.post("/webhooks/dodo", webhooks::dodo);
}
