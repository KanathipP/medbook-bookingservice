use axum::async_trait;
use uuid::Uuid;

use crate::domain::entities::appointments::AppointmentEntity;

#[async_trait]
pub trait AppointmentViewingRepository {
    async fn get_patient_appointments(&self, patient_id: Uuid) -> anyhow::Result<Vec<AppointmentEntity>>;
    async fn get_slots_appointments(&self, slot_ids: Vec<Uuid>) -> anyhow::Result<Vec<AppointmentEntity>>;
}