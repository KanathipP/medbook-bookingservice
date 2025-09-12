use axum::async_trait;
use diesel::dsl::insert_into;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::domain::entities::slots::AddSlotEntity;
use crate::domain::repositories::slot_ops::SlotOpsRepository;
use crate::infrastructure::postgres::postgres_connection::PgPoolSquad;
use crate::infrastructure::postgres::schema::slots;

pub struct SlotOpsPostgres {
    db_pool: PgPoolSquad,
}

impl SlotOpsPostgres {
    pub fn new(db_pool: PgPoolSquad) -> Self {
        Self { db_pool }
    }
}

#[async_trait]
impl SlotOpsRepository for SlotOpsPostgres {
    async fn add(&self , add_slot_entity: AddSlotEntity) -> anyhow::Result<Uuid> {
        let mut conn = self.db_pool.get().await?;

        let result = insert_into(slots::table)
        .values(add_slot_entity)
        .returning(slots::id)
        .get_result::<Uuid>(&mut conn).await?;
    
        Ok(result)
    }

    async fn remove(&self, id: Uuid) -> anyhow::Result<()>{
        let mut conn = self.db_pool.get().await?;

        diesel::update(slots::table)
        .filter(slots::id.eq(id))
        .filter(slots::deleted_at.is_null())
        .filter(slots::start_time.gt(chrono::Utc::now().naive_utc()) )
        .set((
            slots::deleted_at.eq(chrono::Utc::now().naive_utc()),
        ))
        .execute(&mut conn).await?;

        Ok(())
    }
}
