use std::net::TcpListener;

use aws_config::{Region, retry::RetryConfig};
use aws_sdk_s3::{Client, config::Credentials};
use blink_api::startup::run;
use blink_api::state::AppState;

async fn spawn_app(s3_endpoint: &str) -> String {
    // build s3 config & init client
    let config_builder = aws_sdk_s3::Config::builder()
        .behavior_version_latest()
        .region(Region::new("us-east-1"))
        .credentials_provider(Credentials::new(
            "devuser",
            "devpassword123",
            None,
            None,
            "test",
        ))
        .endpoint_url(s3_endpoint)
        .retry_config(RetryConfig::disabled())
        .force_path_style(true)
        .build();

    let s3_client = Client::from_conf(config_builder);

    // bind to port, get address
    let listener = TcpListener::bind("127.0.0.1:0").expect("failed to bind to random port");
    let port = listener.local_addr().expect("failed to fetch port").port();
    let address = format!("http://127.0.0.1:{}", port);

    // spawn app & return address
    let server = run(
        listener,
        AppState {
            s3_client,
            bucket: "blink-dev".into(),
        },
    )
    .expect("failed to start server.");

    let _ = tokio::spawn(server);
    address
}

#[tokio::test]
async fn liveness_check_works() {
    // nothing listening on port 1, S3 isnt live but the app itself is
    let address = spawn_app("http://localhost:1").await;
    let response = reqwest::get(format!("{}/livez", address))
        .await
        .expect("failed to send GET to /livez");

    assert_eq!(response.status().as_u16(), 200)

}

#[tokio::test]
async fn health_check_works() {
    let address = spawn_app("http://localhost:9000").await;

    let response = reqwest::get(format!("{}/healthz", address))
        .await
        .expect("failed to send GET to /healthz");

    assert_eq!(response.status().as_u16(), 200)
}

#[tokio::test]
async fn health_check_returns_503_when_s3_unreachable() {
    let address = spawn_app("http://localhost:1").await;

    let response = reqwest::get(format!("{}/healthz", address))
        .await
        .expect("failed to send GET to /healthz");

    assert_eq!(response.status().as_u16(), 503)
}
