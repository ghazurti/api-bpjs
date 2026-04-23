// Helper database - setara bukaquery, fetch_array, getOne, getOne2 di conf.php

use sqlx::{MySqlPool, Row};

/// Setara getOne2() - ambil satu nilai string dari query
pub async fn get_one(pool: &MySqlPool, sql: &str) -> Option<String> {
    match sqlx::query(sql).fetch_optional(pool).await {
        Ok(Some(row)) => row
            .try_get::<String, _>(0)
            .ok()
            .or_else(|| row.try_get::<i64, _>(0).ok().map(|v| v.to_string())),
        _ => None,
    }
}

/// Setara getOne2() untuk nilai integer
pub async fn get_one_i64(pool: &MySqlPool, sql: &str) -> i64 {
    match sqlx::query(sql).fetch_optional(pool).await {
        Ok(Some(row)) => row.try_get::<i64, _>(0).unwrap_or(0),
        _ => 0,
    }
}

pub async fn get_bpjs_credentials(pool: &MySqlPool) -> Result<(String, String, String), sqlx::Error> {
    let row = sqlx::query("SELECT kd_pj, AES_DECRYPT(usere, 'nur'), AES_DECRYPT(passworde, 'windi') FROM password_asuransi LIMIT 1")
        .fetch_one(pool)
        .await?;
    let k = row.try_get::<String, _>(0).unwrap_or_default();
    let u = row.try_get::<Vec<u8>, _>(1).map(|v| String::from_utf8(v).unwrap_or_default()).unwrap_or_default();
    let p = row.try_get::<Vec<u8>, _>(2).map(|v| String::from_utf8(v).unwrap_or_default()).unwrap_or_default();
    Ok((k, u, p))
}

/// Setara noRegPoli() - generate nomor registrasi poli
pub async fn no_reg_poli(
    pool: &MySqlPool,
    kd_poli_rs: &str,
    kd_dokter_rs: &str,
    tanggal: &str,
) -> String {
    let sql = format!(
        "SELECT IFNULL(MAX(CONVERT(no_reg, SIGNED)), 0) + 1 FROM reg_periksa \
         WHERE kd_poli='{}' AND kd_dokter='{}' AND tgl_registrasi='{}'",
        kd_poli_rs, kd_dokter_rs, tanggal
    );
    let max = get_one_i64(pool, &sql).await;
    format!("{:03}", max)
}

pub async fn cek_poli_exists_by_bpjs(pool: &MySqlPool, kd_poli_bpjs: &str) -> bool {
    let sql = format!(
        "SELECT nm_poli FROM maping_poli_bpjs \
         INNER JOIN poliklinik ON maping_poli_bpjs.kd_poli_rs=poliklinik.kd_poli \
         WHERE kd_poli_bpjs='{}'",
        kd_poli_bpjs
    );
    get_one(pool, &sql).await.is_some()
}

#[derive(sqlx::FromRow)]
pub struct AntreanStatus {
    pub nm_poli_bpjs: String,
    pub total_antrean: i64,
    pub antrean_panggil: i64,
    pub sisa_antrean: i64,
    pub kd_dokter_bpjs: String,
    pub nm_dokter_bpjs: String,
    pub kd_poli: String,
    pub kd_dokter: String,
}

#[derive(sqlx::FromRow)]
pub struct MappingInfo {
    pub kd_poli_rs: String,
    pub nm_poli_bpjs: String,
    pub kd_dokter_rs: String,
    pub nm_dokter_rs: String,
}

pub async fn get_mapping_info(pool: &MySqlPool, kd_poli_bpjs: &str, kd_dokter_bpjs: &str) -> Result<Option<MappingInfo>, sqlx::Error> {
    let sql = format!(
        "SELECT maping_poli_bpjs.kd_poli_rs, maping_poli_bpjs.nm_poli_bpjs, \
        maping_dokter_dpjpvclaim.kd_dokter as kd_dokter_rs, dokter.nm_dokter as nm_dokter_rs \
        FROM maping_poli_bpjs \
        INNER JOIN maping_dokter_dpjpvclaim ON 1=1 \
        INNER JOIN dokter ON maping_dokter_dpjpvclaim.kd_dokter = dokter.kd_dokter \
        WHERE maping_poli_bpjs.kd_poli_bpjs = '{}' AND maping_dokter_dpjpvclaim.kd_dokter_bpjs = '{}'",
        kd_poli_bpjs, kd_dokter_bpjs
    );
    sqlx::query_as::<_, MappingInfo>(&sql).fetch_optional(pool).await
}

pub async fn get_antrean_status(pool: &MySqlPool, kd_poli_bpjs: &str, tgl: &str) -> Result<Option<AntreanStatus>, sqlx::Error> {
    let sql = format!(
        "SELECT maping_poli_bpjs.nm_poli_bpjs, COUNT(reg_periksa.kd_poli) as total_antrean, \
        SUM(CASE WHEN reg_periksa.stts='Sudah' THEN 1 ELSE 0 END) as antrean_panggil, \
        SUM(CASE WHEN reg_periksa.stts='Belum' THEN 1 ELSE 0 END) as sisa_antrean, \
        maping_dokter_dpjpvclaim.kd_dokter_bpjs, dokter.nm_dokter as nm_dokter_bpjs, \
        reg_periksa.kd_poli, reg_periksa.kd_dokter \
        FROM reg_periksa \
        INNER JOIN maping_poli_bpjs ON maping_poli_bpjs.kd_poli_rs=reg_periksa.kd_poli \
        INNER JOIN dokter ON reg_periksa.kd_dokter=dokter.kd_dokter \
        LEFT JOIN maping_dokter_dpjpvclaim ON maping_dokter_dpjpvclaim.kd_dokter=reg_periksa.kd_dokter \
        WHERE reg_periksa.tgl_registrasi='{}' AND maping_poli_bpjs.kd_poli_bpjs='{}'",
        tgl, kd_poli_bpjs
    );
    sqlx::query_as::<_, AntreanStatus>(&sql).fetch_optional(pool).await
}

pub async fn get_jam_praktek(pool: &MySqlPool, kd_poli_rs: &str, kd_dokter_rs: &str, hari: &str) -> Result<String, sqlx::Error> {
    let sql = format!(
        "SELECT CONCAT(LEFT(jam_mulai,5), '-', LEFT(jam_selesai,5)) \
         FROM jadwal WHERE kd_poli='{}' AND kd_dokter='{}' AND hari_kerja='{}'",
        kd_poli_rs, kd_dokter_rs, hari
    );
    Ok(get_one(pool, &sql).await.unwrap_or_else(|| "08:00-12:00".into()))
}

#[derive(sqlx::FromRow)]
pub struct SisaPeserta {
    pub nm_poli: String,
    pub antrean_panggil: i64,
    pub sisa_antrean: i64,
}

pub async fn get_sisa_peserta_info(pool: &MySqlPool, kd_poli_bpjs: &str, tgl: &str) -> Result<Option<SisaPeserta>, sqlx::Error> {
    let sql = format!(
        "SELECT poliklinik.nm_poli, \
        SUM(CASE WHEN reg_periksa.stts='Sudah' THEN 1 ELSE 0 END) as antrean_panggil, \
        SUM(CASE WHEN reg_periksa.stts ='Belum' THEN 1 ELSE 0 END) as sisa_antrean \
        FROM reg_periksa INNER JOIN poliklinik ON poliklinik.kd_poli=reg_periksa.kd_poli \
        INNER JOIN maping_poli_bpjs ON maping_poli_bpjs.kd_poli_rs=reg_periksa.kd_poli \
        WHERE reg_periksa.tgl_registrasi='{}' AND maping_poli_bpjs.kd_poli_bpjs='{}'",
        tgl, kd_poli_bpjs
    );
    sqlx::query_as::<_, SisaPeserta>(&sql).fetch_optional(pool).await
}

pub async fn get_no_reg_peserta(pool: &MySqlPool, no_peserta: &str, tgl: &str) -> String {
    let sql = format!(
        "SELECT reg_periksa.no_reg FROM reg_periksa \
         INNER JOIN pasien ON pasien.no_rkm_medis=reg_periksa.no_rkm_medis \
         WHERE reg_periksa.tgl_registrasi='{}' AND pasien.no_peserta='{}'",
        tgl, no_peserta
    );
    get_one(pool, &sql).await.unwrap_or_default()
}

pub async fn get_kd_poli_rs(pool: &MySqlPool, kd_poli_bpjs: &str) -> Option<String> {
    let sql = format!("SELECT kd_poli_rs FROM maping_poli_bpjs WHERE kd_poli_bpjs='{}'", kd_poli_bpjs);
    get_one(pool, &sql).await
}

pub async fn get_kd_dokter_rs(pool: &MySqlPool, kd_dokter_bpjs: &str) -> Option<String> {
    let sql = format!("SELECT kd_dokter FROM maping_dokter_dpjpvclaim WHERE kd_dokter_bpjs='{}'", kd_dokter_bpjs);
    get_one(pool, &sql).await
}

#[derive(sqlx::FromRow)]
pub struct JadwalDetail {
    pub _kd_dokter: String,
    pub _nm_dokter: String,
    pub _kd_poli: String,
    pub nm_poli: String,
    pub _jam_mulai: String,
    pub _jam_selesai: String,
    pub kuota: i64,
}

pub async fn get_jadwal_detail(pool: &MySqlPool, kd_poli_rs: &str, kd_dokter_rs: &str, hari: &str, jam_mulai: &str, jam_selesai: &str) -> Result<Option<JadwalDetail>, sqlx::Error> {
    let sql = format!(
        "SELECT j.kd_dokter, d.nm_dokter, j.kd_poli, p.nm_poli, j.jam_mulai, j.jam_selesai, j.kuota \
         FROM jadwal j INNER JOIN poliklinik p ON p.kd_poli=j.kd_poli \
         INNER JOIN dokter d ON j.kd_dokter=d.kd_dokter \
         WHERE j.hari_kerja='{}' AND j.kd_dokter='{}' AND j.kd_poli='{}' \
         AND j.jam_mulai='{}:00' AND j.jam_selesai='{}:00'",
        hari, kd_dokter_rs, kd_poli_rs, jam_mulai, jam_selesai
    );
    sqlx::query_as::<_, JadwalDetail>(&sql).fetch_optional(pool).await
}

#[derive(sqlx::FromRow)]
pub struct PasienDetail {
    pub no_rkm_medis: String,
    pub namakeluarga: String,
    pub alamatpj: String,
    pub kelurahanpj: String,
    pub kecamatanpj: String,
    pub kabupatenpj: String,
    pub propinsipj: String,
    pub keluarga: String,
    pub tgl_daftar: String,
    pub tahun: i32,
    pub bulan: i32,
    pub hari: i32,
}

pub async fn cek_pasien_detail(pool: &MySqlPool, nik: &str, no_peserta: &str) -> Result<Option<PasienDetail>, sqlx::Error> {
    let sql = format!(
        "SELECT p.no_rkm_medis, p.namakeluarga, p.alamatpj, p.kelurahanpj, p.kecamatanpj, p.kabupatenpj, p.propinsipj, p.keluarga, p.tgl_daftar, \
        TIMESTAMPDIFF(YEAR, p.tgl_lahir, CURDATE()) as tahun, \
        (TIMESTAMPDIFF(MONTH, p.tgl_lahir, CURDATE()) - ((TIMESTAMPDIFF(MONTH, p.tgl_lahir, CURDATE()) div 12) * 12)) as bulan, \
        TIMESTAMPDIFF(DAY, DATE_ADD(DATE_ADD(p.tgl_lahir, INTERVAL TIMESTAMPDIFF(YEAR, p.tgl_lahir, CURDATE()) YEAR), INTERVAL (TIMESTAMPDIFF(MONTH, p.tgl_lahir, CURDATE()) - ((TIMESTAMPDIFF(MONTH, p.tgl_lahir, CURDATE()) div 12) * 12)) MONTH), CURDATE()) as hari \
        FROM pasien p WHERE p.no_ktp='{}' AND p.no_peserta='{}'",
        nik, no_peserta
    );
    sqlx::query_as::<_, PasienDetail>(&sql).fetch_optional(pool).await
}

pub async fn cek_sudah_daftar(pool: &MySqlPool, kd_poli_rs: &str, kd_dokter_rs: &str, tgl: &str, no_peserta: &str) -> i64 {
    let sql = format!(
        "SELECT COUNT(reg_periksa.no_rawat) FROM reg_periksa \
         INNER JOIN pasien ON reg_periksa.no_rkm_medis=pasien.no_rkm_medis \
         WHERE reg_periksa.kd_poli='{}' AND reg_periksa.kd_dokter='{}' \
         AND reg_periksa.tgl_registrasi='{}' AND pasien.no_peserta='{}' AND reg_periksa.stts<>'Batal'",
        kd_poli_rs, kd_dokter_rs, tgl, no_peserta
    );
    get_one_i64(pool, &sql).await
}

pub async fn count_antrean_rs(pool: &MySqlPool, kd_poli_rs: &str, kd_dokter_rs: &str, tgl: &str) -> i64 {
    let sql = format!(
        "SELECT COUNT(no_rawat) FROM reg_periksa \
         WHERE kd_poli='{}' AND kd_dokter='{}' AND tgl_registrasi='{}' AND stts<>'Batal'",
        kd_poli_rs, kd_dokter_rs, tgl
    );
    get_one_i64(pool, &sql).await
}

pub async fn max_no_rawat(pool: &MySqlPool, tgl: &str) -> i64 {
    let sql = format!(
        "SELECT IFNULL(MAX(CONVERT(RIGHT(no_rawat, 6), SIGNED)), 0) + 1 \
         FROM reg_periksa WHERE tgl_registrasi='{}'",
        tgl
    );
    get_one_i64(pool, &sql).await
}

pub async fn max_no_booking(pool: &MySqlPool, tgl: &str) -> i64 {
    let sql = format!(
        "SELECT IFNULL(MAX(CONVERT(RIGHT(nobooking, 6), SIGNED)), 0) + 1 \
         FROM referensi_mobilejkn_bpjs WHERE tanggalperiksa='{}'",
        tgl
    );
    get_one_i64(pool, &sql).await
}

pub async fn get_status_poli_rs(pool: &MySqlPool, no_rm: &str, kd_poli_rs: &str) -> String {
    let sql = format!(
        "SELECT IF((SELECT COUNT(no_rkm_medis) FROM reg_periksa WHERE no_rkm_medis='{}' AND kd_poli='{}') > 0, 'Lama', 'Baru')",
        no_rm, kd_poli_rs
    );
    get_one(pool, &sql).await.unwrap_or_else(|| "Baru".into())
}


pub async fn insert_reg_periksa_aligned(
    pool: &MySqlPool,
    no_reg: &str,
    no_rawat: &str,
    tgl: &str,
    jam_reg: &str,
    kd_dokter: &str,
    no_rm: &str,
    kd_poli: &str,
    p_jawab: &str,
    almt_pj: &str,
    hubungan: &str,
    biaya_reg: &str,
    stts_daftar: &str,
    kd_pj: &str,
    umur: i32,
    stts_umur: &str,
    stts_poli: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO reg_periksa VALUES (?,?,?,?,?,?,?,?,?,'Belum',?,'Ralan',?,?,?,'Belum Bayar',?)"
    )
    .bind(no_reg)
    .bind(no_rawat)
    .bind(tgl)
    .bind(jam_reg)
    .bind(kd_dokter)
    .bind(no_rm)
    .bind(kd_poli)
    .bind(p_jawab)
    .bind(almt_pj)
    .bind(hubungan)
    .bind(biaya_reg)
    .bind(stts_daftar)
    .bind(kd_pj)
    .bind(umur)
    .bind(stts_umur)
    .bind(stts_poli)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_sisa_antrean_aligned(pool: &MySqlPool, tgl: &str, kd_poli_rs: &str, kd_dokter_rs: &str) -> i64 {
    let sql = format!(
        "SELECT IFNULL(SUM(CASE WHEN stts='Belum' THEN 1 ELSE 0 END), 0) FROM reg_periksa \
         WHERE tgl_registrasi='{}' AND kd_poli='{}' AND kd_dokter='{}'",
        tgl, kd_poli_rs, kd_dokter_rs
    );
    get_one_i64(pool, &sql).await
}

pub async fn get_antrean_panggil_aligned(pool: &MySqlPool, kd_poli_rs: &str, kd_dokter_rs: &str, tgl: &str) -> String {
    let sql = format!(
        "SELECT no_reg FROM reg_periksa WHERE stts='Belum' AND kd_dokter='{}' AND kd_poli='{}' \
         AND tgl_registrasi='{}' ORDER BY CONVERT(RIGHT(no_reg, 3), SIGNED) LIMIT 1",
        kd_dokter_rs, kd_poli_rs, tgl
    );
    get_one(pool, &sql).await.unwrap_or_else(|| "0".into())
}

pub async fn cek_antrean_batal_info(pool: &MySqlPool, kd_poli_rs: &str, tgl: &str, no_peserta: &str) -> Result<Option<(String, String)>, sqlx::Error> {
    let sql = format!(
        "SELECT reg_periksa.no_rawat, reg_periksa.stts FROM reg_periksa \
         INNER JOIN pasien ON reg_periksa.no_rkm_medis=pasien.no_rkm_medis \
         WHERE reg_periksa.kd_poli='{}' AND reg_periksa.tgl_registrasi='{}' AND pasien.no_peserta='{}' LIMIT 1",
        kd_poli_rs, tgl, no_peserta
    );
    match sqlx::query(&sql).fetch_optional(pool).await? {
        Some(row) => Ok(Some((row.get(0), row.get(1)))),
        None => Ok(None),
    }
}

pub async fn generate_norm_aligned(pool: &MySqlPool) -> String {
    let sql = "SELECT IFNULL(MAX(CONVERT(no_rkm_medis, SIGNED)), 0) + 1 FROM pasien";
    let max = get_one_i64(pool, sql).await;
    format!("{:06}", max)
}

pub async fn insert_pasien_aligned(
    pool: &MySqlPool,
    norm: &str,
    no_peserta: &str,
    nik: &str,
    no_kk: &str,
    nama: &str,
    jk: &str,
    tgl_lahir: &str,
    alamat: &str,
    kd_prop: &str,
    nm_prop: &str,
    kd_kab: &str,
    nm_kab: &str,
    kd_kec: &str,
    nm_kec: &str,
    kd_kel: &str,
    nm_kel: &str,
    rw: &str,
    rt: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO pasien (no_rkm_medis, no_peserta, no_ktp, nm_pasien, jk, tgl_lahir, alamat, tgl_daftar, no_kk, kd_prop, nm_prop, kd_kab, nm_kab, kd_kec, nm_kec, kd_kel, nm_kel, rw, rt) VALUES (?,?,?,?,?,?,?,CURDATE(),?,?,?,?,?,?,?,?,?,?,?)")
        .bind(norm)
        .bind(no_peserta)
        .bind(nik)
        .bind(no_kk)
        .bind(nama)
        .bind(jk)
        .bind(tgl_lahir)
        .bind(alamat)
        .bind(kd_prop)
        .bind(nm_prop)
        .bind(kd_kab)
        .bind(nm_kab)
        .bind(kd_kec)
        .bind(nm_kec)
        .bind(kd_kel)
        .bind(nm_kel)
        .bind(rw)
        .bind(rt)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(sqlx::FromRow, serde::Serialize)]
pub struct JadwalPoliResponse {
    pub kodepoli: String,
    pub namapoli: String,
    pub kodedokter: String,
    pub namadokter: String,
    pub jampraktek: String,
    pub kapasitaspasien: i64,
    pub libur: i32,
    pub keterangan: String,
}

pub async fn get_jadwal_poli_list(
    pool: &MySqlPool,
    kd_poli_bpjs: &str,
    hari: &str,
) -> Result<Vec<JadwalPoliResponse>, sqlx::Error> {
    let sql = format!(
        "SELECT maping_poli_bpjs.kd_poli_bpjs as kodepoli, \
        maping_poli_bpjs.nm_poli_bpjs as namapoli, \
        maping_dokter_dpjpvclaim.kd_dokter_bpjs as kodedokter, \
        dokter.nm_dokter as namadokter, \
        CONCAT(LEFT(jadwal.jam_mulai,5), '-', LEFT(jadwal.jam_selesai,5)) as jampraktek, \
        jadwal.kuota as kapasitaspasien, \
        0 as libur, '' as keterangan \
        FROM jadwal \
        INNER JOIN maping_poli_bpjs ON jadwal.kd_poli=maping_poli_bpjs.kd_poli_rs \
        INNER JOIN poliklinik ON jadwal.kd_poli=poliklinik.kd_poli \
        INNER JOIN dokter ON jadwal.kd_dokter=dokter.kd_dokter \
        LEFT JOIN maping_dokter_dpjpvclaim ON jadwal.kd_dokter=maping_dokter_dpjpvclaim.kd_dokter \
        WHERE jadwal.hari_kerja='{}' AND maping_poli_bpjs.kd_poli_bpjs='{}'",
        hari, kd_poli_bpjs
    );
    sqlx::query_as::<_, JadwalPoliResponse>(&sql).fetch_all(pool).await
}

#[allow(dead_code)]
#[derive(sqlx::FromRow, serde::Deserialize)]
pub struct SetUrutNoRkmMedis {
    pub tahun: String,
    pub bulan: String,
    pub posisi_tahun_bulan: String,
    pub urutan: String,
}

#[allow(dead_code)]
pub async fn get_set_urut_rm(pool: &MySqlPool) -> Result<SetUrutNoRkmMedis, sqlx::Error> {
    sqlx::query_as::<_, SetUrutNoRkmMedis>("SELECT tahun, bulan, posisi_tahun_bulan, urutan FROM set_urut_no_rkm_medis LIMIT 1")
        .fetch_one(pool)
        .await
}

#[allow(dead_code)]
pub async fn get_max_norm_custom(pool: &MySqlPool, urutan: &str, posisi: &str) -> i64 {
    let sql = match (urutan, posisi) {
        ("Straight", "Depan") => "SELECT IFNULL(MAX(CONVERT(RIGHT(no_rkm_medis, 6), SIGNED)), 0) + 1 FROM set_no_rkm_medis",
        ("Terminal", "Depan") => "SELECT IFNULL(MAX(CONVERT(CONCAT(SUBSTRING(RIGHT(no_rkm_medis, 6), 5, 2), SUBSTRING(RIGHT(no_rkm_medis, 6), 3, 2), SUBSTRING(RIGHT(no_rkm_medis, 6), 1, 2)), SIGNED)), 0) + 1 FROM set_no_rkm_medis",
        ("Middle", "Depan") => "SELECT IFNULL(MAX(CONVERT(CONCAT(SUBSTRING(RIGHT(no_rkm_medis, 6), 3, 2), SUBSTRING(RIGHT(no_rkm_medis, 6), 1, 2), SUBSTRING(RIGHT(no_rkm_medis, 6), 5, 2)), SIGNED)), 0) + 1 FROM set_no_rkm_medis",
        ("Straight", "Belakang") => "SELECT IFNULL(MAX(CONVERT(LEFT(no_rkm_medis, 6), SIGNED)), 0) + 1 FROM set_no_rkm_medis",
        ("Terminal", "Belakang") => "SELECT IFNULL(MAX(CONVERT(CONCAT(SUBSTRING(LEFT(no_rkm_medis, 6), 5, 2), SUBSTRING(LEFT(no_rkm_medis, 6), 3, 2), SUBSTRING(LEFT(no_rkm_medis, 6), 1, 2)), SIGNED)), 0) + 1 FROM set_no_rkm_medis",
        ("Middle", "Belakang") => "SELECT IFNULL(MAX(CONVERT(CONCAT(SUBSTRING(LEFT(no_rkm_medis, 6), 3, 2), SUBSTRING(LEFT(no_rkm_medis, 6), 1, 2), SUBSTRING(LEFT(no_rkm_medis, 6), 5, 2)), SIGNED)), 0) + 1 FROM set_no_rkm_medis",
        _ => "SELECT IFNULL(MAX(CONVERT(no_rkm_medis, SIGNED)), 0) + 1 FROM set_no_rkm_medis",
    };
    get_one_i64(pool, sql).await
}

#[allow(dead_code)]
pub async fn insert_booking_mobilejkn(
    pool: &MySqlPool,
    nobooking: &str,
    no_rawat: &str,
    no_kartu: &str,
    nik: &str,
    nohp: &str,
    kd_poli_bpjs: &str,
    pasienbaru: &str,
    norm: &str,
    tgl_periksa: &str,
    kd_dokter_bpjs: &str,
    jam_praktek: &str,
    jenis_kunjungan: &str,
    no_referensi: &str,
    no_antrean: &str,
    angka_antrean: i32,
    estimasi: i64,
    sisa_jkn: i64,
    kuota_jkn: i64,
    sisa_nonjkn: i64,
    kuota_nonjkn: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO referensi_mobilejkn_bpjs VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'Belum',NOW(),'0')"
    )
    .bind(nobooking)
    .bind(no_rawat)
    .bind(no_kartu)
    .bind(nik)
    .bind(nohp)
    .bind(kd_poli_bpjs)
    .bind(pasienbaru)
    .bind(norm)
    .bind(tgl_periksa)
    .bind(kd_dokter_bpjs)
    .bind(jam_praktek)
    .bind(jenis_kunjungan)
    .bind(no_referensi)
    .bind(no_antrean)
    .bind(angka_antrean)
    .bind(estimasi)
    .bind(sisa_jkn)
    .bind(kuota_jkn)
    .bind(sisa_nonjkn)
    .bind(kuota_nonjkn)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_checkin_status(pool: &MySqlPool, kodebooking: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE referensi_mobilejkn_bpjs SET status='Checkin', validasi=NOW() WHERE nobooking=?"
    )
    .bind(kodebooking)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow, serde::Serialize)]
pub struct SurgeryRS {
    pub kodebooking: String,
    pub tanggaloperasi: String,
    pub jenistindakan: String,
    pub kodepoli: String,
    pub namapoli: String,
    pub terlaksana: i32,
    pub nopeserta: String,
    pub lastupdate: i64,
}

pub async fn get_surgery_rs_list(pool: &MySqlPool, tgl_awal: &str, tgl_akhir: &str) -> Result<Vec<SurgeryRS>, sqlx::Error> {
    let sql = format!(
        "SELECT booking_operasi.no_rawat as kodebooking, booking_operasi.tanggal as tanggaloperasi, \
        paket_operasi.nm_perawatan as jenistindakan, maping_poli_bpjs.kd_poli_bpjs as kodepoli, \
        maping_poli_bpjs.nm_poli_bpjs as namapoli, \
        IF(booking_operasi.status='Menunggu', 0, 1) as terlaksana, \
        pasien.no_peserta as nopeserta, UNIX_TIMESTAMP(NOW()) * 1000 as lastupdate \
        FROM booking_operasi \
        INNER JOIN reg_periksa ON booking_operasi.no_rawat = reg_periksa.no_rawat \
        INNER JOIN pasien ON pasien.no_rkm_medis = reg_periksa.no_rkm_medis \
        INNER JOIN paket_operasi ON booking_operasi.kode_paket = paket_operasi.kode_paket \
        INNER JOIN maping_poli_bpjs ON maping_poli_bpjs.kd_poli_rs=reg_periksa.kd_poli \
        WHERE booking_operasi.tanggal BETWEEN '{}' AND '{}' \
        ORDER BY booking_operasi.tanggal, booking_operasi.jam_mulai",
        tgl_awal, tgl_akhir
    );
    sqlx::query_as::<_, SurgeryRS>(&sql).fetch_all(pool).await
}

#[derive(sqlx::FromRow, serde::Serialize)]
pub struct PharmacyStatus {
    pub jenisresep: String,
    pub nomorantrean: i64,
    pub keterangan: String,
}

#[allow(dead_code)]
pub async fn get_pharmacy_data(pool: &MySqlPool, no_rawat: &str) -> Result<Option<PharmacyStatus>, sqlx::Error> {
    // Cek resep
    let sql_resep = format!(
        "SELECT resep_obat.no_resep, CONVERT(RIGHT(resep_obat.no_resep,4), signed) as urut \
        FROM resep_obat WHERE no_rawat='{}' LIMIT 1",
        no_rawat
    );
    let row = match sqlx::query(&sql_resep).fetch_optional(pool).await? {
        Some(r) => r,
        None => return Ok(None),
    };
    
    let no_resep: String = row.get(0);
    let urut: i64 = row.get(1);
    
    // Cek racikan
    let sql_racikan = format!(
        "SELECT COUNT(*) FROM resep_dokter_racikan WHERE no_resep='{}'",
        no_resep
    );
    let count_racik = get_one_i64(pool, &sql_racikan).await;
    let jenis = if count_racik > 0 { "Racikan" } else { "Non Racikan" };
    
    Ok(Some(PharmacyStatus {
        jenisresep: jenis.to_string(),
        nomorantrean: urut,
        keterangan: "Resep dibuat secara elektronik di poli".to_string(),
    }))
}
