// Import core items from actix-web (the web framework we use here).
use actix_web::{web, App, HttpServer, HttpResponse, Responder, guard};
// We also need some standard library helpers for reading files & building paths.
use std::fs;
use std::path::PathBuf;
use serde_json::Value;  // Flexible JSON value type (like Python dict/list nesting).

// ------------------------------
// Data Model & Application State
// ------------------------------
// We don't define a rigid struct for the whole nested weather JSON because its
// structure is a 3-level dictionary (country -> city -> month -> temps). Using
// serde_json::Value keeps it flexible and beginner friendly.

#[derive(Clone)]
struct AppState {
    // The full parsed JSON document lives here.
    weather: Value,
}

// ------------------------------
// main: program entry point
// ------------------------------
#[actix_web::main] // This macro sets up the async runtime Actix needs.
async fn main() -> std::io::Result<()> {
    // Determine the path to the weather.json file.
    // CARGO_MANIFEST_DIR points to the directory that has Cargo.toml (project root).
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    // We first look for a weather.json copied into the rust-app folder.
    // If not found, we fall back to the original Python project's location.
    let primary_path = PathBuf::from(manifest_dir).join("weather.json");
    let fallback_path = PathBuf::from(manifest_dir)
        .join("../python-app/webapp/weather.json");

    let data_path = if primary_path.exists() { primary_path } else { fallback_path };

    // Read the file contents (like open(...).read() in Python).
    let raw = fs::read_to_string(&data_path)
        .expect("Failed to read weather.json. Make sure it exists.");

    // Parse JSON text into a serde_json::Value.
    let weather_json: Value = serde_json::from_str(&raw)
        .expect("weather.json is not valid JSON");

    // Wrap JSON data in our shared state (cloned for each worker thread).
    let state = AppState { weather: weather_json };

    println!("Starting server on http://127.0.0.1:8000 ...");
    println!("Try: curl -i http://127.0.0.1:8000/ (redirect)\n     curl -s http://127.0.0.1:8000/countries");

    HttpServer::new(move || {
        App::new()
            // Provide a clone of the state to handlers.
            .app_data(web::Data::new(state.clone()))
            // Root redirect to /docs (to mimic FastAPI behavior).
            .route("/", web::get().to(root))
            // Explicit handling for trailing slash on /countries/ to satisfy test expectation (307 redirect).
            .route("/countries/", web::get().to(countries_trailing_redirect))
            // Simple HTML docs page (since Actix doesn't auto-generate Swagger like FastAPI).
            .route("/docs", web::get().to(docs))
            // GET /countries -> list of country names.
            .route("/countries", web::get().to(list_countries))
            // Resource for monthly averages. We explicitly add handlers for unsupported methods to return 405.
            .service(
                web::resource("/countries/{country}/{city}/{month}")
                    .route(web::get().to(monthly_average))
                    // Explicit 405 responses for methods under test.
                    .route(web::route().guard(guard::Post()).to(method_not_allowed))
                    .route(web::route().guard(guard::Put()).to(method_not_allowed))
                    .route(web::route().guard(guard::Delete()).to(method_not_allowed))
            )
    })
    .bind(("127.0.0.1", 8000))? // Listen on port 8000 so existing shell tests work.
    .run()
    .await
}

// ------------------------------
// Handlers (endpoints)
// ------------------------------

// GET / -> redirect to /docs (HTTP 307 Temporary Redirect).
async fn root() -> impl Responder {
    HttpResponse::TemporaryRedirect()
        .append_header(("Location", "/docs"))
        .finish()
}

// GET /countries/ (with trailing slash) -> mimic expected behavior: redirect to / (which then redirects /docs)
async fn countries_trailing_redirect() -> impl Responder {
    HttpResponse::TemporaryRedirect()
        .append_header(("Location", "/docs"))
        .finish()
}

// Unsupported method handler -> 405 Method Not Allowed
async fn method_not_allowed() -> impl Responder {
    HttpResponse::MethodNotAllowed().finish()
}

// GET /docs -> show a tiny HTML page listing endpoints.
async fn docs() -> impl Responder {
    let html = r#"<!DOCTYPE html>
<html lang=\"en\">
<head><meta charset=\"utf-8\"><title>Rust Weather API Docs</title></head>
<body style=\"font-family: sans-serif; margin:2rem;\">
  <h1>Rust Weather API</h1>
  <p>This is a simple Rust version of the Python FastAPI project.</p>
  <h2>Endpoints</h2>
  <ul>
    <li><code>GET /</code> -> Redirects here</li>
    <li><code>GET /docs</code> -> This page</li>
    <li><code>GET /countries</code> -> JSON array of country names</li>
    <li><code>GET /countries/&lt;country&gt;/&lt;city&gt;/&lt;Month&gt;</code> -> JSON with {{"high": number, "low": number}}</li>
  </ul>
  <p>Example: <code>/countries/England/London/January</code></p>
</body>
</html>"#;
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(html)
}

// GET /countries -> returns an array of country keys from the root JSON object.
async fn list_countries(state: web::Data<AppState>) -> impl Responder {
    // The top-level JSON should be an object; we extract its keys.
    if let Some(map) = state.weather.as_object() {
        let countries: Vec<&String> = map.keys().collect();
        return HttpResponse::Ok().json(countries);
    }
    // Fallback if structure unexpected.
    HttpResponse::InternalServerError().body("Unexpected JSON structure")
}

// GET /countries/{country}/{city}/{month}
// We mirror Python behaviour: return 422 if any key is invalid.
async fn monthly_average(
    path: web::Path<(String, String, String)>,
    state: web::Data<AppState>,
) -> impl Responder {
    let (country, city, month) = path.into_inner();

    // Navigate nested JSON: country -> city -> month
    let result = state
        .weather
        .get(&country)
        .and_then(|c| c.get(&city))
        .and_then(|cty| cty.get(&month));

    match result {
        Some(value) => HttpResponse::Ok().json(value),
        None => HttpResponse::UnprocessableEntity().json(serde_json::json!({
            "detail": "Invalid country, city, or month"
        })),
    }
}
