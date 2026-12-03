use crate::app::models::Contact;
use axum::response::{IntoResponse, Response};
use pakem::core::upload::PakemMultipart;
use pakem::prelude::*;

pub struct ContactController;

fn current_user_id(req: &Request) -> Option<i64> {
    req.user().and_then(|u| u.sub.parse::<i64>().ok())
}

fn multipart_str(multipart: &PakemMultipart, key: &str, default: &str) -> String {
    multipart
        .input(key)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default.to_string())
}

impl ContactController {
    pub async fn index(req: Request) -> impl IntoResponse {
        let Some(uid) = current_user_id(&req) else {
            return req.redirect("/login").go(&req).await;
        };

        let search = req.query_val("q").unwrap_or_default().trim().to_string();
        let category = req
            .query_val("category")
            .unwrap_or_default()
            .trim()
            .to_string();
        let only_fav = req.query_val("favorite").as_deref() == Some("1");

        let all_contacts = Contact::native(req.db())
            .where_col(Contact::USER_ID.eq(uid))
            .order_col(Contact::IS_FAVORITE.desc())
            .order_col(Contact::ID.desc())
            .get()
            .await
            .unwrap_or_default();

        let total_count = all_contacts.len();
        let favorite_count = all_contacts.iter().filter(|c| c.is_favorite == 1).count();
        let work_count = all_contacts
            .iter()
            .filter(|c| c.category == "Kerja" || c.category == "Klien")
            .count();

        let search_lower = search.to_lowercase();
        let contacts: Vec<Contact> = all_contacts
            .into_iter()
            .filter(|c| {
                let match_search = search_lower.is_empty()
                    || c.name.to_lowercase().contains(&search_lower)
                    || c.email.to_lowercase().contains(&search_lower)
                    || c.phone.to_lowercase().contains(&search_lower)
                    || c.company.to_lowercase().contains(&search_lower)
                    || c.tags.to_lowercase().contains(&search_lower);

                let match_cat = category.is_empty() || category == "Semua" || c.category == category;
                let match_fav = !only_fav || c.is_favorite == 1;
                match_search && match_cat && match_fav
            })
            .collect();

        View::make("contacts.index")
            .with("title", "Daftar Kontak — KontakManajer")
            .with("contacts", contacts)
            .with("total_count", total_count)
            .with("favorite_count", favorite_count)
            .with("work_count", work_count)
            .with("search", search)
            .with("category", category)
            .with("only_fav", only_fav)
            .render(req)
            .await
            .into_response()
    }

    pub async fn create(req: Request) -> impl IntoResponse {
        let mut contact = Contact::default();
        contact.category = "Kerja".to_string();
        contact.gender = "Laki-laki".to_string();
        contact.priority = 3;
        contact.badge_color = "#4f46e5".to_string();

        View::make("contacts.form")
            .with("title", "Tambah Kontak Baru — KontakManajer")
            .with("is_edit", false)
            .with("form_action", "/contacts")
            .with("avatar_preview", "https://ui-avatars.com/api/?name=Kontak&background=4f46e5&color=fff")
            .with("contact", contact)
            .render(req)
            .await
    }

    pub async fn store(req: Request, multipart: PakemMultipart) -> Response {
        let Some(uid) = current_user_id(&req) else {
            return req.redirect("/login").go(&req).await;
        };

        let name = multipart_str(&multipart, "name", "");
        let email = multipart_str(&multipart, "email", "");
        if name.is_empty() || email.is_empty() {
            return req
                .redirect("/contacts/create")
                .with_error("Nama dan Email wajib diisi.")
                .go(&req)
                .await;
        }

        let mut avatar_url = String::new();
        if let Some(file) = multipart.file("avatar") {
            if !file.is_image() {
                return req
                    .redirect("/contacts/create")
                    .with_error("File avatar harus berupa gambar (PNG, JPG, WEBP, GIF).")
                    .go(&req)
                    .await;
            }
            if file.size() > 2 * 1024 * 1024 {
                return req
                    .redirect("/contacts/create")
                    .with_error("Ukuran gambar maksimal 2 MB.")
                    .go(&req)
                    .await;
            }
            let resized = file.clone().thumbnail(300, 300);
            if let Ok(stored_path) = resized.store(&req, "avatars").await {
                avatar_url = format!("/storage/{}", stored_path);
            }
        }

        let priority = multipart_str(&multipart, "priority", "3")
            .parse::<i64>()
            .unwrap_or(3)
            .clamp(1, 5);
        let is_favorite = if multipart.input("is_favorite").is_some() { 1 } else { 0 };

        let contact = Contact {
            id: 0,
            user_id: uid,
            name,
            email,
            phone: multipart_str(&multipart, "phone", "-"),
            company: multipart_str(&multipart, "company", "-"),
            category: multipart_str(&multipart, "category", "Lainnya"),
            gender: multipart_str(&multipart, "gender", "Lainnya"),
            birthday: multipart_str(&multipart, "birthday", ""),
            is_favorite,
            priority,
            badge_color: multipart_str(&multipart, "badge_color", "#4f46e5"),
            tags: multipart_str(&multipart, "tags", ""),
            notes: multipart_str(&multipart, "notes", ""),
            avatar: avatar_url,
            created_at: None,
        };

        if contact.save(req.db()).await.is_ok() {
            return req
                .redirect("/contacts")
                .with_success("Kontak baru berhasil disimpan!")
                .go(&req)
                .await;
        }

        req.redirect("/contacts/create")
            .with_error("Gagal menyimpan kontak.")
            .go(&req)
            .await
    }

    pub async fn edit(req: Request) -> Response {
        let Some(uid) = current_user_id(&req) else {
            return req.redirect("/login").go(&req).await;
        };
        let Ok(id) = req.id_or_fail() else {
            return req
                .redirect("/contacts")
                .with_error("ID kontak tidak valid.")
                .go(&req)
                .await;
        };

        let found = Contact::native(req.db())
            .where_col(Contact::ID.eq(id))
            .where_col(Contact::USER_ID.eq(uid))
            .first()
            .await;

        let Ok(Some(contact)) = found else {
            return req
                .redirect("/contacts")
                .with_error("Kontak tidak ditemukan.")
                .go(&req)
                .await;
        };

        let form_action = format!("/contacts/{}", contact.id);
        let avatar_preview = if contact.avatar.is_empty() {
            "https://ui-avatars.com/api/?name=Kontak&background=4f46e5&color=fff".to_string()
        } else {
            contact.avatar.clone()
        };

        View::make("contacts.form")
            .with("title", format!("Edit {} — KontakManajer", contact.name))
            .with("is_edit", true)
            .with("form_action", form_action)
            .with("avatar_preview", avatar_preview)
            .with("contact", contact)
            .render(req)
            .await
            .into_response()
    }

    pub async fn update(req: Request, multipart: PakemMultipart) -> Response {
        let Some(uid) = current_user_id(&req) else {
            return req.redirect("/login").go(&req).await;
        };
        let Ok(id) = req.id_or_fail() else {
            return req
                .redirect("/contacts")
                .with_error("ID kontak tidak valid.")
                .go(&req)
                .await;
        };

        let Ok(Some(existing)) = Contact::native(req.db())
            .where_col(Contact::ID.eq(id))
            .where_col(Contact::USER_ID.eq(uid))
            .first()
            .await
        else {
            return req
                .redirect("/contacts")
                .with_error("Kontak tidak ditemukan.")
                .go(&req)
                .await;
        };

        let name = multipart_str(&multipart, "name", &existing.name);
        let email = multipart_str(&multipart, "email", &existing.email);

        let mut avatar_url = existing.avatar.clone();
        if let Some(file) = multipart.file("avatar") {
            if !file.is_image() {
                return req
                    .redirect(&format!("/contacts/{}/edit", id))
                    .with_error("File avatar harus berupa gambar.")
                    .go(&req)
                    .await;
            }
            let resized = file.clone().thumbnail(300, 300);
            if let Ok(stored_path) = resized.store(&req, "avatars").await {
                avatar_url = format!("/storage/{}", stored_path);
            }
        }

        let priority = multipart_str(&multipart, "priority", &existing.priority.to_string())
            .parse::<i64>()
            .unwrap_or(existing.priority)
            .clamp(1, 5);
        let is_favorite = if multipart.input("is_favorite").is_some() { 1 } else { 0 };

        let res = pakem::sqlx::query(
            "UPDATE contacts SET
                name = ?, email = ?, phone = ?, company = ?, category = ?,
                gender = ?, birthday = ?, is_favorite = ?, priority = ?,
                badge_color = ?, tags = ?, notes = ?, avatar = ?
             WHERE id = ? AND user_id = ?",
        )
        .bind(name)
        .bind(email)
        .bind(multipart_str(&multipart, "phone", "-"))
        .bind(multipart_str(&multipart, "company", "-"))
        .bind(multipart_str(&multipart, "category", &existing.category))
        .bind(multipart_str(&multipart, "gender", &existing.gender))
        .bind(multipart_str(&multipart, "birthday", ""))
        .bind(is_favorite)
        .bind(priority)
        .bind(multipart_str(&multipart, "badge_color", &existing.badge_color))
        .bind(multipart_str(&multipart, "tags", ""))
        .bind(multipart_str(&multipart, "notes", ""))
        .bind(avatar_url)
        .bind(id)
        .bind(uid)
        .execute(&req.db().pool)
        .await;

        if res.is_ok() {
            return req
                .redirect("/contacts")
                .with_success("Perubahan kontak berhasil disimpan!")
                .go(&req)
                .await;
        }

        req.redirect(&format!("/contacts/{}/edit", id))
            .with_error("Gagal memperbarui kontak.")
            .go(&req)
            .await
    }

    pub async fn destroy(req: Request) -> Response {
        let Some(uid) = current_user_id(&req) else {
            return req.redirect("/login").go(&req).await;
        };
        let Ok(id) = req.id_or_fail() else {
            return req.redirect("/contacts").go(&req).await;
        };

        let _ = pakem::sqlx::query("DELETE FROM contacts WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(uid)
            .execute(&req.db().pool)
            .await;

        req.redirect("/contacts")
            .with_info("Kontak telah dihapus.")
            .go(&req)
            .await
    }
}
