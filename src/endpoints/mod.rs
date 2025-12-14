pub mod example;

use axum::Router;
use axum::routing::get;

use crate::endpoints::example::ExampleEndpoint;
use crate::proxy::proxy_handler::proxy_handler;
use tower_http::cors::CorsLayer;

/// returns all registered routes for existing endpoints
pub fn registered_routes() -> Router {
    // add other endpoints here
    let example_endpoint = ExampleEndpoint::new("/example".to_string());

    // add other routes in this merge function
    Router::new()
        .merge(example_endpoint.router())
        .merge(Router::new().route("/proxy/*path", get(proxy_handler)))
        .layer(CorsLayer::permissive())
}

/// Base Endpoint to implement for all other endpoints
pub trait BaseEndpoint {
    fn router(&self) -> Router;
}
