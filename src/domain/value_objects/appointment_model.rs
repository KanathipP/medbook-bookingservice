use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::Serialize;
use uuid::Uuid;

pub struct AddAppointmentModel {

}

#[derive(Debug, Clone, Serialize, Queryable)]
#[diesel(table_name = appointments)]
pub struct AppointmentWithSlotTime {
    id: Uuid,
    slot_id: Uuid,
    patient_id: i32,
    patient_abnormal_symptom: String,
    patient_is_missed_medication: String,
    patient_blood_test_status: String,
    patient_is_overdue_medication: String,
    patient_is_partner_hiv_positive: String,
    status: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
    start_time: NaiveDateTime,
    end_time: NaiveDateTime,
}   