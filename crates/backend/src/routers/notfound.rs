use crate::models::response::Response;
use axum::Json;

pub async fn notfound() -> Json<Response<&'static str>> {
    Json(Response::ok("Not Found"))
}
