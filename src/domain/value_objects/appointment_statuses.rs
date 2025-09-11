use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum QuestStatuses {
    #[default]
    Waiting,
    Ready,
    WaitingForPrescription,
    Completed,
}

//finding a way to derive string from this enum

impl fmt::Display for QuestStatuses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            QuestStatuses::Waiting => write!(f, "Waiting"),
            QuestStatuses::Ready => write!(f, "Ready"),
            QuestStatuses::WaitingForPrescription => write!(f, "WaitingForPrescription"),
            QuestStatuses::Completed => write!(f, "Completed"),
        }
    }
}
