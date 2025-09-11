use axum::async_trait;
use uuid::Uuid;

use crate::domain::entities::appointments::{AddAppointmentEntity, AppointmentEntity};

#[async_trait]
pub trait AppointmentOpsRepository {
    async fn create(&self, add_appointment_entity: AddAppointmentEntity) -> anyhow::Result<AppointmentEntity>;
    async fn remove(&self, id: Uuid) -> anyhow::Result<()>;
}