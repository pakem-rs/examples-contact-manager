use crate::app::controllers::{AuthController, ContactController};
use pakem::core::application::AppState;
use pakem::core::router::Router;
use pakem::prelude::*;

pub fn register() -> Router<AppState> {
    let public_routes = Router::new()
        .get("/", |req: Request| async move {
            if req.is_authenticated() {
                req.redirect("/contacts").go(&req).await
            } else {
                req.redirect("/login").go(&req).await
            }
        })
        .get("/login", AuthController::show_login)
        .post("/login", AuthController::login)
        .get("/register", AuthController::show_register)
        .post("/register", AuthController::register);

    let protected_routes = Router::new()
        .post("/logout", AuthController::logout)
        .get("/contacts", ContactController::index)
        .get("/contacts/create", ContactController::create)
        .post("/contacts", ContactController::store)
        .get("/contacts/{id}/edit", ContactController::edit)
        .post("/contacts/{id}", ContactController::update)
        .post("/contacts/{id}/delete", ContactController::destroy)
        .auth();

    Router::new().merge(public_routes).merge(protected_routes)
}
