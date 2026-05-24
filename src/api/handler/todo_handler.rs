use actix_web::{web, HttpResponse, Responder};
use sea_orm::DatabaseConnection;

use crate::{
    api::dto::todo_dto::{
        CreateTodoRequest,
        //TodoResponse,
        ErrorResponse,
    },
    repo::todo_repo::PostgresTodoRepo,
    usecase::todo_usecase::TodoUsecase,
};


#[utoipa::path(
    post,
    path = "/api/todos",
    request_body = CreateTodoRequest,
    responses(
        (status = 201, description = "Todo created", body = TodoResponse),
        (status = 400, description = "Bad request", body = ErrorResponse)
    ),
    tag = "Todos"
)]



pub async fn create_todo(
    db: web::Data<DatabaseConnection>,
    payload: web::Json<CreateTodoRequest>,
) -> impl Responder {

    let repo = PostgresTodoRepo::new(db.get_ref().clone());

    let usecase = TodoUsecase::new(repo);

    match usecase.create_todo(payload.into_inner()).await {

        Ok(todo) => {
            HttpResponse::Created().json(todo)
        }

        Err(err) => {
            HttpResponse::BadRequest().json(
                ErrorResponse {
                    error: err.to_string(),
                }
            )
        }
    }
}


#[utoipa::path(
    get,
    path = "/api/todos",
    responses(
        (status = 200, description = "List all todos", body = [TodoResponse])
    ),
    tag = "Todos"
)]


pub async fn get_all_todos(
    db: web::Data<DatabaseConnection>,
) -> impl Responder {

    let repo = PostgresTodoRepo::new(db.get_ref().clone());

    let usecase = TodoUsecase::new(repo);

    match usecase.get_all_todos().await {

        Ok(todos) => {
            HttpResponse::Ok().json(todos)
        }

        Err(err) => {
            HttpResponse::InternalServerError().json(
                ErrorResponse {
                    error: err.to_string(),
                }
            )
        }
    }
}


#[utoipa::path(
    get,
    path = "/api/todos/{id}",
    params(
        ("id" = uuid::Uuid, Path, description = "Todo ID")
    ),
    responses(
        (status = 200, body = TodoResponse),
        (status = 404, body = ErrorResponse)
    ),
    tag = "Todos"
)]


pub async fn get_todo_by_id(
    db: web::Data<DatabaseConnection>,
    id: web::Path<uuid::Uuid>,
) -> impl Responder {

    let repo = PostgresTodoRepo::new(db.get_ref().clone());
    let usecase = TodoUsecase::new(repo);

    match usecase.get_todo_by_id(id.into_inner()).await {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(e) => HttpResponse::NotFound().json(ErrorResponse {
            error: e.to_string(),
        }),
    }
}

#[utoipa::path(
    patch,
    path = "/api/todos/{id}/done",
    params(
        ("id" = uuid::Uuid, Path, description = "Todo ID")
    ),
    responses(
        (status = 200, body = TodoResponse),
        (status = 404, body = ErrorResponse)
    ),
    tag = "Todos"
)]


pub async fn mark_done(
    db: web::Data<DatabaseConnection>,
    id: web::Path<uuid::Uuid>,
) -> impl Responder {

    let repo = PostgresTodoRepo::new(db.get_ref().clone());
    let usecase = TodoUsecase::new(repo);

    match usecase.mark_done(id.into_inner()).await {
        Ok(todo) => HttpResponse::Ok().json(todo),
        Err(e) => HttpResponse::NotFound().json(ErrorResponse {
            error: e.to_string(),
        }),
    }
}



#[utoipa::path(
    delete,
    path = "/api/todos/{id}",
    params(
        ("id" = uuid::Uuid, Path, description = "Todo ID")
    ),
    responses(
        (status = 204, description = "Todo deleted"),
        (status = 404, body = ErrorResponse)
    ),
    tag = "Todos"
)]


pub async fn delete_todo(
    db: web::Data<DatabaseConnection>,
    id: web::Path<uuid::Uuid>,
) -> impl Responder {

    let repo = PostgresTodoRepo::new(db.get_ref().clone());
    let usecase = TodoUsecase::new(repo);

    match usecase.delete_todo(id.into_inner()).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::NotFound().json(ErrorResponse {
            error: e.to_string(),
        }),
    }
}