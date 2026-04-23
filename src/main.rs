// main.rs — Entry point API BPJS FKTP
// Konversi lengkap dari conf.php + index.php ke Rust / Actix-web

mod config;
mod db;
mod handlers;
mod middleware;
mod jwt;
mod sanitize;

use actix_web::{get, middleware as actix_middleware, web, App, HttpResponse, HttpServer};
use sqlx::mysql::MySqlPoolOptions;

#[get("/")]
async fn index(pool: web::Data<sqlx::MySqlPool>) -> HttpResponse {
    let instansi = sqlx::query_scalar::<sqlx::MySql, String>("SELECT COALESCE(nama_instansi,'') FROM setting LIMIT 1")
        .fetch_optional(pool.get_ref())
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| "Rumah Sakit".into());

    let now = chrono::Local::now();
    let body = format!(
        "Selamat Datang di Web Service Antrean BPJS Mobile JKN FKTL {} {}\n\n\
        Cara Menggunakan Web Service Antrean BPJS Mobile JKN FKTL :\n\
        1. Mengambil Token (GET: /auth)\n\
        2. Status Antrean Poli (POST: /statusantrean)\n\
        3. Mengambil Antrean Poli (POST: /ambilantrean)\n\
        4. Checkin Poli (POST: /checkinantrean)\n\
        5. Membatalkan Antrean (POST: /batalantrean)\n\
        6. Sisa Antrean Poli (POST: /sisaantrean)\n\
        7. Jadwal Operasi RS (POST: /jadwaloperasirs)\n\
        8. Jadwal Operasi Pasien (POST: /jadwaloperasipasien)\n\
        9. Pasien Baru (POST: /pasienbaru)\n\
        10. Ambil Antrean Farmasi (POST: /ambilantreanfarmasi)\n\
        11. Status Antrean Farmasi (POST: /statusantreanfarmasi)",
        instansi,
        now.format("%Y")
    );

    HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .body(body)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let db_cfg = config::DbConfig::from_env();
    let conn_str = db_cfg.connection_string();

    println!(
        "Menghubungkan ke database: {}@{}/{}",
        db_cfg.user, db_cfg.host, db_cfg.name
    );

    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&conn_str)
        .await
        .expect("Gagal koneksi ke database MySQL");

    let pool_data = web::Data::new(pool);

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let addr = format!("{}:{}", host, port);

    println!("Server berjalan di http://{}", addr);

    HttpServer::new(move || {
        App::new()
            .app_data(pool_data.clone())
            .wrap(
                actix_middleware::DefaultHeaders::new()
                    .add(("Access-Control-Allow-Origin", "*"))
                    .add(("Access-Control-Allow-Methods", "POST, GET, PUT"))
                    .add((
                        "Access-Control-Allow-Headers",
                        "Content-Type, Access-Control-Allow-Headers, Authorization, X-Requested-With",
                    ))
                    .add(("Content-Type", "application/json"))
                    .add(("X-Robots-Tag", "noindex")),
            )
            .service(index)
            .service(handlers::auth::auth)
            .service(handlers::antrean::antrean_status)
            .service(handlers::antrean::antrean_sisa_peserta)
            .service(handlers::antrean::antrean_post)
            .service(handlers::antrean::antrean_batal)
            .service(handlers::jadwal::jadwal_poli)
            .service(handlers::peserta::peserta_post)
            // FKTL Endpoints (Primary for Mobile JKN)
            .service(handlers::fktl::status_antrean)
            .service(handlers::fktl::ambil_antrean)
            .service(handlers::fktl::checkin_antrean)
            .service(handlers::fktl::batal_antrean)
            .service(handlers::fktl::sisa_antrean)
            .service(handlers::fktl::jadwal_operasi_rs)
            .service(handlers::fktl::jadwal_operasi_pasien)
            .service(handlers::fktl::pasien_baru)
            .service(handlers::fktl::ambil_antrean_farmasi)
            .service(handlers::fktl::status_antrean_farmasi)
    })
    .bind(&addr)?
    .run()
    .await
}
