use aws_config::BehaviorVersion;
use blink_api::startup::run;
use blink_api::state::AppState;
use std::net::TcpListener;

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
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    run(
        listener,
        AppState {
            s3_client,
            bucket: s3_bucket_name,
        },
    )?
    .await
}
