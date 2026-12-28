use crate::state::S;
use actix_web::{HttpResponse, Responder, get, post, web};
use aws_sdk_s3::{presigning::PresigningConfig, primitives::DateTimeFormat};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

const UPLOAD_EXPIRY_SEC: u64 = 600;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(list).service(upload);
}

/// single file stored in S3
#[derive(Serialize)]
struct FileItem {
    key: String,
    size: i64,
    last_modified: Option<String>,
}
/// parameters passed into upload that are used to generate a presigned URL
#[derive(Deserialize)]
struct UploadRequest {
    filename: String,
    content_type: String,
}

/// response containing the presigned URL, the item's key & the expiry time.
#[derive(Serialize)]
struct UploadResponse {
    key: String,
    url: String,
    expires_in: u64,
}

/// returns a list of all the files currently in the bucket as json
#[get("/files")]
async fn list(state: S) -> impl Responder {
    let mut response = state
        .s3_client
        .list_objects_v2()
        .bucket(&state.bucket)
        .max_keys(10)
        .into_paginator()
        .send();

    let mut items: Vec<FileItem> = Vec::new();

    while let Some(result) = response.next().await {
        match result {
            Ok(output) => {
                for object in output.contents() {
                    items.push(FileItem {
                        key: object.key().unwrap_or_default().to_string(),
                        size: object.size().unwrap_or(0),
                        last_modified: object
                            .last_modified()
                            .and_then(|t| t.fmt(DateTimeFormat::DateTime).ok()),
                    });
                }
            }
            Err(e) => {
                eprintln!("{e:?}");
                return HttpResponse::InternalServerError().finish();
            }
        }
    }

    HttpResponse::Ok().json(items)
}

/// generates a presigned URL for the file described by body
#[post("/uploads")]
async fn upload(state: S, body: web::Json<UploadRequest>) -> impl Responder {
    // invalid filenames getting bad req
    if body.filename.contains('/') || body.filename.contains('\\') || body.filename.is_empty() {
        return HttpResponse::BadRequest().json(json!({
            "error": "invalid filename"
        }));
    }

    // presigned url expiry config
    let cfg = match PresigningConfig::expires_in(std::time::Duration::from_secs(UPLOAD_EXPIRY_SEC))
    {
        Ok(result) => result,
        Err(e) => {
            eprintln!("failed to create presigning config: {:?}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };
    let key = Uuid::new_v4().to_string();
    let request = state
        .s3_client
        .put_object()
        .bucket(&state.bucket)
        .key(key.clone())
        .content_type(body.content_type.clone())
        .presigned(cfg)
        .await;

    match request {
        Ok(response) => HttpResponse::Ok().json({
            UploadResponse {
                key,
                url: response.uri().to_string(),
                expires_in: UPLOAD_EXPIRY_SEC,
            }
        }),
        Err(e) => {
            eprintln!("failed to generate presigned url: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
