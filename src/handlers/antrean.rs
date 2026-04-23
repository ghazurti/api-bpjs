// handlers/antrean.rs
// Endpoint antrean: GET status, GET sisapeserta, POST daftar, PUT batal

use actix_web::{get, post, put, web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

use crate::config::{
    err_response, hari_indo, has_injection, is_valid_date, ok_response, today, valid_teks_len,
};
use crate::db;
use crate::middleware::check_auth;

// ─────────────────────────────────────────────
// GET /antrean/status/{kodepoli}/{tanggal}
// ─────────────────────────────────────────────
#[get("/antrean/status/{kodepoli}/{tanggal}")]
pub async fn antrean_status(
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

    if has_injection(&kodepoli) {
        return HttpResponse::Ok().json(err_response("Poli Tidak Ditemukan", 201));
    }
    if !is_valid_date(&tanggal) {
        return HttpResponse::Ok().json(err_response(
            "Format Tanggal Tidak Sesuai, format yang benar adalah yyyy-mm-dd",
            201,
        ));
    }
    if today() > tanggal {
        return HttpResponse::Ok().json(err_response("Tanggal Periksa Tidak Berlaku", 201));
    }

    // Cek poli ada
    if !db::cek_poli_exists_by_bpjs(pool.get_ref(), &kodepoli).await {
        return HttpResponse::Ok().json(err_response("Poli Tidak Ditemukan", 201));
    }

    match db::get_antrean_status(&pool, &kodepoli, &tanggal).await {
        Ok(Some(data)) => {
            let hari = hari_indo(&tanggal).to_uppercase();
            let jampraktek = db::get_jam_praktek(&pool, &data.kd_poli, &data.kd_dokter, &hari)
                .await
                .unwrap_or_else(|_| "08:00-12:00".into());

            HttpResponse::Ok().json(ok_response(json!([{
                "namapoli":       data.nm_poli_bpjs,
                "totalantrean":   data.total_antrean,
                "sisaantrean":    data.sisa_antrean,
                "antreanpanggil": format!("{:03}", data.antrean_panggil),
                "keterangan":     "Datanglah Minimal 30 Menit, jika no antrian anda terlewat, silakan konfirmasi ke bagian Pendaftaran atau Perawat Poli, Terima Kasih ..",
                "kodedokter":     data.kd_dokter_bpjs,
                "namadokter":     data.nm_dokter_bpjs,
                "jampraktek":     jampraktek
            }])))
        }
        Ok(None) => HttpResponse::Ok().json(err_response(
            "Maaf belum ada antrian di tanggal tersebut",
            200,
        )),
        Err(_) => HttpResponse::Ok().json(err_response("Gagal membaca data", 201)),
    }
}

// ─────────────────────────────────────────────
// GET /antrean/sisapeserta/{nopeserta}/{kodepoli}/{tanggal}
// ─────────────────────────────────────────────
#[get("/antrean/sisapeserta/{nopeserta}/{kodepoli}/{tanggal}")]
pub async fn antrean_sisa_peserta(
    req: HttpRequest,
    path: web::Path<(String, String, String)>,
    pool: web::Data<MySqlPool>,
) -> HttpResponse {
    let (no_peserta, kodepoli, tanggal) = path.into_inner();

    if let Err(resp) = check_auth(&req, &pool).await {
        return resp;
    }

    let kodepoli = valid_teks_len(&kodepoli, 20);
    let tanggal = valid_teks_len(&tanggal, 20);
    let no_peserta = valid_teks_len(&no_peserta, 20);

    if has_injection(&kodepoli) {
        return HttpResponse::Ok().json(err_response("Poli Tidak Ditemukan", 201));
    }
    if !is_valid_date(&tanggal) {
        return HttpResponse::Ok().json(err_response(
            "Format Tanggal Tidak Sesuai, format yang benar adalah yyyy-mm-dd",
            201,
        ));
    }
    if today() > tanggal {
        return HttpResponse::Ok().json(err_response("Tanggal Periksa Tidak Berlaku", 201));
    }
    if no_peserta.is_empty() {
        return HttpResponse::Ok().json(err_response("Nomor kartu Tidak Boleh Kosong", 201));
    }
    if no_peserta.len() != 13 {
        return HttpResponse::Ok().json(err_response("Nomor kartu harus 13 digit", 201));
    }
    if !no_peserta.chars().all(|c| c.is_ascii_digit()) {
        return HttpResponse::Ok().json(err_response("Format Nomor Kartu Tidak Sesuai", 201));
    }

    let no_reg = db::get_no_reg_peserta(pool.get_ref(), &no_peserta, &tanggal).await;
    if no_reg.is_empty() {
        return HttpResponse::Ok().json(err_response("Antrean Tidak Ditemukan !", 201));
    }

    match db::get_sisa_peserta_info(&pool, &kodepoli, &tanggal).await {
        Ok(Some(data)) => HttpResponse::Ok().json(ok_response(json!({
            "nomorantrean":   no_reg,
            "namapoli":       data.nm_poli,
            "sisaantrean":    data.sisa_antrean,
            "antreanpanggil": format!("{:03}", data.antrean_panggil),
            "keterangan":     "Datanglah Minimal 30 Menit, jika no antrian anda terlewat, silakan konfirmasi ke bagian Pendaftaran atau Perawat Poli, Terima Kasih .."
        }))),
        _ => HttpResponse::Ok().json(err_response("Antrean Tidak Ditemukan !", 201)),
    }
}

// ─────────────────────────────────────────────
// POST /antrean — Daftar antrian baru
// ─────────────────────────────────────────────
#[derive(Deserialize)]
pub struct AntreanBody {
    pub nomorkartu: Option<String>,
    pub nik: Option<String>,
    pub kodepoli: Option<String>,
    pub tanggalperiksa: Option<String>,
    pub keluhan: Option<String>,
    pub kodedokter: Option<String>,
    pub jampraktek: Option<String>,
    pub _norm: Option<String>,
    pub nohp: Option<String>,
}

#[post("/antrean")]
pub async fn antrean_post(
    req: HttpRequest,
    body: web::Json<AntreanBody>,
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

    let nomorkartu = required!(body.nomorkartu, "Nomor Kartu tidak boleh kosong");
    let nik = required!(body.nik, "NIK tidak boleh kosong");
    let kodepoli = required!(body.kodepoli, "Kode Poli tidak boleh kosong");
    let kodedokter = required!(body.kodedokter, "Kode Dokter tidak boleh kosong");
    let tanggalperiksa = required!(body.tanggalperiksa, "Tanggal tidak boleh kosong");
    let jampraktek = required!(body.jampraktek, "Jam Praktek tidak boleh kosong");
    let _keluhan = required!(body.keluhan, "Keluhan tidak boleh kosong");
    let _nohp = required!(body.nohp, "No.HP tidak boleh kosong");

    if nomorkartu.len() != 13 { return HttpResponse::Ok().json(err_response("Nomor Kartu harus 13 digit", 201)); }
    if nik.len() != 16 { return HttpResponse::Ok().json(err_response("NIK harus 16 digit", 201)); }
    if !is_valid_date(&tanggalperiksa) { return HttpResponse::Ok().json(err_response("Format Tanggal tidak sesuai", 201)); }
    if today() > tanggalperiksa { return HttpResponse::Ok().json(err_response("Tanggal Periksa tidak berlaku mundur", 201)); }

    let kd_poli_rs = match db::get_kd_poli_rs(pool.get_ref(), &kodepoli).await {
        Some(v) => v,
        None => return HttpResponse::Ok().json(err_response("Poli tidak ditemukan", 201)),
    };
    let kd_dokter_rs = match db::get_kd_dokter_rs(pool.get_ref(), &kodedokter).await {
        Some(v) => v,
        None => return HttpResponse::Ok().json(err_response("Dokter tidak ditemukan", 201)),
    };

    let hari = hari_indo(&tanggalperiksa).to_uppercase();
    let jam_parts: Vec<&str> = jampraktek.split('-').collect();
    if jam_parts.len() != 2 { return HttpResponse::Ok().json(err_response("Format Jam Praktek salah", 201)); }

    let jadwal = match db::get_jadwal_detail(pool.get_ref(), &kd_poli_rs, &kd_dokter_rs, &hari, jam_parts[0], jam_parts[1]).await {
        Ok(Some(j)) => j,
        _ => return HttpResponse::Ok().json(err_response("Jadwal Poli tidak ditemukan / tutup", 201)),
    };

    if db::cek_sudah_daftar(pool.get_ref(), &kd_poli_rs, &kd_dokter_rs, &tanggalperiksa, &nomorkartu).await > 0 {
        return HttpResponse::Ok().json(err_response("Nomor Antrean hanya dapat diambil 1 kali pada Tanggal, Dokter dan Poli yang sama", 201));
    }

    if db::count_antrean_rs(pool.get_ref(), &kd_poli_rs, &kd_dokter_rs, &tanggalperiksa).await >= jadwal.kuota {
        return HttpResponse::Ok().json(err_response("Kuota penuh...!", 201));
    }

    let pasien = match db::cek_pasien_detail(pool.get_ref(), &nik, &nomorkartu).await {
        Ok(Some(p)) => p,
        _ => return HttpResponse::Ok().json(err_response("Data pasien ini tidak ditemukan", 202)),
    };

    let no_reg = db::no_reg_poli(pool.get_ref(), &kd_poli_rs, &kd_dokter_rs, &tanggalperiksa).await;
    let no_rawat = format!("{}/{:06}", tanggalperiksa.replace('-', "/"), db::max_no_rawat(pool.get_ref(), &tanggalperiksa).await);

    let (umur, stts_umur) = if pasien.tahun > 0 { (pasien.tahun, "Th") } else if pasien.bulan > 0 { (pasien.bulan, "Bl") } else { (pasien.hari, "Hr") };
    let status_poli = db::get_status_poli_rs(pool.get_ref(), &pasien.no_rkm_medis, &kd_poli_rs).await;
    let status_daftar = if pasien.tgl_daftar == tanggalperiksa { "Baru" } else { "Lama" };
    let (kd_pj, _, _) = db::get_bpjs_credentials(pool.get_ref()).await.unwrap_or_default();
    let jam_reg = chrono::Local::now().format("%H:%M:%S").to_string();

    let insert_ok = db::insert_reg_periksa_aligned(
        pool.get_ref(), &no_reg, &no_rawat, &tanggalperiksa, &jam_reg, &kd_dokter_rs, &pasien.no_rkm_medis, &kd_poli_rs,
        &pasien.namakeluarga, &format!("{}, {}, {}, {}, {}", pasien.alamatpj, pasien.kelurahanpj, pasien.kecamatanpj, pasien.kabupatenpj, pasien.propinsipj),
        &pasien.keluarga, "0", status_daftar, &kd_pj, umur, stts_umur, &status_poli
    ).await.is_ok();

    if !insert_ok { return HttpResponse::Ok().json(err_response("Maaf terjadi kesalahan, hubungi Administrator..", 401)); }

    let sisa = db::get_sisa_antrean_aligned(pool.get_ref(), &tanggalperiksa, &kd_poli_rs, &kd_dokter_rs).await;
    let panggil = db::get_antrean_panggil_aligned(pool.get_ref(), &kd_poli_rs, &kd_dokter_rs, &tanggalperiksa).await;

    HttpResponse::Ok().json(ok_response(json!({
        "nomorantrean": no_reg,
        "angkaantrean": no_reg.parse::<i64>().unwrap_or(0),
        "namapoli":     jadwal.nm_poli,
        "sisaantrean":  sisa,
        "antreanpanggil": panggil,
        "keterangan":   "Apabila antrean terlewat harap mengambil antrean kembali."
    })))
}

// ─────────────────────────────────────────────
// PUT /antrean/batal — Batalkan antrian
// ─────────────────────────────────────────────
#[derive(Deserialize)]
pub struct BatalBody {
    pub nomorkartu: Option<String>,
    pub kodepoli: Option<String>,
    pub tanggalperiksa: Option<String>,
    pub keterangan: Option<String>,
}

#[put("/antrean/batal")]
pub async fn antrean_batal(
    req: HttpRequest,
    body: web::Json<BatalBody>,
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
    let kodepoli = required!(body.kodepoli, "Kode Poli Tidak Boleh Kosong");
    let tanggalperiksa = required!(body.tanggalperiksa, "Tanggal Tidak Boleh Kosong");
    let _keterangan = required!(body.keterangan, "Keterangan tidak boleh kosong");

    let kd_poli_rs = match db::get_kd_poli_rs(pool.get_ref(), &kodepoli).await {
        Some(v) => v,
        None => return HttpResponse::Ok().json(err_response("Poli Tidak Ditemukan", 201)),
    };

    match db::cek_antrean_batal_info(&pool, &kd_poli_rs, &tanggalperiksa, &nomorkartu).await {
        Ok(Some((no_rawat, stts))) => {
            if stts == "Batal" {
                HttpResponse::Ok().json(err_response("Antrean sudah dibatalkan !", 201))
            } else if stts == "Belum" {
                match sqlx::query("UPDATE reg_periksa SET stts='Batal' WHERE no_rawat=?").bind(no_rawat).execute(pool.get_ref()).await {
                    Ok(_) => HttpResponse::Ok().json(json!({ "metadata": { "message": "Ok", "code": 200 } })),
                    Err(_) => HttpResponse::Ok().json(err_response("Maaf Terjadi kesalahan, Silahkan hubungi Administrator!", 401)),
                }
            } else {
                HttpResponse::Ok().json(err_response("Pasien Sudah Dilayani, Antrean Tidak Dapat Dibatalkan!", 201))
            }
        }
        _ => HttpResponse::Ok().json(err_response("Antrean Tidak Ditemukan !", 201)),
    }
}
