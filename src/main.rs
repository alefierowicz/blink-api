mod state;
use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use aws_config::BehaviorVersion;
use aws_sdk_s3::primitives::DateTimeFormat;
use serde::Serialize;
use serde_json::json;
use state::AppState;

#[derive(Serialize)]
struct FileItem { key: String, size: i64, last_modified: Option<String> }

type S = web::Data<AppState>;
#[get("/")]
async fn index(state: S) -> impl Responder {
    state.bucket.clone() // temp
}

#[get("/healthz")]
async fn healthz(state: S) -> impl Responder {
    match state.s3_client.head_bucket().bucket(&state.bucket).send().await {
        Ok(_) => HttpResponse::Ok().json(json!({"status":"ok"})),
        Err(e) => {
            eprintln!("{e:?}");
            HttpResponse::ServiceUnavailable().finish()
        }
    }
}

#[get("/files")]
async fn files(state:S) -> impl Responder {
    let mut response = state.s3_client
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
                        last_modified: object.last_modified().and_then(|t| t.fmt(DateTimeFormat::DateTime).ok())
                    });
                }
            }
            Err(e) => { eprintln!("{e:?}"); return HttpResponse::InternalServerError().finish(); },
        }
    }
    HttpResponse::Ok().json(items)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // reading from env vars
    let s3_bucket_name = std::env::var("S3_BUCKET").expect("S3_BUCKET env variable not set.");
    let s3_endpoint = std::env::var("S3_ENDPOINT").ok(); // optional since its only for minIO 
    let shared = aws_config::defaults(BehaviorVersion::latest()).load().await;
    let mut builder = aws_sdk_s3::config::Builder::from(&shared);

    if let Some(ep) = s3_endpoint {
        builder = builder.endpoint_url(ep).force_path_style(true);
    }

    let s3_client = aws_sdk_s3::Client::from_conf(builder.build());
    let state = web::Data::new(AppState {
        s3_client,
        bucket: s3_bucket_name,
    });

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(index)
            .service(healthz)
            .service(files)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
