//! The Ship pages of the web admin, for admins only: the Pipeline (`GET /v1/admin/ship`), the
//! chain from a commit of `main` to what players run, and the Forge (`GET /v1/admin/forge`).
//! What they read is [`crate::ship`].

use axum::{extract::State, routing::get, Json, Router};

use crate::{
    error::AppError,
    sessions::AdminSession,
    ship::{self, ForgePage, ShipView},
    AppState,
};

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/ship", get(pipeline))
        .route("/forge", get(forge))
}

/// `GET /v1/admin/ship`
async fn pipeline(
    State(state): State<AppState>,
    _session: AdminSession,
) -> Result<Json<ShipView>, AppError> {
    Ok(Json(ship::ship(&state).await?))
}

/// `GET /v1/admin/forge`
async fn forge(State(state): State<AppState>, _session: AdminSession) -> Json<ForgePage> {
    Json(ship::forge_page(&state).await)
}
