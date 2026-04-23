// DbConfig sudah cukup untuk setup awal

// ──────────────────────────────────────────────────────────────────────────
// DB Config
// ──────────────────────────────────────────────────────────────────────────

pub struct DbConfig {
    pub host: String,
    pub user: String,
    pub pass: String,
    pub name: String,
}

impl DbConfig {
    pub fn from_env() -> Self {
        Self {
            host: std::env::var("DB_HOST").unwrap_or_else(|_| "localhost".to_string()),
            user: std::env::var("DB_USER").unwrap_or_else(|_| "root".to_string()),
            pass: std::env::var("DB_PASS").unwrap_or_else(|_| "".to_string()),
            name: std::env::var("DB_NAME").unwrap_or_else(|_| "sik".to_string()),
        }
    }

    pub fn connection_string(&self) -> String {
        format!(
            "mysql://{}:{}@{}/{}",
            self.user, self.pass, self.host, self.name
        )
    }
}

// ──────────────────────────────────────────────────────────────────────────
// Response Helpers
// ──────────────────────────────────────────────────────────────────────────

#[derive(serde::Serialize)]
pub struct MetaData {
    pub message: String,
    pub code: i32,
}

#[derive(serde::Serialize)]
pub struct ApiResponse<T> {
    pub response: Option<T>,
    pub metadata: MetaData,
}

pub fn ok_response<T>(data: T) -> ApiResponse<T> {
    ApiResponse {
        response: Some(data),
        metadata: MetaData {
            message: "Ok".to_string(),
            code: 200,
        },
    }
}

pub fn err_response(msg: &str, code: i32) -> ApiResponse<Option<()>> {
    let message = if msg.is_empty() {
        "Nama User / Password / Token ada yang salah ..!!".to_string()
    } else {
        msg.to_string()
    };
    ApiResponse {
        response: None,
        metadata: MetaData {
            message,
            code,
        },
    }
}

// ──────────────────────────────────────────────────────────────────────────
// Utils & Validation
// ──────────────────────────────────────────────────────────────────────────

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn is_valid_date(date: &str) -> bool {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
}

/// Nama hari Indonesia (sesuai Khanza: Akhad, Senin, ...)
pub fn hari_indo(tgl: &str) -> &str {
    let date = match chrono::NaiveDate::parse_from_str(tgl, "%Y-%m-%d") {
        Ok(d) => d,
        Err(_) => return "TIDAK DIKETAHUI",
    };
    match date.format("%a").to_string().as_str() {
        "Sun" => "AKHAD",
        "Mon" => "SENIN",
        "Tue" => "SELASA",
        "Wed" => "RABU",
        "Thu" => "KAMIS",
        "Fri" => "JUMAT",
        "Sat" => "SABTU",
        _ => "TIDAK DIKETAHUI",
    }
}

pub fn has_injection(s: &str) -> bool {
    let s = s.to_lowercase();
    s.contains("select")
        || s.contains("insert")
        || s.contains("update")
        || s.contains("delete")
        || s.contains("drop")
        || s.contains("union")
        || s.contains("--")
        || s.contains("'")
}

pub fn valid_teks_len(s: &str, len: usize) -> String {
    let clean: String = s
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || *c == ' ')
        .collect();
    if clean.len() > len {
        clean[..len].to_string()
    } else {
        clean
    }
}

