use crate::{
    files, health,
    state::{AppState, S},
};
use actix_web::{App, HttpServer, Responder, dev::Server, get, web};
use std::net::TcpListener;

#[get("/")]
async fn index(state: S) -> impl Responder {
    state.bucket.clone() // temp
}

pub fn run(listener: TcpListener, state: AppState) -> std::io::Result<Server> {
    // created once here, then shared by every worker
    let state = web::Data::new(state);

    let server = HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(index)
            .configure(health::configure)
            .configure(files::configure)
    })
    .listen(listener)?
    .run();

    Ok(server)
}
