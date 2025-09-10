pub struct SlotEntity {
    id: Uuid,
    doctor_id: Uuid,
    max_appointment: i32,
    start_time: NaiveDateTime,
    end_time: NaiveDateTime,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

pub struct CreateSlotEntity {
    doctor_id: Uuid,
    max_appointment: i32,
    start_time: NaiveDateTime,
    end_time: NaiveDateTime,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime
}
