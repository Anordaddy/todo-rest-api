// use chrono::{DateTime, Utc};
// use serde::{Deserialize, Serialize};
// use utoipa::ToSchema;
// use uuid::Uuid;

// #[derive(Debug, Deserialize, ToSchema)]
// pub struct CreateTodoRequest {
//     pub title: String,
// }

// #[derive(Debug, Serialize, ToSchema)]
// pub struct TodoResponse {
//     pub id: Uuid,
//     pub title: String,
//     pub done: bool,
//     pub created_at: DateTime<Utc>,
// }

// #[derive(Debug, Serialize, ToSchema)]
// pub struct ErrorResponse {
//     pub error: String,
// }

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateTodoRequest {
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TodoResponse {
    pub id: Uuid,
    pub title: String,
    pub done: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
}