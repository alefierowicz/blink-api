use actix_web::web;

pub struct AppState {
    pub s3_client: aws_sdk_s3::Client,
    pub bucket: String,
}

pub type S = web::Data<AppState>;
