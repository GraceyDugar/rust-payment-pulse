use laravel::prelude::*;

use crate::http::handlers::{wall, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/wall", wall::show);
    route.get("/events", wall::events);

    route.fallback(async || laravel::abort(404));
}
