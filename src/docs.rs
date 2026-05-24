// use utoipa::OpenApi;


// use crate::{
//     api::{
//         dto::todo_dto::{
//             CreateTodoRequest,
//             TodoResponse,
//             ErrorResponse,
//         },
//         handler::todo_handler::{
//             create_todo,
//             get_all_todos,
//             get_todo_by_id,
//             mark_done,
//             delete_todo,
//         },
//     },
// };

// #[derive(OpenApi)]
// #[openapi(
//     paths(
//         create_todo,
//         get_all_todos,
//         get_todo_by_id,
//         mark_done,
//         delete_todo
//     ),
//     components(
//         schemas(
//             CreateTodoRequest,
//             TodoResponse,
//             ErrorResponse
//         )
//     ),
//     tags(
//         (name = "Todos", description = "Todo management API")
//     )
// )]
// pub struct ApiDoc;

use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::handler::todo_handler::create_todo,
        crate::api::handler::todo_handler::get_all_todos,
        crate::api::handler::todo_handler::get_todo_by_id,
        crate::api::handler::todo_handler::mark_done,
        crate::api::handler::todo_handler::delete_todo
    ),
    components(
        schemas(
            crate::api::dto::todo_dto::CreateTodoRequest,
            crate::api::dto::todo_dto::TodoResponse,
            crate::api::dto::todo_dto::ErrorResponse
        )
    ),
    tags(
        (name = "Todos", description = "Todo management API")
    )
)]
pub struct ApiDoc;