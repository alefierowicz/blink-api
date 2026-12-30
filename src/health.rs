use crate::state::S;
use actix_web::{HttpResponse, Responder, get, web};
use serde_json::json;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(healthz);
    cfg.service(livez);
}

/// readiness check
#[get("/healthz")]
async fn healthz(state: S) -> impl Responder {
    match state
        .s3_client
        .head_bucket()
        .bucket(&state.bucket)
        .send()
        .await
    {
        Ok(_) => HttpResponse::Ok().json(json!({"status":"ok"})),
        Err(e) => {
            eprintln!("{e:?}");
            HttpResponse::ServiceUnavailable().finish()
        }
    }
}

/// liveness check
#[get("/livez")]
async fn livez() -> impl Responder {
    HttpResponse::Ok().finish()
}
