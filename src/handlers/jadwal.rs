// handlers/jadwal.rs
// Endpoint jadwal: GET poli

use actix_web::{get, web, HttpRequest, HttpResponse};
use serde_json::json;
use sqlx::MySqlPool;

use crate::config::{err_response, hari_indo, is_valid_date, ok_response, valid_teks_len};
use crate::db;
use crate::middleware::check_auth;

#[get("/jadwal/poli/{kodepoli}/{tanggal}")]
pub async fn jadwal_poli(
    req: HttpRequest,
    path: web::Path<(String, String)>,
    pool: web::Data<MySqlPool>,
) -> HttpResponse {
    let (kodepoli, tanggal) = path.into_inner();

    if let Err(resp) = check_auth(&req, &pool).await {
        return resp;
    }

    let kodepoli = valid_teks_len(&kodepoli, 20);
    let tanggal = valid_teks_len(&tanggal, 20);

    if !is_valid_date(&tanggal) {
        return HttpResponse::Ok().json(err_response(
            "Format Tanggal Tidak Sesuai, format yang benar adalah yyyy-mm-dd",
            201,
        ));
    }

    let hari = hari_indo(&tanggal);

    match db::get_jadwal_poli_list(pool.get_ref(), &kodepoli, hari).await {
        Ok(schedules) => {
            if schedules.is_empty() {
                HttpResponse::Ok().json(err_response("Jadwal Tidak Ditemukan", 201))
            } else {
                HttpResponse::Ok().json(ok_response(json!(schedules)))
            }
        }
        Err(_) => HttpResponse::Ok().json(err_response("Gagal mengambil jadwal", 201)),
    }
}
