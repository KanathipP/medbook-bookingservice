
use axum::async_trait;
use diesel::dsl::insert_into;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::domain::entities::appointments::{AddAppointmentEntity, AppointmentEntity};
use crate::domain::repositories::appointment_ops::AppointmentOpsRepository;
use crate::domain::value_objects::appointment_statuses::AppointmentStatuses;
use crate::infrastructure::postgres::postgres_connection::PgPoolSquad;
use crate::infrastructure::postgres::schema::appointments;

pub struct AppointmentOpsPostgres {
    db_pool: PgPoolSquad,
}

impl AppointmentOpsPostgres {
    pub fn new(db_pool: PgPoolSquad) -> Self {
        Self { db_pool }
    }
}

#[async_trait]
impl AppointmentOpsRepository for AppointmentOpsPostgres {
    async fn add(&self , add_appointment_entity: AddAppointmentEntity) -> anyhow::Result<AppointmentEntity> {
        let mut conn = self.db_pool.get().await?;

        let result = insert_into(appointments::table)
        .values(add_appointment_entity)
        .returning(appointments::all_columns)
        .get_result::<AppointmentEntity>(&mut conn).await?;
    
        Ok(result)
    }

    async fn remove(&self, id: Uuid) -> anyhow::Result<()>{
        let mut conn = self.db_pool.get().await?;

        diesel::update(appointments::table)
        .filter(appointments::id.eq(id))
        .filter(appointments::deleted_at.is_null())
        .filter(appointments::status.eq(AppointmentStatuses::Waiting.to_string()))
        .set((
            appointments::deleted_at.eq(chrono::Utc::now().naive_utc()),
        ))
        .execute(&mut conn).await?;

        Ok(())
    }
}
