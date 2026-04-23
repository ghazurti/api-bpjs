// Model request body - untuk POST/PUT endpoints

use serde::{Deserialize, Serialize};

/// Body POST /antrean
#[derive(Debug, Deserialize)]
pub struct AntreanBody {
    pub nomorkartu: Option<String>,
    pub nik: Option<String>,
    pub kodepoli: Option<String>,
    pub tanggalperiksa: Option<String>,
    pub keluhan: Option<String>,
    pub kodedokter: Option<String>,
    pub jampraktek: Option<String>,
    pub norm: Option<String>,
    pub nohp: Option<String>,
}

/// Body PUT /antrean/batal
#[derive(Debug, Deserialize)]
pub struct BatalBody {
    pub nomorkartu: Option<String>,
    pub kodepoli: Option<String>,
    pub tanggalperiksa: Option<String>,
    pub keterangan: Option<String>,
}

/// Body POST /peserta
#[derive(Debug, Deserialize)]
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

/// Helper: ambil string dari Option atau string kosong
pub fn str_val(opt: &Option<String>) -> &str {
    opt.as_deref().unwrap_or("")
}
