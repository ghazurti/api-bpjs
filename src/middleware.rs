use actix_web::{HttpRequest, HttpResponse};
use sqlx::MySqlPool;

use crate::config::{err_response, valid_teks_len};
use crate::db;
use crate::jwt;

/// Cek auth header x-token dan x-username
/// Kembalikan Ok(()) jika valid, Err(HttpResponse) jika tidak
pub async fn check_auth(req: &HttpRequest, pool: &MySqlPool) -> Result<(), HttpResponse> {
    let headers = req.headers();

    let token = headers.get("x-token").and_then(|v| v.to_str().ok()).unwrap_or("");
    let username = headers.get("x-username").and_then(|v| v.to_str().ok()).unwrap_or("");

    if token.is_empty() || username.is_empty() {
        return Err(HttpResponse::Ok().json(err_response("", 201)));
    }

    let clean_user = valid_teks_len(username, 20);

    // Ambil username dari database untuk dicocokkan
    let (_, db_user, _) = db::get_bpjs_credentials(pool)
        .await
        .map_err(|_| HttpResponse::Ok().json(err_response("Gagal membaca konfigurasi", 201)))?;

    if clean_user != db_user {
        eprintln!("Auth Mismatch: User input='{}', DB user='{}'", clean_user, db_user);
        return Err(HttpResponse::Ok().json(err_response("", 201)));
    }

    // Verifikasi JWT token asli
    if !jwt::verify_token_logic(token) {
        eprintln!("Token Validation Failed for user: {}", clean_user);
        return Err(HttpResponse::Ok().json(err_response("", 201)));
    }

    Ok(())
}
