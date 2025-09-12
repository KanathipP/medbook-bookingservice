use axum::async_trait;
use chrono::NaiveDateTime;
use diesel::dsl::exists;
use diesel::{prelude::*, select};
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::domain::entities::slots::SlotEntity;
use crate::domain::repositories::slot_viewing::SlotViewingRepository;
use crate::infrastructure::postgres::postgres_connection::PgPoolSquad;
use crate::infrastructure::postgres::schema::slots;

pub struct SlotViewingPostgres {
    db_pool: PgPoolSquad,
}

impl SlotViewingPostgres {
    pub fn new(db_pool: PgPoolSquad) -> Self {
        Self { db_pool }
    }
}

#[async_trait]
impl SlotViewingRepository for SlotViewingPostgres {
    async fn is_overlapping_slots_for_doctor_id(
        &self,
        start_time: NaiveDateTime,
        end_time: NaiveDateTime,
        doctor_id: i32,
    ) -> anyhow::Result<bool> {
        let mut conn = self.db_pool.get().await?;

        let overlap_exists = select(exists(
            slots::table
                .filter(slots::doctor_id.eq(doctor_id))
                .filter(slots::deleted_at.is_null())
                // overlap rule: [start, end)
                .filter(slots::start_time.lt(end_time))
                .filter(slots::end_time.gt(start_time)),
        ))
        .get_result::<bool>(&mut conn)
        .await?;

        Ok(overlap_exists)
    }

    async fn get_doctor_slots(&self, doctor_id: i32) -> anyhow::Result<Vec<SlotEntity>> {
        let mut conn = self.db_pool.get().await?;

        let result = slots::table
            .filter(slots::deleted_at.is_null())
            .filter(slots::doctor_id.eq(doctor_id))
            .load::<SlotEntity>(&mut conn)
            .await?;

        Ok(result)
    }
}
