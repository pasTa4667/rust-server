use axum::{extract::OriginalUri, http::StatusCode, response::IntoResponse};
use reqwest::Client;
use std::{fs, path::PathBuf};

pub async fn proxy_handler(OriginalUri(uri): OriginalUri) -> impl IntoResponse {
    let integration_base = "https://integration.api.example.com";

    let relative_path = uri.path().trim_start_matches('/');
    let cache_path = format!("cache/{}.json", relative_path.replace('/', "_"));

    let cache_file = PathBuf::from(&cache_path);

    // Serve cached response if exists
    if let Ok(cached) = fs::read_to_string(&cache_file) {
        return (
            StatusCode::OK,
            [("X-Cache", "HIT"), ("Content-Type", "application/json")],
            cached,
        )
            .into_response();
    }

    // 2️⃣ Otherwise fetch from integration
    let url = format!("{}/{}", integration_base, relative_path);
    let client = Client::new();

    match client.get(url).send().await {
        Ok(resp) => match resp.text().await {
            Ok(body) => {
                // 3️⃣ Save to cache
                fs::create_dir_all("cache").ok();
                fs::write(&cache_file, &body).ok();

                (
                    StatusCode::OK,
                    [("X-Cache", "MISS"), ("Content-Type", "application/json")],
                    body,
                )
                    .into_response()
            }
            Err(_) => (StatusCode::BAD_GATEWAY, "Failed to read response").into_response(),
        },
        Err(_) => (StatusCode::BAD_GATEWAY, "Failed to fetch integration API").into_response(),
    }
}
