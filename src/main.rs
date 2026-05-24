// use utoipa_swagger_ui::SwaggerUi;
// use actix_web::{App, HttpServer};
// use dotenvy::dotenv;
// use sea_orm::Database;
// use std::env;
// use utoipa::OpenApi;


// mod route;
// mod api;
// mod repo;
// mod usecase;
// mod entities;
// mod docs;

// #[actix_web::main]
// async fn main() -> std::io::Result<()> {
//     dotenv().ok();

//     let database_url =
//         env::var("DATABASE_URL").expect("DATABASE_URL must be set");

//     let host = env::var("HOST")
//         .unwrap_or("127.0.0.1".to_string());

//     let port = env::var("PORT")
//         .unwrap_or("8080".to_string());

//     let db = Database::connect(&database_url)
//         .await
//         .expect("Failed to connect to database");

//     HttpServer::new(move || {
//         App::new()
//             .app_data(actix_web::web::Data::new(db.clone()))
//             //.configure(route::config)
//             .configure(route::config)
// .service(
//     SwaggerUi::new("/swagger-ui/{_:.*}")
//         .url(
//             "/api-docs/openapi.json",
//             docs::ApiDoc::openapi(),
//         )
// )


//     })
//     .bind((host, port.parse().unwrap()))?
//     .run()
//     .await
// }


use actix_web::{web::Data, App, HttpServer};
use dotenvy::dotenv;
use sea_orm::Database;
use std::env;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod api;
mod docs;
mod entities;
mod repo;
mod route;
mod usecase;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let database_url =
        env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");

    let host =
        env::var("HOST")
            .unwrap_or_else(|_| "127.0.0.1".to_string());

    let port =
        env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string());

    let db = Database::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    println!("Server running at http://{}:{}", host, port);
    println!("Swagger UI: http://{}:{}/swagger-ui/", host, port);

    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(db.clone()))
            .configure(route::config)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url(
                        "/api-docs/openapi.json",
                        docs::ApiDoc::openapi(),
                    ),
            )
    })
    .bind((host, port.parse::<u16>().unwrap()))?
    .run()
    .await
}