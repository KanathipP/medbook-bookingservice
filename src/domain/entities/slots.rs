use chrono::NaiveDateTime;
use diesel::prelude::*;
use uuid::Uuid;

use crate::infrastructure::postgres::schema::slots;

#[derive(Debug,Clone,Identifiable,Selectable,Queryable)]
#[diesel(table_name = slots)]
pub struct SlotEntity {
    id: Uuid,
    doctor_id: i32,
    max_appointment: i32,
    start_time: NaiveDateTime,
    end_time: NaiveDateTime,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
    deleted_at: Option<NaiveDateTime>,
}

#[derive(Debug,Clone,Insertable,Queryable)]
#[diesel(table_name = slots)]
pub struct AddSlotEntity {
    doctor_id: i32,
    max_appointment: i32,
    start_time: NaiveDateTime,
    end_time: NaiveDateTime,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
    deleted_at: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, Queryable, AsChangeset)]
#[diesel(table_name = slots)]
pub struct EditSlotEntity {
    pub max_appointment: Option<i32>,
    pub end_time: Option<NaiveDateTime>,
    pub updated_at: NaiveDateTime,
}
