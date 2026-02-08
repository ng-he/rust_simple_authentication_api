use simple_authentication_api::cmd;


#[tokio::main]
async fn main() {
    cmd::routes::run().await;
}
