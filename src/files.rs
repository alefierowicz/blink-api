use crate::state::S;
use actix_web::{HttpResponse, Responder, get, web};
use aws_sdk_s3::primitives::DateTimeFormat;
use serde::Serialize;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(list);
}

#[derive(Serialize)]
struct FileItem {
    key: String,
    size: i64,
    last_modified: Option<String>,
}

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

#[get("/uploads")]
async fn upload(state: S) -> impl Responder {
    HttpResponse::InternalServerError().finish()
}
