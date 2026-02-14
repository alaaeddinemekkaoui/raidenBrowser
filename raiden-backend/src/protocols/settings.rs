pub fn render() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Raiden - Settings</title>
    <style>
        body {
            font-family: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, serif;
            background: #161410;
            color: #efe7da;
            padding: 32px;
            line-height: 1.6;
        }
        .card {
            max-width: 760px;
            margin: 0 auto;
            background: #1f1b15;
            border: 1px solid rgba(239, 231, 218, 0.12);
            border-radius: 14px;
            padding: 28px;
            box-shadow: 0 18px 36px rgba(0, 0, 0, 0.35);
        }
        h1 { margin: 0 0 12px; font-size: 26px; }
        .item { margin: 12px 0; color: #c9bca8; }
        .label { display: block; font-size: 12px; letter-spacing: 1px; text-transform: uppercase; color: #a39584; }
    </style>
</head>
<body>
    <div class="card">
        <h1>Settings</h1>
        <div class="item"><span class="label">Theme</span>Dark / Light</div>
        <div class="item"><span class="label">Search Engine</span>Google / DuckDuckGo / Bing</div>
        <div class="item"><span class="label">Startup Page</span>raiden://about</div>
    </div>
</body>
</html>"#.to_string()
}
