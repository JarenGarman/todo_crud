use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

/// Task to do.
#[derive(Deserialize, Serialize, FromRow, ToSchema, Clone, Debug)]
pub struct Todo {
    /// Unique id for the todo item.
    #[schema(example = 1)]
    pub id: i64,
    /// Description of the tasks to do.
    #[schema(example = "Remember to buy groceries")]
    pub note: String,
}
