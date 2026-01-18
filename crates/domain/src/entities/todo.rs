use crate::{DomainError, DomainResult, TodoId, TodoTitle, UserId};
use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub struct Todo {
    pub id: TodoId,
    pub user_id: UserId,
    pub title: TodoTitle,
    pub done: bool,

    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
    pub completed_at: Option<OffsetDateTime>,
}

impl Todo {
    pub fn new(id: TodoId, user_id: UserId, title: TodoTitle, now: OffsetDateTime) -> Self {
        Self {
            id,
            user_id,
            title,
            done: false,
            created_at: now,
            updated_at: now,
            completed_at: None,
        }
    }

    fn touch(&mut self, now: OffsetDateTime) {
        self.updated_at = now;
    }

    pub fn rename(&mut self, title: TodoTitle, now: OffsetDateTime) -> DomainResult<()> {
        self.title = title;
        self.touch(now);
        Ok(())
    }

    pub fn mark_done(&mut self, now: OffsetDateTime) -> DomainResult<()> {
        if self.done {
            return Err(DomainError::TodoAlreadyDone);
        }
        self.done = true;
        self.completed_at = Some(now);
        self.touch(now);
        Ok(())
    }

    pub fn mark_undone(&mut self, now: OffsetDateTime) -> DomainResult<()> {
        if !self.done {
            return Err(DomainError::TodoNotDone);
        }
        self.done = false;
        self.completed_at = None;
        self.touch(now);
        Ok(())
    }
}
