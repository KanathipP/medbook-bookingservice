use axum::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::domain::repositories::appointment_ledger::AppointmentLedgerRepository;
use crate::domain::value_objects::appointment_statuses::AppointmentStatuses;
use crate::infrastructure::postgres::postgres_connection::PgPoolSquad;
use crate::infrastructure::postgres::schema::appointments;

pub struct AppointmentLedgerPostgres {
    db_pool: PgPoolSquad,
}

impl AppointmentLedgerPostgres {
    pub fn new(db_pool: PgPoolSquad) -> Self {
        Self { db_pool }
    }
}

#[async_trait]
impl AppointmentLedgerRepository for AppointmentLedgerPostgres {
    async fn to_ready(&self, id: Uuid) -> anyhow::Result<Uuid> {
        let mut conn = self.db_pool.get().await?;

        let result = diesel::update(appointments::table)
            .filter(appointments::id.eq(id))
            .filter(appointments::deleted_at.is_null())
            .set((
                appointments::status.eq(AppointmentStatuses::Ready.to_string()),
            ))
            .returning(appointments::id)
            .get_result::<Uuid>(&mut conn).await?;

        Ok(result)
    }
    async fn to_waiting_for_prescription(&self, id: Uuid) -> anyhow::Result<Uuid> {
        let mut conn = self.db_pool.get().await?;

        let result = diesel::update(appointments::table)
            .filter(appointments::id.eq(id))
            .filter(appointments::deleted_at.is_null())
            .set((
                appointments::status.eq(AppointmentStatuses::WaitingForPrescription.to_string()),
            ))
            .returning(appointments::id)
            .get_result::<Uuid>(&mut conn).await?;

        Ok(result)
    }
    async fn to_completed(&self, id: Uuid) -> anyhow::Result<Uuid> {
        let mut conn = self.db_pool.get().await?;

        let result = diesel::update(appointments::table)
            .filter(appointments::id.eq(id))
            .filter(appointments::deleted_at.is_null())
            .set((
                appointments::status.eq(AppointmentStatuses::Completed.to_string()),
            ))
            .returning(appointments::id)
            .get_result::<Uuid>(&mut conn).await?;

        Ok(result)
    }
}
