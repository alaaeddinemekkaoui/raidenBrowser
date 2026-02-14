use tauri::http::{Request, Response, ResponseBuilder};

use super::{about, history, settings};

pub fn handle(request: &Request) -> Result<Response, Box<dyn std::error::Error>> {
    let path = request
        .uri()
        .path()
        .trim_start_matches('/')
        .to_lowercase();

    let body = match path.as_str() {
        "about" => about::render(),
        "settings" => settings::render(),
        "history" => history::render(),
        _ => not_found_page(),
    };

    ResponseBuilder::new()
        .status(if path == "about" || path == "settings" || path == "history" { 200 } else { 404 })
        .mimetype("text/html")
        .body(body.into_bytes())?
        .build()
}

fn not_found_page() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Raiden - 404</title>
    <style>
        body {
            font-family: Arial, sans-serif;
            background: #111;
            color: #eee;
            padding: 24px;
        }
        .card {
            max-width: 520px;
            margin: 0 auto;
            background: #1b1b1b;
            border: 1px solid #2a2a2a;
            border-radius: 8px;
            padding: 24px;
            text-align: center;
        }
    </style>
</head>
<body>
    <div class="card">
        <h1>404</h1>
        <p>Page not found.</p>
    </div>
</body>
</html>"#.to_string()
}
