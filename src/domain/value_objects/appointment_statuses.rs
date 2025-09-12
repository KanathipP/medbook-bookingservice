use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AppointmentStatuses {
    #[default]
    Waiting,
    Ready,
    WaitingForPrescription,
    Completed,
}

//finding a way to derive string from this enum

impl fmt::Display for AppointmentStatuses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppointmentStatuses::Waiting => write!(f, "Waiting"),
            AppointmentStatuses::Ready => write!(f, "Ready"),
            AppointmentStatuses::WaitingForPrescription => write!(f, "WaitingForPrescription"),
            AppointmentStatuses::Completed => write!(f, "Completed"),
        }
    }
}
