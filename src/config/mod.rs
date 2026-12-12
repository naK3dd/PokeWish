use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppEnv {
    pub catalog_api_base_url: String,
    pub tcgplayer_affiliate_base_url: String,
    pub image_cdn_base_url: String,
    pub enable_holo_shaders: bool,
    pub default_batch_size: usize,
}

impl Default for AppEnv {
    fn default() -> Self {
        Self {
            catalog_api_base_url: "https://api.tcgdex.net/v2".to_string(),
            tcgplayer_affiliate_base_url: String::new(),
            image_cdn_base_url: String::new(),
            enable_holo_shaders: true,
            default_batch_size: 90,
        }
    }
}

fn read_env_var(key: &str) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(v) = std::env::var(key) {
            let trimmed = v.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    let _ = key;
    None
}

pub fn parse_env() -> AppEnv {
    let defaults = AppEnv::default();

    let catalog_raw = read_env_var("POKEWISH_CATALOG_API_BASE_URL")
        .or_else(|| read_env_var("TCG_CATALOG_API_BASE_URL"))
        .or_else(|| option_env!("POKEWISH_CATALOG_API_BASE_URL").map(|s| s.to_string()))
        .or_else(|| option_env!("TCG_CATALOG_API_BASE_URL").map(|s| s.to_string()));
    let catalog_api_base_url = match catalog_raw {
        Some(url) if url.starts_with("http://") || url.starts_with("https://") => {
            url.trim_end_matches('/').to_string()
        }
        Some(_) => return defaults,
        None => defaults.catalog_api_base_url.clone(),
    };

    let tcgplayer_affiliate_base_url = read_env_var("POKEWISH_TCGPLAYER_AFFILIATE_BASE_URL")
        .or_else(|| read_env_var("TCG_TCGPLAYER_AFFILIATE_BASE_URL"))
        .or_else(|| option_env!("POKEWISH_TCGPLAYER_AFFILIATE_BASE_URL").map(|s| s.to_string()))
        .or_else(|| option_env!("TCG_TCGPLAYER_AFFILIATE_BASE_URL").map(|s| s.to_string()))
        .unwrap_or_default();

    let image_cdn_base_url = read_env_var("POKEWISH_IMAGE_CDN_BASE_URL")
        .or_else(|| read_env_var("TCG_IMAGE_CDN_BASE_URL"))
        .or_else(|| option_env!("POKEWISH_IMAGE_CDN_BASE_URL").map(|s| s.to_string()))
        .or_else(|| option_env!("TCG_IMAGE_CDN_BASE_URL").map(|s| s.to_string()))
        .unwrap_or_default();

    let enable_holo_shaders = read_env_var("POKEWISH_ENABLE_HOLO_SHADERS")
        .or_else(|| read_env_var("TCG_ENABLE_HOLO_SHADERS"))
        .or_else(|| option_env!("POKEWISH_ENABLE_HOLO_SHADERS").map(|s| s.to_string()))
        .or_else(|| option_env!("TCG_ENABLE_HOLO_SHADERS").map(|s| s.to_string()))
        .map(|raw| raw.to_lowercase() != "false")
        .unwrap_or(true);

    let batch_raw = read_env_var("POKEWISH_DEFAULT_BATCH_SIZE")
        .or_else(|| read_env_var("TCG_DEFAULT_BATCH_SIZE"))
        .or_else(|| option_env!("POKEWISH_DEFAULT_BATCH_SIZE").map(|s| s.to_string()))
        .or_else(|| option_env!("TCG_DEFAULT_BATCH_SIZE").map(|s| s.to_string()));
    let default_batch_size = match batch_raw {
        Some(raw) => match raw.parse::<usize>() {
            Ok(n) if (10..=120).contains(&n) => n,
            Ok(0) => defaults.default_batch_size,
            _ => return defaults,
        },
        None => defaults.default_batch_size,
    };

    AppEnv {
        catalog_api_base_url,
        tcgplayer_affiliate_base_url,
        image_cdn_base_url,
        enable_holo_shaders,
        default_batch_size,
    }
}

pub fn app_env() -> &'static AppEnv {
    static ENV: OnceLock<AppEnv> = OnceLock::new();
    ENV.get_or_init(parse_env)
}
