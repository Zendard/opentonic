use axum::http::{HeaderMap, StatusCode};

pub async fn get_version(headers: HeaderMap) -> Result<String, StatusCode> {
    let _user = headers
        .get("X-Forwarded-User")
        .ok_or(StatusCode::UNAUTHORIZED)?
        .to_str()
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    return Ok(env!("CARGO_PKG_VERSION").to_string());
}
