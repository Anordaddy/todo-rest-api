// use actix_web::web;

// pub fn config(cfg: &mut web::ServiceConfig) {
//     cfg.service(
//         web::scope("/api")
//     );
// }

// use actix_web::web;

// use crate::api::handler::todo_handler;

// pub fn config(cfg: &mut web::ServiceConfig) {

//     cfg.service(
//         web::scope("/api")
//             .service(
//                 web::scope("/todos")
//                     .route(
//                         "",
//                         web::post().to(todo_handler::create_todo),
                    // )
                    // .route(
                    //     "",
                    //     web::get().to(todo_handler::get_all_todos),
//                     )
//             )
//     );
// }

use actix_web::web;

use crate::api::handler::todo_handler;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/todos")
            .route("", web::post().to(todo_handler::create_todo))
            .route("", web::get().to(todo_handler::get_all_todos))
            .route("/{id}", web::get().to(todo_handler::get_todo_by_id))
            .route("/{id}/done", web::patch().to(todo_handler::mark_done))
            .route("/{id}", web::delete().to(todo_handler::delete_todo))
    );
}