use axum::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::domain::repositories::appointment_viewing::AppointmentViewingRepository;
use crate::domain::value_objects::appointment_model::AppointmentWithSlotTime;
use crate::infrastructure::postgres::postgres_connection::PgPoolSquad;
use crate::infrastructure::postgres::schema::{appointments, slots};

pub struct AppointmentViewingPostgres {
    db_pool: PgPoolSquad,
}

impl AppointmentViewingPostgres {
    pub fn new(db_pool: PgPoolSquad) -> Self {
        Self { db_pool }
    }
}

#[async_trait]
impl AppointmentViewingRepository for AppointmentViewingPostgres {
    async fn appointments_counting_by_slot_id(&self, slot_id: Uuid) -> anyhow::Result<i64> {
        let mut conn = self.db_pool.get().await?;

        let result = appointments::table
            .filter(appointments::slot_id.eq(slot_id))
            .count()
            .first::<i64>(&mut conn)
            .await?;

        Ok(result)
    }
    async fn get_patient_appointments_with_slot_time(
        &self,
        patient_id: i32,
    ) -> anyhow::Result<Vec<AppointmentWithSlotTime>> {
        let mut conn = self.db_pool.get().await?;

        use appointments::dsl as ap;
        use slots::dsl as sl;

        let rows = ap::appointments
            .inner_join(sl::slots.on(sl::id.eq(ap::slot_id)))
            .filter(ap::patient_id.eq(patient_id))
            .filter(ap::deleted_at.is_null())
            .filter(sl::deleted_at.is_null())
            .select((
                ap::id,
                ap::slot_id,
                ap::patient_id,
                ap::patient_abnormal_symptom,
                ap::patient_is_missed_medication,
                ap::patient_blood_test_status,
                ap::patient_is_overdue_medication,
                ap::patient_is_partner_hiv_positive,
                ap::status,
                ap::created_at,
                ap::updated_at,
                sl::start_time, 
                sl::end_time,   
            ))
            .load::<AppointmentWithSlotTime>(&mut conn)
            .await?;

        Ok(rows)
    }

    async fn get_slots_appointments_with_slot_time(
        &self,
        slot_ids: Vec<Uuid>,
    ) -> anyhow::Result<Vec<AppointmentWithSlotTime>> {
        if slot_ids.is_empty() {
            return Ok(vec![]);
        }
        let mut conn = self.db_pool.get().await?;
        use appointments::dsl as ap;
        use slots::dsl as sl;

        let rows = ap::appointments
            .inner_join(sl::slots.on(sl::id.eq(ap::slot_id)))
            .filter(ap::slot_id.eq_any(&slot_ids))
            .filter(ap::deleted_at.is_null())
            .filter(sl::deleted_at.is_null())
            .select((
                ap::id,
                ap::slot_id,
                ap::patient_id,
                ap::patient_abnormal_symptom,
                ap::patient_is_missed_medication,
                ap::patient_blood_test_status,
                ap::patient_is_overdue_medication,
                ap::patient_is_partner_hiv_positive,
                ap::status,
                ap::created_at,
                ap::updated_at,
                sl::start_time, 
                sl::end_time,  
            ))
            .load::<AppointmentWithSlotTime>(&mut conn)
            .await?;

        Ok(rows)
    }
}
