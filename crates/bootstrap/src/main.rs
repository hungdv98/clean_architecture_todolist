mod config;
mod wiring;

use actix_web::{App, HttpServer, web};
use dotenvy::dotenv;
use log::info;

use interfaces::http::routes;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    let settings = config::Settings::from_env();
    let wired = wiring::wire(&settings).await;

    let bind_addr = settings.bind_addr.clone();
    info!("Starting server at http://{}", bind_addr);

    let shared_state = web::Data::new(wired.state);

    HttpServer::new(move || {
        App::new()
            .app_data(shared_state.clone())
            .configure(routes::configure)
    })
    .bind(bind_addr)?
    .run()
    .await
}
