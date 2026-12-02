use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/user", user);

    route.fallback(async || laravel::abort(404));
}

async fn user(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let bearer = request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let header = request
        .headers()
        .get("x-api-token")
        .and_then(|value| value.to_str().ok());
    let query = request.uri().query().and_then(|query| {
        url::form_urlencoded::parse(query.as_bytes())
            .find(|(name, _)| name == "api_token")
            .map(|(_, value)| value.into_owned())
    });
    let token = bearer
        .or(header)
        .or(query.as_deref())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| laravel::abort(401))?;
    let user = User::query()
        .filter(User::api_token.eq(token))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(401))?;
    Ok(Json(json!(user)))
}
