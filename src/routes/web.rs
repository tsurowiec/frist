use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::admin::{departments, employees, positions, quotes};
use crate::http::handlers::{about, admin, session};

pub fn routes(route: &mut Router) {
    route.get("/", about::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);
        route.get("/admin", admin::dashboard::show);

        route.prefix("/admin").group(|route| {
            resource!(quotes);
            resource!(employees);
            resource!(departments);
            resource!(positions);
            resource!(positions::activation).single();
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
