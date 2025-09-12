use chrono::NaiveDateTime;
use diesel::prelude::*;
use uuid::Uuid;

use crate::infrastructure::postgres::schema::appointments;

#[derive(Debug, Clone, Identifiable, Selectable, Queryable)]
#[diesel(table_name = appointments)]
pub struct AppointmentEntity {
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
    deleted_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Queryable, AsChangeset)]
#[diesel(table_name = appointments)]
pub struct EditAppointmentEntity {
    pub patient_abnormal_symptom: Option<String>,
    pub patient_is_missed_medication: Option<String>,
    pub patient_blood_test_status: Option<String>,
    pub patient_is_overdue_medication: Option<String>,
    pub patient_is_partner_hiv_positive: Option<String>,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Queryable)]
#[diesel(table_name = appointments)]
pub struct AddAppointmentEntity {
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
    deleted_at: Option<NaiveDateTime>,
}
