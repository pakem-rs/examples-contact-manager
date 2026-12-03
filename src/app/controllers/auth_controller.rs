use crate::app::models::ContactUser;
use axum::response::{IntoResponse, Response};
use pakem::core::auth::{Auth, AuthUser};
use pakem::core::validation::ValidatedForm;
use pakem::prelude::*;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email(message = "Format email tidak valid"))]
    pub email: String,
    #[validate(length(min = 6, message = "Password minimal 6 karakter"))]
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 2, message = "Nama minimal 2 karakter"))]
    pub name: String,
    #[validate(email(message = "Format email tidak valid"))]
    pub email: String,
    #[validate(length(min = 6, message = "Password minimal 6 karakter"))]
    pub password: String,
    pub password_confirmation: String,
}

pub struct AuthController;

impl AuthController {
    pub async fn show_login(req: Request) -> Response {
        if let Some(res) = req.redirect_if_authenticated("/contacts").await {
            return res;
        }
        View::make("auth.login")
            .with("title", "Masuk — KontakManajer")
            .render(req)
            .await
            .into_response()
    }

    pub async fn login(req: Request, form: ValidatedForm<LoginRequest>) -> Response {
        let f = &form.0;
        let found = ContactUser::native(req.db())
            .where_col(ContactUser::EMAIL.eq(f.email.trim().to_lowercase()))
            .first()
            .await;

        if let Ok(Some(user)) = found {
            if Auth::verify(&f.password, &user.password) {
                let auth_user = AuthUser::with_name(
                    user.id,
                    user.name.clone(),
                    user.email.clone(),
                    user.role.clone(),
                    vec![],
                    24,
                );
                let _ = Auth::login(&req.session, auth_user).await;
                return req
                    .redirect("/contacts")
                    .with_success("Selamat datang kembali di KontakManajer!")
                    .go(&req)
                    .await;
            }
        }

        req.redirect("/login")
            .with_error("Email atau password salah.")
            .go(&req)
            .await
    }

    pub async fn show_register(req: Request) -> Response {
        if let Some(res) = req.redirect_if_authenticated("/contacts").await {
            return res;
        }
        View::make("auth.register")
            .with("title", "Daftar Akun — KontakManajer")
            .render(req)
            .await
            .into_response()
    }

    pub async fn register(req: Request, form: ValidatedForm<RegisterRequest>) -> Response {
        let f = &form.0;
        if f.password != f.password_confirmation {
            return req
                .redirect("/register")
                .with_error("Konfirmasi password tidak cocok.")
                .go(&req)
                .await;
        }

        let email = f.email.trim().to_lowercase();
        let existing = ContactUser::native(req.db())
            .where_col(ContactUser::EMAIL.eq(email.clone()))
            .first()
            .await;

        if let Ok(Some(_)) = existing {
            return req
                .redirect("/register")
                .with_error("Email sudah terdaftar.")
                .go(&req)
                .await;
        }

        let new_user = ContactUser {
            id: 0,
            name: f.name.trim().to_string(),
            email,
            password: Auth::make_hash(&f.password),
            role: "user".to_string(),
        };

        if new_user.save(req.db()).await.is_ok() {
            return req
                .redirect("/login")
                .with_success("Akun berhasil dibuat! Silakan masuk.")
                .go(&req)
                .await;
        }

        req.redirect("/register")
            .with_error("Gagal membuat akun.")
            .go(&req)
            .await
    }

    pub async fn logout(req: Request) -> Response {
        Auth::logout(&req.session).await;
        req.redirect("/login")
            .with_info("Anda telah keluar dari sesi.")
            .go(&req)
            .await
    }
}
