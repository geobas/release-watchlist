use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{watchlist, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/releases", watchlist::index);
    route.post("/repositories", watchlist::store);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
