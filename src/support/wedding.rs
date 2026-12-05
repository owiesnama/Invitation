use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Bilingual {
    pub en: &'static str,
    pub ar: &'static str,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Ceremony,
    Celebration,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Event {
    pub kind: EventKind,
    pub start: &'static str,
    pub end: &'static str,
    pub place: Bilingual,
    pub address: Bilingual,
    pub map: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct Wedding {
    pub groom: Bilingual,
    pub bride: Bilingual,
    pub groom_family: Bilingual,
    pub bride_family: Bilingual,
    pub date: &'static str,
    pub time_zone: &'static str,
    pub events: Vec<Event>,
    pub dress_code: Option<Bilingual>,
    pub rsvp_by: Option<Bilingual>,
}

/// The details printed on the invitation. Edit them here.
pub fn details() -> Wedding {
    Wedding {
        groom: Bilingual {
            en: "Owies",
            ar: "أويس",
        },
        bride: Bilingual {
            en: "Israa",
            ar: "إسراء",
        },
        groom_family: Bilingual {
            en: "The family of Sheikh Mohamed Abdellatif",
            ar: "آل الشيخ محمد عبداللطيف",
        },
        bride_family: Bilingual {
            en: "The family of Abdelkarim Nour Eldin Hussein",
            ar: "آل عبدالكريم نور الدين حسين",
        },
        // The start time is a placeholder (8 PM, Riyadh)...
        date: "2026-12-17T20:00:00+03:00",
        time_zone: "Asia/Riyadh",
        events: vec![Event {
            kind: EventKind::Celebration,
            // These times are placeholders...
            start: "20:00",
            end: "23:30",
            place: Bilingual {
                en: "Al-Amiri Palace",
                ar: "قصر الأميري",
            },
            address: Bilingual {
                en: "Imam Muslim Road, Alshifa, Riyadh",
                ar: "طريق الإمام مسلم، حي الشفا، الرياض",
            },
            map: "https://www.google.com/maps/search/?api=1&query=%D9%82%D8%B5%D8%B1+%D8%A7%D9%84%D8%A3%D9%85%D9%8A%D8%B1%D9%8A+%D8%B7%D8%B1%D9%8A%D9%82+%D8%A7%D9%84%D8%A5%D9%85%D8%A7%D9%85+%D9%85%D8%B3%D9%84%D9%85+%D8%A7%D9%84%D8%B1%D9%8A%D8%A7%D8%B6",
        }],
        dress_code: None,
        rsvp_by: None,
    }
}
