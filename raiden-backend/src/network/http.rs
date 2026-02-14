pub struct HttpClient {
    pub timeout: u64,
    pub follow_redirects: bool,
}

impl HttpClient {
    pub fn new() -> Self {
        HttpClient {
            timeout: 30,
            follow_redirects: true,
        }
    }

    pub fn get(&self, _url: &str) -> Result<String, String> {
        // TODO: Implement HTTP GET
        Ok(String::new())
    }

    pub fn post(&self, _url: &str, _data: &str) -> Result<String, String> {
        // TODO: Implement HTTP POST
        Ok(String::new())
    }
}
