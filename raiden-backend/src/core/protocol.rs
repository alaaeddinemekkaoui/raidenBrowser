use tauri::http::{Response, ResponseBuilder};

pub fn handle_raiden_protocol(
    request: &tauri::http::Request,
) -> Result<Response, Box<dyn std::error::Error>> {
    let path = request.uri().path();
    
    let content = match path {
        "/home" | "/" => include_str!("../../raiden-frontend/src/pages/Home.html"),
        "/settings" => include_str!("../../raiden-frontend/src/pages/Settings.html"),
        "/about" => include_str!("../../raiden-frontend/src/pages/About.html"),
        _ => {
            return ResponseBuilder::new()
                .status(404)
                .mimetype("text/html")
                .body("404 - Page not found".as_bytes().to_vec())?
                .build();
        }
    };
    
    ResponseBuilder::new()
        .mimetype("text/html")
        .body(content.as_bytes().to_vec())?
        .build()
}
