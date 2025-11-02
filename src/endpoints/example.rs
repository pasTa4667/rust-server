use std::{fs, path::PathBuf};

use axum::{Router, extract::OriginalUri, http::StatusCode, response::IntoResponse, routing::get};

use crate::endpoints::BaseEndpoint;

pub struct ExampleEndpoint {
    path: String,
}

impl ExampleEndpoint {
    pub fn new(path: String) -> Self {
        Self { path }
    }
}

impl ExampleEndpoint {
    async fn get_data(OriginalUri(uri): OriginalUri) -> impl IntoResponse {
        // Map `/example/more` → `data/example/more.json`
        let route_path = uri.path().trim_start_matches('/');
        let mut file_path = PathBuf::from("data");
        file_path.push(route_path);
        file_path.set_extension("json");

        match fs::read_to_string(&file_path) {
            Ok(content) => (
                StatusCode::OK,
                [("Content-Type", "application/json")],
                content,
            )
                .into_response(),
            Err(_) => (
                StatusCode::NOT_FOUND,
                format!(
                    "Json file not found for route: {}",
                    file_path
                        .strip_prefix("data")
                        .unwrap_or(&file_path)
                        .display()
                ),
            )
                .into_response(),
        }
    }
}

impl BaseEndpoint for ExampleEndpoint {
    fn router(&self) -> Router {
        Router::new().route(&self.path, get(Self::get_data))
    }
}
