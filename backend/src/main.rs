use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    env,
    net::SocketAddr,
    sync::{Arc, RwLock},
};
use tower_http::cors::CorsLayer;

type Db = Arc<RwLock<HashMap<String, Value>>>;

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/save/:id", post(guardar_partida))
        .route("/api/load/:id", get(cargar_partida))
        .layer(CorsLayer::permissive())
        .with_state(db);

    let port: u16 = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT debe ser un número");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Servidor Rust escuchando en http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "motor": "Rust + Axum" }))
}

async fn guardar_partida(
    Path(id): Path<String>,
    State(db): State<Db>,
    Json(estado): Json<Value>,
) -> Json<Value> {
    db.write().unwrap().insert(id.clone(), estado);
    Json(json!({ "ok": true, "id": id, "mensaje": "Partida guardada en Rust" }))
}

async fn cargar_partida(
    Path(id): Path<String>,
    State(db): State<Db>,
) -> Result<Json<Value>, StatusCode> {
    let mapa = db.read().unwrap();
    match mapa.get(&id) {
        Some(estado) => Ok(Json(estado.clone())),
        None => Err(StatusCode::NOT_FOUND),
    }
}
