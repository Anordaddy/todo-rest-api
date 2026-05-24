use anyhow::Result;

use crate::{
    api::dto::todo_dto::{CreateTodoRequest, TodoResponse},
    repo::todo_repo::TodoRepo,
};

pub struct TodoUsecase<R: TodoRepo> {
    pub repo: R,
}

impl<R: TodoRepo> TodoUsecase<R> {

    pub async fn get_todo_by_id(
    &self,
    id: uuid::Uuid,
) -> anyhow::Result<TodoResponse> {
    self.repo.get_todo_by_id(id).await
}

pub async fn mark_done(
    &self,
    id: uuid::Uuid,
) -> anyhow::Result<TodoResponse> {
    self.repo.mark_done(id).await
}

pub async fn delete_todo(
    &self,
    id: uuid::Uuid,
) -> anyhow::Result<()> {
    self.repo.delete_todo(id).await
}



    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub async fn create_todo(
        &self,
        payload: CreateTodoRequest,
    ) -> Result<TodoResponse> {
        self.repo.create_todo(payload).await
    }

    pub async fn get_all_todos(&self) -> Result<Vec<TodoResponse>> {
        self.repo.get_all_todos().await
    }
}