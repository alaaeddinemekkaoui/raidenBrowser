use crate::storage::history;

pub fn render() -> String {
    let items = history::get_history().unwrap_or_default();
    let mut list_items = String::new();

    if items.is_empty() {
        list_items.push_str("<li>No history yet.</li>");
    } else {
        for item in items.into_iter().rev().take(50) {
            let url = escape_html(&item.url);
            let title = if item.title.is_empty() {
                url.clone()
            } else {
                escape_html(&item.title)
            };
            let timestamp = escape_html(&item.timestamp);
            list_items.push_str(&format!(
                "<li><div class=\"title\">{}</div><div class=\"meta\">{} - {}</div></li>",
                title, url, timestamp
            ));
        }
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Raiden - History</title>
    <style>
        body {
            font-family: "Iowan Old Style", "Palatino Linotype", "Book Antiqua", Palatino, serif;
            background: #161410;
            color: #efe7da;
            padding: 32px;
            line-height: 1.6;
        }
        .card {
            max-width: 800px;
            margin: 0 auto;
            background: #1f1b15;
            border: 1px solid rgba(239, 231, 218, 0.12);
            border-radius: 14px;
            padding: 28px;
            box-shadow: 0 18px 36px rgba(0, 0, 0, 0.35);
        }
        h1 { margin: 0 0 12px; font-size: 26px; }
        ul { list-style: none; padding: 0; margin: 0; }
        li {
            padding: 12px 0;
            border-bottom: 1px solid rgba(239, 231, 218, 0.08);
            color: #c9bca8;
        }
        li:last-child { border-bottom: none; }
        .title { font-size: 15px; color: #efe7da; }
        .meta { font-size: 12px; color: #a39584; margin-top: 2px; }
    </style>
</head>
<body>
    <div class="card">
        <h1>History</h1>
        <ul>
            {list}
        </ul>
    </div>
</body>
</html>"#,
        list = list_items
    )
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace(''', "&#39;")
}
