pub struct AppState {
    pub s3: aws_sdk_s3::Client,
    pub bucket: String,
}
