use jsonwebtoken::{encode, Header, EncodingKey, DecodingKey, Validation, Algorithm, decode};
use serde::{Serialize, Deserialize};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

pub const PRIVATE_KEY: &[u8] = b"123!!abc**";

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenData {
    pub username: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub iss: String,
    pub aud: String,
    pub iat: usize,
    pub exp: usize, // Durasi dalam detik (sesuai PHP)
    pub data: TokenData,
}

pub fn create_token(username: &str) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as usize;
    let claims = Claims {
        iss: "Khanza REST API".to_string(),
        aud: "Client Khanza REST API".to_string(),
        iat: now,
        exp: 3660,
        data: TokenData { username: username.to_string() },
    };

    encode(&Header::default(), &claims, &EncodingKey::from_secret(PRIVATE_KEY)).unwrap_or_default()
}

pub fn verify_token_logic(token: &str) -> bool {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = false; 
    validation.set_audience(&["Client Khanza REST API"]);
    validation.validate_aud = true;

    match decode::<Claims>(token, &DecodingKey::from_secret(PRIVATE_KEY), &validation) {
        Ok(token_data) => {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as usize;
            (now - token_data.claims.iat) < token_data.claims.exp
        }
        Err(e) => {
            eprintln!("JWT Decode Error: {:?}", e);
            false
        }
    }
}

pub fn create_token_response(user: &str, _pass: &str, db_user: &str, _db_pass: &str) -> (Value, i32) {
    if user == db_user {
        let token = create_token(user);
        let resp = json!({
            "response": {
                "token": token
            },
            "metadata": {
                "message": "Ok",
                "code": 200
            }
        });
        (resp, 200)
    } else {
        let resp = json!({
            "metadata": {
                "message": "Nama User / Password / Token ada yang salah ..!!",
                "code": 201
            }
        });
        (resp, 201)
    }
}
