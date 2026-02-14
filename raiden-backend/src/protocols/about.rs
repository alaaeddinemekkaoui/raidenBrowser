pub fn render() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Raiden - About</title>
    <style>
        body {
            font-family: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, serif;
            background: #161410;
            color: #efe7da;
            padding: 32px;
            line-height: 1.6;
        }
        .card {
            max-width: 720px;
            margin: 0 auto;
            background: #1f1b15;
            border: 1px solid rgba(239, 231, 218, 0.12);
            border-radius: 14px;
            padding: 28px;
            box-shadow: 0 18px 36px rgba(0, 0, 0, 0.35);
        }
        h1 {
            margin: 0 0 6px;
            font-size: 28px;
            letter-spacing: 1px;
        }
        p {
            margin: 10px 0;
            color: #c9bca8;
        }
        .muted {
            font-size: 12px;
            color: #a39584;
            text-transform: uppercase;
            letter-spacing: 1px;
        }
    </style>
</head>
<body>
    <div class="card">
        <div class="muted">Raiden Browser</div>
        <h1>Version 0.1</h1>
        <p>Powered by Rust ⚡</p>
        <p>Desktop shell built with Tauri and WebView.</p>
    </div>
</body>
</html>"#.to_string()
}
