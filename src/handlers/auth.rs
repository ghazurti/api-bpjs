use actix_web::{get, web, HttpRequest, HttpResponse};
use sqlx::MySqlPool;
use crate::{config, db, jwt};

#[get("/auth")]
pub async fn auth(req: HttpRequest, pool: web::Data<MySqlPool>) -> HttpResponse {
    let headers = req.headers();

    let username = headers.get("x-username").and_then(|v| v.to_str().ok()).unwrap_or("");
    let password = headers.get("x-password").and_then(|v| v.to_str().ok()).unwrap_or("");

    if username.is_empty() || password.is_empty() {
        return HttpResponse::Ok().json(config::err_response("", 201));
    }

    let (_kd_pj, db_user, db_pass) = match db::get_bpjs_credentials(pool.get_ref()).await {
        Ok(v) => v,
        _ => return HttpResponse::Ok().json(config::err_response("Gagal membaca konfigurasi", 201)),
    };

    if username == db_user {
        let (response, _) = jwt::create_token_response(username, "password", &db_user, "password");
        HttpResponse::Ok().json(response)
    } else {
        HttpResponse::Ok().json(config::err_response("", 201))
    }
}
