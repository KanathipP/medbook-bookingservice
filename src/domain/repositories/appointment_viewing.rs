use axum::async_trait;
use uuid::Uuid;

use crate::domain::value_objects::appointment_model::AppointmentWithSlotTime;


#[async_trait]
pub trait AppointmentViewingRepository {
    async fn appointments_counting_by_slot_id(&self, slot_id: Uuid) -> anyhow::Result<i64>;
    async fn get_patient_appointments_with_slot_time(&self, patient_id: i32) -> anyhow::Result<Vec<AppointmentWithSlotTime>>;
    async fn get_slots_appointments_with_slot_time(&self, slot_ids: Vec<Uuid>) -> anyhow::Result<Vec<AppointmentWithSlotTime>>;
}