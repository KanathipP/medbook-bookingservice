use axum::async_trait;
use chrono::NaiveDateTime;
use uuid::Uuid;

use crate::domain::entities::{appointments::AppointmentEntity, slots::SlotEntity};

#[async_trait]
pub trait SlotViewingRepository {
    async fn is_overlapping_slots_for_doctor_id(&self, start_time: NaiveDateTime, end_time: NaiveDateTime, doctor_id: i32) -> anyhow::Result<bool>;
    async fn get_doctor_slots(&self, doctor_id: i32) -> anyhow::Result<Vec<SlotEntity>>;
}