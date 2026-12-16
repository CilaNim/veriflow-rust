use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub server_host: String,
    pub server_port: u16,
    pub firebase_project_id: String,
    pub firebase_web_api_key: String,
    pub cors_origins: Vec<String>,
    pub model_weights_path: String,
    pub buyer_model_weights_path: String,
    pub gemini_api_key: Option<String>,
    pub gemini_model: String,
    pub community_store_path: String,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        dotenvy::dotenv().ok();

        let server_host = env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let server_port = env::var("PORT")
            .or_else(|_| env::var("SERVER_PORT"))
            .unwrap_or_else(|_| "8000".to_string())
            .parse::<u16>()
            .map_err(|e| format!("Invalid PORT/SERVER_PORT: {e}"))?;

        let firebase_project_id = env::var("FIREBASE_PROJECT_ID")
            .map_err(|_| "FIREBASE_PROJECT_ID must be set".to_string())?;
        let firebase_web_api_key = env::var("FIREBASE_WEB_API_KEY")
            .map_err(|_| "FIREBASE_WEB_API_KEY must be set".to_string())?;

        if firebase_project_id.trim().is_empty() || firebase_web_api_key.trim().is_empty() {
            return Err("FIREBASE_PROJECT_ID and FIREBASE_WEB_API_KEY cannot be empty".to_string());
        }

        let cors_raw = env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string());
        let cors_origins = cors_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let model_weights_path = env::var("MODEL_WEIGHTS_PATH")
            .unwrap_or_else(|_| "model_weights.json".to_string());
        let buyer_model_weights_path = env::var("BUYER_MODEL_WEIGHTS_PATH")
            .unwrap_or_else(|_| "buyer_model_weights.json".to_string());
        let gemini_api_key = env::var("GEMINI_API_KEY")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let gemini_model = env::var("GEMINI_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "gemini-2.5-flash-lite".to_string());
        let community_store_path = env::var("COMMUNITY_STORE_PATH")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/tmp/veriflow_community.json".to_string());

        Ok(Self {
            server_host,
            server_port,
            firebase_project_id,
            firebase_web_api_key,
            cors_origins,
            model_weights_path,
            buyer_model_weights_path,
            gemini_api_key,
            gemini_model,
            community_store_path,
        })
    }
}
