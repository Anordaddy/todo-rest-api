//use chrono::{DateTime, Utc};
use anyhow::{anyhow, Result};
use async_trait::async_trait;
use sea_orm::{
    ActiveModelTrait, DatabaseConnection, EntityTrait, Set,
};

use crate::{
    api::dto::todo_dto::{CreateTodoRequest, TodoResponse},
    entities::todos,
};

#[async_trait]
pub trait TodoRepo: Send + Sync {

    async fn create_todo(
        &self,
        payload: CreateTodoRequest,
    ) -> Result<TodoResponse>;

    async fn get_all_todos(&self) -> Result<Vec<TodoResponse>>;

    async fn get_todo_by_id(
        &self,
        id: uuid::Uuid,
    ) -> Result<TodoResponse>;

    async fn mark_done(
        &self,
        id: uuid::Uuid,
    ) -> Result<TodoResponse>;

    async fn delete_todo(
        &self,
        id: uuid::Uuid,
    ) -> Result<()>;


}



pub struct PostgresTodoRepo {
    pub db: DatabaseConnection,
}

impl PostgresTodoRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]

impl TodoRepo for PostgresTodoRepo {


    async fn get_todo_by_id(
    &self,
    id: uuid::Uuid,
) -> Result<TodoResponse> {

    let todo = todos::Entity::find_by_id(id)
        .one(&self.db)
        .await?;

    match todo {
        Some(t) => Ok(TodoResponse {
            id: t.id,
            title: t.title,
            done: t.done.unwrap_or(false),
            created_at: t.created_at.unwrap().into(),
        }),
        None => Err(anyhow!("Todo not found")),
    }
}



    async fn mark_done(
    &self,
    id: uuid::Uuid,
) -> Result<TodoResponse> {

    let mut todo: todos::ActiveModel = todos::Entity::find_by_id(id)
        .one(&self.db)
        .await?
        .ok_or(anyhow!("Todo not found"))?
        .into();

    todo.done = Set(Some(true));

    let updated = todo.update(&self.db).await?;

    Ok(TodoResponse {
        id: updated.id,
        title: updated.title,
        done: updated.done.unwrap_or(false),
        created_at: updated.created_at.unwrap().into(),
    })
}

    async fn delete_todo(
    &self,
    id: uuid::Uuid,
) -> Result<()> {

    let result = todos::Entity::delete_by_id(id)
        .exec(&self.db)
        .await?;

    if result.rows_affected == 0 {
        return Err(anyhow!("Todo not found"));
    }

    Ok(())
}

    // async fn delete_todo(
//     &self,
    // id: uuid::Uuid,
// ) -> Result<()> {
// 
    // let todo = todos::Entity::find_by_id(id)
        // .one(&self.db)
        // .await?;
// 
    // match todo {
        // Some(t) => {
            // t.delete(&self.db).await?;
            // Ok(())
        // }
        // None => Err(anyhow!("Todo not found")),
    // }
// }




    async fn create_todo(
        &self,
        payload: CreateTodoRequest,
    ) -> Result<TodoResponse> {

        if payload.title.trim().is_empty() {
            return Err(anyhow!("Title cannot be empty"));
        }

        let todo = todos::ActiveModel {
            title: Set(payload.title),
            ..Default::default()
        };

        let inserted = todo.insert(&self.db).await?;

        Ok(TodoResponse {
            id: inserted.id,
            title: inserted.title,
            done: inserted.done.unwrap_or(false),
            created_at: inserted.created_at.unwrap().into(),
        })
    }

    async fn get_all_todos(&self) -> Result<Vec<TodoResponse>> {

        let todos = todos::Entity::find()
            .all(&self.db)
            .await?;

        Ok(
            todos
                .into_iter()
                .map(|todo| TodoResponse {
                    id: todo.id,
                    title: todo.title,
                    done: todo.done.unwrap_or(false),
                    created_at: todo.created_at.unwrap().into(),
                })
                .collect(),
        )
    }
}