use poem::{
    get, listener::TcpListener, post, web::{Json, Path}, Route, Server
};
use poem::handler;
use store::Store;


pub mod request_input;
pub mod request_output;

use request_input::CreateWebsiteInput;
use request_output::CreateWebsiteOutput;

#[handler]
fn get_website(Path(name): Path<String>) -> String {
    format!("website: {name}")
}

#[handler]
fn create_website(data: Json<CreateWebsiteInput>) -> Json<CreateWebsiteOutput> {
    let s: Store = Store {};
    let id: String = s.create_website();
    let res: CreateWebsiteOutput = CreateWebsiteOutput {
        id
    };
    Json(res)
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new()
        .at("/website/:website_id", get(get_website))
        .at("/website", post(create_website));

    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .name("pingpong")
        .run(app)
        .await
}