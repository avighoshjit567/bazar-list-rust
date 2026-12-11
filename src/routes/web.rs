use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{joins, lists, registrations, sessions};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", lists::index);
        route.post("/lists", lists::store);
        route.get("/lists/{list}", lists::show);
        route.post("/lists/{list}/items", lists::items::store);
        route.delete("/lists/{list}/bought-items", lists::bought_items::destroy);
        route.get("/join/{list:join_token}", joins::store);

        route.scope_bindings().group(|route| {
            route.post("/lists/{list}/items/{item}/bought", lists::items::bought::store);
            route.delete("/lists/{list}/items/{item}/bought", lists::items::bought::destroy);
        });
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
