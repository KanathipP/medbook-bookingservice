use axum::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait AppointmentLedgerRepository {
    async fn to_ready(&self, id: Uuid) -> anyhow::Result<Uuid>;
    async fn to_waiting_for_prescription(&self, id: Uuid) -> anyhow::Result<Uuid>;
    async fn to_completed(&self, id: Uuid) -> anyhow::Result<Uuid>;    
}