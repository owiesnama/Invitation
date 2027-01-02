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
    Graduation,
    Birthday,
    /// مولود, most often its عقيقة.
    Newborn,
    /// Anything else, named by whose it is or what it is.
    Other,
}

impl Occasion {
    /// The occasion an address names, if there is such a one.
    pub fn named(name: &str) -> Option<Self> {
        serde_json::from_value(name.into()).ok()
    }

    /// Whether it joins two names, a groom's and a bride's; any other has one.
    pub fn is_for_a_couple(self) -> bool {
        matches!(self, Self::Wedding | Self::Engagement | Self::MarriageContract)
    }

    /// What its invitation is called in Arabic, before the names.
    pub fn invitation_ar(self) -> &'static str {
        match self {
            Self::Wedding => "دعوة زفاف",
            Self::Engagement => "دعوة خطوبة",
            Self::MarriageContract => "دعوة عقد قران",
            Self::Graduation => "دعوة حفل تخرج",
            Self::Birthday => "دعوة عيد ميلاد",
            Self::Newborn => "دعوة عقيقة",
            Self::Other => "دعوة:",
        }
    }
}
