// handlers/peserta.rs
// Endpoint POST /peserta — daftarkan pasien baru

use actix_web::{post, web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

use crate::config::{
    err_response, has_injection, is_valid_date, ok_response,
};
use crate::db;
use crate::middleware::check_auth;

#[derive(Deserialize)]
pub struct PesertaBody {
    pub nomorkartu: Option<String>,
    pub nik: Option<String>,
    pub nomorkk: Option<String>,
    pub nama: Option<String>,
    pub jeniskelamin: Option<String>,
    pub tanggallahir: Option<String>,
    pub alamat: Option<String>,
    pub kodeprop: Option<String>,
    pub namaprop: Option<String>,
    pub kodedati2: Option<String>,
    pub namadati2: Option<String>,
    pub kodekec: Option<String>,
    pub namakec: Option<String>,
    pub kodekel: Option<String>,
    pub namakel: Option<String>,
    pub rw: Option<String>,
    pub rt: Option<String>,
}

#[post("/peserta")]
pub async fn peserta_post(
    req: HttpRequest,
    body: web::Json<PesertaBody>,
    pool: web::Data<MySqlPool>,
) -> HttpResponse {
    if let Err(resp) = check_auth(&req, &pool).await {
        return resp;
    }

    macro_rules! required {
        ($field:expr, $msg:expr) => {
            match &$field {
                None => return HttpResponse::Ok().json(err_response($msg, 201)),
                Some(v) if v.is_empty() => return HttpResponse::Ok().json(err_response($msg, 201)),
                Some(v) => v.clone(),
            }
        };
    }

    let nomorkartu = required!(body.nomorkartu, "Nomor kartu Tidak Boleh Kosong");
    let nik = required!(body.nik, "NIK tidak boleh kosong");
    let nomorkk = required!(body.nomorkk, "Nomor KK tidak boleh kosong");
    let nama = required!(body.nama, "Nama tidak boleh kosong");
    let jeniskelamin = required!(body.jeniskelamin, "Jenis Kelamin tidak boleh kosong");
    let tanggallahir = required!(body.tanggallahir, "Tanggal Lahir tidak boleh kosong");
    let alamat = required!(body.alamat, "Alamat tidak boleh kosong");
    let kodeprop = required!(body.kodeprop, "Kode Propinsi tidak boleh kosong");
    let namaprop = required!(body.namaprop, "Nama Propinsi tidak boleh kosong");
    let kodedati2 = required!(body.kodedati2, "Kode Dati II tidak boleh kosong");
    let namadati2 = required!(body.namadati2, "Nama Dati II tidak boleh kosong");
    let kodekec = required!(body.kodekec, "Kode Kecamatan tidak boleh kosong");
    let namakec = required!(body.namakec, "Nama Kecamatan tidak boleh kosong");
    let kodekel = required!(body.kodekel, "Kode Kelurahan tidak boleh kosong");
    let namakel = required!(body.namakel, "Nama Kelurahan tidak boleh kosong");
    let rw = body.rw.clone().unwrap_or_default();
    let rt = body.rt.clone().unwrap_or_default();

    if has_injection(&nama) { return HttpResponse::Ok().json(err_response("Format Nama salah", 201)); }
    if !is_valid_date(&tanggallahir) { return HttpResponse::Ok().json(err_response("Format Tanggal Lahir tidak sesuai", 201)); }

    // Cek pasien sudah ada
    let already = match db::cek_pasien_detail(pool.get_ref(), &nik, &nomorkartu).await {
        Ok(Some(_)) => true,
        _ => false,
    };
    if already {
        return HttpResponse::Ok().json(err_response("Data Pasien sudah ada !", 201));
    }

    let norm = db::generate_norm_aligned(pool.get_ref()).await;

    match db::insert_pasien_aligned(
        pool.get_ref(), &norm, &nomorkartu, &nik, &nomorkk, &nama, &jeniskelamin, &tanggallahir, &alamat,
        &kodeprop, &namaprop, &kodedati2, &namadati2, &kodekec, &namakec, &kodekel, &namakel, &rw, &rt
    ).await {
        Ok(_) => HttpResponse::Ok().json(ok_response(json!({ "norm": norm }))),
        Err(_) => HttpResponse::Ok().json(err_response("Gagal mendaftarkan pasien, hubungi Administrator", 401)),
    }
}
