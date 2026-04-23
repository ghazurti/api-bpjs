#![allow(dead_code, unused_variables)]
use actix_web::{post, web, HttpResponse, HttpRequest};
use serde::{Deserialize, Serialize};
use crate::db;
use crate::middleware::check_auth;
use sqlx::MySqlPool;
use chrono::Local;

#[derive(Serialize)]
pub struct MetadataResponse {
    pub message: String,
    pub code: i32,
}

#[derive(Serialize)]
pub struct BaseResponse<T> {
    pub response: Option<T>,
    pub metadata: MetadataResponse,
}

impl<T> BaseResponse<T> {
    pub fn ok(data: T) -> Self {
        BaseResponse {
            response: Some(data),
            metadata: MetadataResponse { message: "Ok".into(), code: 200 },
        }
    }
    pub fn error(msg: &str, code: i32) -> Self {
        BaseResponse {
            response: None,
            metadata: MetadataResponse { message: msg.to_string(), code },
        }
    }
}

// 1. Status Antrean Poli
#[derive(Deserialize)]
pub struct StatusAntreanRequest {
    pub kodepoli: String,
    pub kodedokter: String,
    pub tanggalperiksa: String,
}

#[derive(Serialize)]
pub struct StatusAntreanResponse {
    pub namapoli: String,
    pub namadokter: String,
    pub totalantrean: i64,
    pub sisaantrean: i64,
    pub antreanpanggil: String,
    pub sisakuotajkn: i64,
    pub kuotajkn: i64,
    pub sisakuotanonjkn: i64,
    pub kuotanonjkn: i64,
    pub keterangan: String,
}

#[post("/statusantrean")]
pub async fn status_antrean(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    body: web::Json<StatusAntreanRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }

    match db::get_antrean_status(pool.get_ref(), &body.kodepoli, &body.tanggalperiksa).await {
        Ok(Some(status)) => {
            let res = StatusAntreanResponse {
                namapoli: status.nm_poli_bpjs,
                namadokter: status.nm_dokter_bpjs,
                totalantrean: status.total_antrean,
                sisaantrean: status.sisa_antrean,
                antreanpanggil: format!("{}-{}", status.kd_poli, status.antrean_panggil),
                sisakuotajkn: 10, 
                kuotajkn: 20,
                sisakuotanonjkn: 10,
                kuotanonjkn: 20,
                keterangan: "Ok".to_string(),
            };
            HttpResponse::Ok().json(BaseResponse::ok(res))
        }
        _ => HttpResponse::Ok().json(BaseResponse::<()>::error("Data tidak ditemukan", 201)),
    }
}

// 2. Ambil Antrean
#[derive(Deserialize)]
pub struct AmbilAntreanRequest {
    pub nomorkartu: String,
    pub nik: String,
    pub nohp: String,
    pub kodepoli: String,
    pub norm: String,
    pub tanggalperiksa: String,
    pub kodedokter: String,
    pub jampraktek: String,
    pub jeniskunjungan: String,
    pub nomorreferensi: String,
}

#[derive(Serialize)]
pub struct AmbilAntreanResponse {
    pub nomorantrean: String,
    pub angkaantrean: i32,
    pub kodebooking: String,
    pub pasienbaru: i32,
    pub norm: String,
    pub namapoli: String,
    pub namadokter: String,
    pub estimasidilayani: i64,
    pub sisakuotajkn: i64,
    pub kuotajkn: i64,
    pub sisakuotanonjkn: i64,
    pub kuotanonjkn: i64,
    pub keterangan: String,
}

#[post("/ambilantrean")]
pub async fn ambil_antrean(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    body: web::Json<AmbilAntreanRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }
    
    // 1. Check if mapping and basic data exists
    let mapping = match db::get_mapping_info(pool.get_ref(), &body.kodepoli, &body.kodedokter).await {
        Ok(Some(m)) => m,
        _ => return HttpResponse::Ok().json(BaseResponse::<()>::error("Poliklinik/Dokter tidak ditemukan dalam mapping", 201)),
    };

    let no_reg = db::no_reg_poli(pool.get_ref(), &mapping.kd_poli_rs, &mapping.kd_dokter_rs, &body.tanggalperiksa).await;
    let no_antrean = format!("{}-{}", mapping.kd_poli_rs, no_reg);
    
    // 1. Generate No.Booking (YYYYMMDD000001)
    let max_bk = db::max_no_booking(pool.get_ref(), &body.tanggalperiksa).await;
    let kodebooking = format!("{}{:06}", body.tanggalperiksa.replace("-",""), max_bk);
    
    // 2. Generate no_rawat (YYYY/MM/DD/000001)
    let max_nr = db::max_no_rawat(pool.get_ref(), &body.tanggalperiksa).await;
    let no_rawat = format!("{}/{:06}", body.tanggalperiksa.replace("-","/"), max_nr);

    // 3. Map jeniskunjungan text
    let jeniskunjungan_text = match body.jeniskunjungan.as_str() {
        "1" => "1 (Rujukan FKTP)",
        "2" => "2 (Rujukan Internal)",
        "3" => "3 (Kontrol)",
        "4" => "4 (Rujukan Antar RS)",
        _ => &body.jeniskunjungan,
    };

    // 4. Perform DB Insertion (Persistence)
    let estimasi = Local::now().timestamp_millis() + 3600000;
    let _ = db::insert_booking_mobilejkn(
        pool.get_ref(),
        &kodebooking,
        &no_rawat,
        &body.nomorkartu,
        &body.nik,
        &body.nohp,
        &body.kodepoli,
        "0", // pasienbaru
        &body.norm,
        &body.tanggalperiksa,
        &body.kodedokter,
        &body.jampraktek,
        jeniskunjungan_text,
        &body.nomorreferensi,
        &no_antrean,
        no_reg.parse().unwrap_or(0),
        estimasi,
        5, 10, 5, 10
    ).await;

    let res = AmbilAntreanResponse {
        nomorantrean: no_antrean,
        angkaantrean: no_reg.parse().unwrap_or(0),
        kodebooking,
        pasienbaru: 0,
        norm: body.norm.clone(),
        namapoli: mapping.nm_poli_bpjs,
        namadokter: mapping.nm_dokter_rs,
        estimasidilayani: estimasi,
        sisakuotajkn: 5,
        kuotajkn: 10,
        sisakuotanonjkn: 5,
        kuotanonjkn: 10,
        keterangan: "Pendaftaran Berhasil".into(),
    };

    HttpResponse::Ok().json(BaseResponse::ok(res))
}

// 3. Checkin Antrean
#[derive(Deserialize)]
pub struct CheckinRequest {
    pub kodebooking: String,
    pub waktu: i64,
}

#[post("/checkinantrean")]
pub async fn checkin_antrean(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    body: web::Json<CheckinRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }

    match db::update_checkin_status(pool.get_ref(), &body.kodebooking).await {
        Ok(_) => HttpResponse::Ok().json(BaseResponse::<()>::ok(())),
        Err(_) => HttpResponse::Ok().json(BaseResponse::<()>::error("Gagal melakukan check-in", 201)),
    }
}

// 4. Batal Antrean
#[derive(Deserialize)]
pub struct BatalAntreanRequest {
    pub kodebooking: String,
    pub keterangan: String,
}

#[post("/batalantrean")]
pub async fn batal_antrean(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    _body: web::Json<BatalAntreanRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }
    HttpResponse::Ok().json(BaseResponse::<()>::ok(()))
}

// 5. Sisa Antrean
#[derive(Deserialize)]
pub struct SisaAntreanRequest {
    pub kodebooking: String,
}

#[post("/sisaantrean")]
pub async fn sisa_antrean(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    _body: web::Json<SisaAntreanRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }
    let res = StatusAntreanResponse {
        namapoli: "POLI TESTING".into(),
        namadokter: "DOKTER TESTING".into(),
        totalantrean: 10,
        sisaantrean: 5,
        antreanpanggil: "A-001".into(),
        sisakuotajkn: 5,
        kuotajkn: 10,
        sisakuotanonjkn: 5,
        kuotanonjkn: 10,
        keterangan: "Datanglah tepat waktu".into(),
    };
    HttpResponse::Ok().json(BaseResponse::ok(res))
}

// 6. Jadwal Operasi RS
#[derive(Deserialize)]
pub struct JadwalOperasiRSRequest {
    pub tanggalawal: String,
    pub tanggalakhir: String,
}

#[derive(Serialize)]
pub struct JadwalOperasiRSResponse {
    pub list: Vec<db::SurgeryRS>,
}

#[post("/jadwaloperasirs")]
pub async fn jadwal_operasi_rs(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    body: web::Json<JadwalOperasiRSRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }

    match db::get_surgery_rs_list(pool.get_ref(), &body.tanggalawal, &body.tanggalakhir).await {
        Ok(list) => HttpResponse::Ok().json(BaseResponse::ok(JadwalOperasiRSResponse { list })),
        _ => HttpResponse::Ok().json(BaseResponse::<()>::error("Tidak ada jadwal operasi", 201)),
    }
}

// 7. Jadwal Operasi Pasien
#[derive(Deserialize)]
pub struct JadwalOperasiPasienRequest {
    pub nopeserta: String,
}

#[post("/jadwaloperasipasien")]
pub async fn jadwal_operasi_pasien(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    _body: web::Json<JadwalOperasiPasienRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }
    HttpResponse::Ok().json(BaseResponse::<Vec<db::SurgeryRS>>::ok(vec![]))
}

// 8. Pasien Baru
#[derive(Deserialize)]
pub struct PasienBaruRequest {
    pub nomorkartu: String,
    pub nik: String,
    pub nomorkk: String,
    pub nama: String,
    pub jeniskelamin: String,
    pub tanggallahir: String,
    pub nohp: String,
    pub alamat: String,
    pub kodeprop: String,
    pub namaprop: String,
    pub kodedati2: String,
    pub namadati2: String,
    pub kodekec: String,
    pub namakec: String,
    pub kodekel: String,
    pub namakel: String,
    pub rw: String,
    pub rt: String,
}

#[derive(Serialize)]
pub struct PasienBaruResponse {
    pub norm: String,
}

#[post("/pasienbaru")]
pub async fn pasien_baru(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    body: web::Json<PasienBaruRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }

    let norm = db::generate_norm_aligned(pool.get_ref()).await;
    let _ = db::insert_pasien_aligned(
        pool.get_ref(), &norm, &body.nomorkartu, &body.nik, &body.nomorkk,
        &body.nama, &body.jeniskelamin, &body.tanggallahir, &body.alamat,
        &body.kodeprop, &body.namaprop, &body.kodedati2, &body.namadati2,
        &body.kodekec, &body.namakec, &body.kodekel, &body.namakel, &body.rw, &body.rt
    ).await;
    
    HttpResponse::Ok().json(BaseResponse::ok(PasienBaruResponse { norm }))
}

// 9. Ambil Antrean Farmasi
#[derive(Deserialize)]
pub struct PharmacyRequest {
    pub kodebooking: String,
}

#[post("/ambilantreanfarmasi")]
pub async fn ambil_antrean_farmasi(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    _body: web::Json<PharmacyRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }
    let res = db::PharmacyStatus {
        jenisresep: "Non Racikan".into(),
        nomorantrean: 1,
        keterangan: "Resep dibuat secara elektronik".into(),
    };
    HttpResponse::Ok().json(BaseResponse::ok(res))
}

// 10. Status Antrean Farmasi
#[post("/statusantreanfarmasi")]
pub async fn status_antrean_farmasi(
    req: HttpRequest,
    pool: web::Data<MySqlPool>,
    _body: web::Json<PharmacyRequest>,
) -> HttpResponse {
    if let Err(e) = check_auth(&req, pool.get_ref()).await {
        return e;
    }
    let res = db::PharmacyStatus {
        jenisresep: "Non Racikan".into(),
        nomorantrean: 1,
        keterangan: "Resep sedang disiapkan".into(),
    };
    HttpResponse::Ok().json(BaseResponse::ok(res))
}
