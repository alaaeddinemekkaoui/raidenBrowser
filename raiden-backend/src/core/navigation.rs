use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationRequest {
    pub url: String,
    pub tab_id: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationResponse {
    pub success: bool,
    pub url: String,
    pub message: String,
}

pub fn validate_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    
    // Check if it's a valid URL
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Ok(trimmed.to_string())
    } else if trimmed.starts_with("raiden://") {
        Ok(trimmed.to_string())
    } else if trimmed.contains('.') {
        Ok(format!("https://{}", trimmed))
    } else {
        // Treat as search query
        Ok(format!("https://www.google.com/search?q={}", 
                  urlencoding::encode(trimmed)))
    }
}

pub fn navigate(request: NavigationRequest) -> NavigationResponse {
    match validate_url(&request.url) {
        Ok(url) => NavigationResponse {
            success: true,
            url,
            message: "Navigation successful".to_string(),
        },
        Err(e) => NavigationResponse {
            success: false,
            url: String::new(),
            message: e,
        },
    }
}
