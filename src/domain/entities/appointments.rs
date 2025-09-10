pub struct AppointmentEntity {
    id: Uuid,
    patient_id: Uuid,
    patient_abnormal_symptom: String,
    patient_is_missed_medication: String,
    patient_blood_test_status: String,
    patient_is_overdue_medication: String,
    patient_is_partner_hiv_positive: String,
    status: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}

pub struct CreateAppointmentEntity {
    appointment_slot_id: Uuid,
    patient_id: Uuid,
    patient_abnormal_symptom: String,
    patient_is_missed_medication: String,
    patient_blood_test_status: String,
    patient_is_overdue_medication: String,
    patient_is_partner_hiv_positive: String,
    status: String,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}