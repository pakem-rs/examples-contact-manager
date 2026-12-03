mod app;
mod routes;

use app::models::{Contact, ContactUser};
use pakem::core::auth::Auth;
use pakem::database::connection::DatabasePool;
use pakem::prelude::*;

async fn init_database() -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("storage/app/public/avatars")?;
    std::fs::create_dir_all("storage/logs")?;

    let pool = DatabasePool::connect("sqlite://contact_manager.sqlite?mode=rwc").await?;

    pakem::sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE,
            password TEXT NOT NULL,
            role TEXT NOT NULL DEFAULT 'user',
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
            deleted_at TEXT NULL
        )",
    )
    .execute(&pool.pool)
    .await?;

    pakem::sqlx::query(
        "CREATE TABLE IF NOT EXISTS contacts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            phone TEXT NOT NULL DEFAULT '-',
            company TEXT NOT NULL DEFAULT '-',
            category TEXT NOT NULL DEFAULT 'Kerja',
            gender TEXT NOT NULL DEFAULT 'Lainnya',
            birthday TEXT NOT NULL DEFAULT '',
            is_favorite INTEGER NOT NULL DEFAULT 0,
            priority INTEGER NOT NULL DEFAULT 3,
            badge_color TEXT NOT NULL DEFAULT '#4f46e5',
            tags TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            avatar TEXT NOT NULL DEFAULT '',
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .execute(&pool.pool)
    .await?;

    let demo_exists = ContactUser::native(&pool)
        .where_col(ContactUser::EMAIL.eq("demo@pakem.my.id"))
        .first()
        .await?;

    if demo_exists.is_none() {
        let uid = ContactUser {
            id: 0,
            name: "Batik Pekalongan".to_string(),
            email: "demo@pakem.my.id".to_string(),
            password: Auth::make_hash("password123"),
            role: "user".to_string(),
        }
        .save(&pool)
        .await?;

        let sample = Contact {
            id: 0,
            user_id: uid,
            name: "Raka Pradipta".to_string(),
            email: "raka@pakem.my.id".to_string(),
            phone: "+62 812-3456-7890".to_string(),
            company: "Studio Canting Digital".to_string(),
            category: "Kerja".to_string(),
            gender: "Laki-laki".to_string(),
            birthday: "1996-08-17".to_string(),
            is_favorite: 1,
            priority: 5,
            badge_color: "#4f46e5".to_string(),
            tags: "rust, architect, pekalongan".to_string(),
            notes: "Lead maintainer Pakem Framework & Pakem ORM.".to_string(),
            avatar: String::new(),
            created_at: None,
        };
        let _ = sample.save(&pool).await;
    }

    Ok(())
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    if let Err(e) = init_database().await {
        eprintln!("Gagal menginisialisasi database KontakManajer: {}", e);
        std::process::exit(1);
    }

    let _log_guard = pakem::core::logging::init();

    let web = routes::web::register();

    println!("✨ KontakManajer (pakem-contact-manager)");
    println!("🚀 Buka browser: http://127.0.0.1:8080");
    println!("🔑 Akun Demo   : demo@pakem.my.id / password123");

    Application::new()
        .with_web(web)
        .serve("127.0.0.1:8080")
        .await;
}
