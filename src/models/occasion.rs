use laravel::prelude::Enum;
use serde::{Deserialize, Serialize};

/// What an invitation is for. It decides the words the platform writes around the couple's own: the starter text,
/// what guests read and the dashboard's labels, which are in `resources/js/occasions.ts`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Occasion {
    #[default]
    Wedding,
    Engagement,
    /// عقد قران, held on a day of its own.
    MarriageContract,
}

impl Occasion {
    /// What its invitation is called in Arabic, before the couple's names.
    pub fn invitation_ar(self) -> &'static str {
        match self {
            Self::Wedding => "دعوة زفاف",
            Self::Engagement => "دعوة خطوبة",
            Self::MarriageContract => "دعوة عقد قران",
        }
    }
}
