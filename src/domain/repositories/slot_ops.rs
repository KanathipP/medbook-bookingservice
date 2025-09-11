use axum::async_trait;
use uuid::Uuid;

use crate::domain::entities::slots::{AddSlotEntity, SlotEntity};

#[async_trait]
pub trait SlotOpsRepository {
    async fn add(&self, add_slot_entity: AddSlotEntity) -> anyhow::Result<Uuid>;
    async fn remove(&self, id: Uuid) -> anyhow::Result<()>;
}