use laravel::prelude::*;
use crate::http::handlers::{auth, homeventory, welcome, items};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/homeventory", homeventory::index);

    //Auth
    route.get("/register", auth::show_register);
    route.post("/register", auth::register);

    route.get("/login", auth::show_login);
    route.post("/login", auth::login);

    route.get("/dashboard", auth::dashboard);
    route.post("/logout", auth::logout);
    route.fallback(async || laravel::abort(404));

    //Items
    route.get("/items", items::index);
    route.get("/items/create", items::create);
    route.post("/items", items::store);
    route.get("/items/{item_id}/edit", items::edit);
    route.put("/items/{item_id}", items::update);
    route.delete("/items/{item_id}", items::destroy);
}
