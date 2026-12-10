use laravel::time::civil::{Date, Weekday};
use serde::Serialize;

use crate::models::Setting;

const DETAILS_SETTING: &str = "wedding";

/// Everything the invitation says, as the couple wrote it in the admin panel. Themes decide only how it looks.
#[laravel::input]
#[derive(Clone, Debug, Serialize)]
#[validate(authenticated)]
pub struct Wedding {
    pub groom: Name,
    pub bride: Name,
    pub groom_family: Wording,
    pub bride_family: Wording,
    /// The occasion, shown as the invitation's title.
    pub title: Wording,
    pub invite: Wording,
    pub blessing: Wording,
    pub closing: Wording,
    #[validate(required.message("اختر يوم الزفاف."), invalid = "اختر يوم الزفاف من التقويم.")]
    pub day: Date,
    #[validate(required.message("اختر المنطقة الزمنية."), timezone.message("اختر منطقة زمنية من القائمة."))]
    pub time_zone: String,
    /// The countdown runs to the first item's start.
    #[validate(
        required.message("أضف فقرة واحدة على الأقل إلى البرنامج."),
        max_items(12).message("يتسع البرنامج لـ :max فقرة على الأكثر.")
    )]
    pub agenda: Vec<AgendaItem>,
    pub dress_code: Wording,
    pub rsvp_by: Wording,
}

#[laravel::input]
#[derive(Clone, Debug, Serialize)]
pub struct AgendaItem {
    pub title: Name,
    #[validate(
        required.message("حدّد وقت بداية الفقرة."),
        regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z").message("اكتب الوقت بصيغة ساعة:دقيقة.")
    )]
    pub start: String,
    #[validate(regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z").message("اكتب الوقت بصيغة ساعة:دقيقة."))]
    pub end: Option<String>,
    pub place: Wording,
    pub address: Wording,
    #[validate(
        url.message("أدخل رابطاً كاملاً يبدأ بـ https://"),
        max_length(2000).message("الرابط طويل جداً.")
    )]
    pub map: Option<String>,
}

/// Text the invitation cannot do without, in both languages.
#[laravel::input]
#[derive(Clone, Debug, Serialize)]
pub struct Name {
    #[validate(required.message("هذا الحقل مطلوب."), max_length(120).message("اكتب :max حرفاً على الأكثر."))]
    pub en: String,
    #[validate(required.message("هذا الحقل مطلوب."), max_length(120).message("اكتب :max حرفاً على الأكثر."))]
    pub ar: String,
}

/// Text the couple may leave blank in either language, and a theme then leaves out.
#[laravel::input]
#[derive(Clone, Debug, Default, Serialize)]
pub struct Wording {
    #[validate(max_length(600).message("اكتب :max حرفاً على الأكثر."))]
    pub en: Option<String>,
    #[validate(max_length(600).message("اكتب :max حرفاً على الأكثر."))]
    pub ar: Option<String>,
}

/// The card a messaging app shows when the invitation's link is shared. Crawlers never run JavaScript, so it is built here.
#[derive(Clone, Debug, Serialize)]
pub struct LinkPreview {
    pub title: String,
    pub site_name: String,
    pub description: String,
    pub summary: String,
}

/// The details guests see: the couple's own, or the invitation's first draft until they have saved any.
pub async fn current() -> laravel::Result<Wedding> {
    let Some(saved) = Setting::value_of(DETAILS_SETTING).await? else {
        return Ok(first_draft());
    };

    match serde_json::from_str(&saved) {
        Ok(wedding) => Ok(wedding),
        Err(error) => {
            tracing::warn!("The saved wedding details no longer read ({error}); showing the first draft.");

            Ok(first_draft())
        }
    }
}

pub async fn save(wedding: &Wedding) -> laravel::Result<()> {
    let details = serde_json::to_string(wedding)?;

    Setting::remember(DETAILS_SETTING, &details).await
}

impl Wedding {
    pub fn link_preview(&self) -> LinkPreview {
        let couple = format!("{} و{}", self.groom.ar, self.bride.ar);
        let date = arabic_date(self.day);
        let venue = self.agenda.iter().find_map(|item| item.place.ar.as_deref());
        let (at_venue, and_venue) = match venue {
            Some(venue) => (format!(" في {venue}"), format!(" · {venue}")),
            None => Default::default(),
        };

        LinkPreview {
            title: format!("دعوة زفاف {couple}"),
            description: format!(
                "{} {couple}، {date}{at_venue}.",
                self.invite.ar.as_deref().unwrap_or_default()
            )
            .trim_start()
            .to_string(),
            summary: format!("{date}{and_venue}. {}", self.closing.ar.as_deref().unwrap_or_default())
                .trim_end()
                .to_string(),
            site_name: couple,
        }
    }
}

fn arabic_date(day: Date) -> String {
    const MONTHS: [&str; 12] = [
        "يناير",
        "فبراير",
        "مارس",
        "أبريل",
        "مايو",
        "يونيو",
        "يوليو",
        "أغسطس",
        "سبتمبر",
        "أكتوبر",
        "نوفمبر",
        "ديسمبر",
    ];

    let weekday = match day.weekday() {
        Weekday::Monday => "الاثنين",
        Weekday::Tuesday => "الثلاثاء",
        Weekday::Wednesday => "الأربعاء",
        Weekday::Thursday => "الخميس",
        Weekday::Friday => "الجمعة",
        Weekday::Saturday => "السبت",
        Weekday::Sunday => "الأحد",
    };
    let month = MONTHS[day.month() as usize - 1];

    arabic_digits(&format!("{weekday} {} {month} {}", day.day(), day.year()))
}

fn arabic_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c.to_digit(10) {
            Some(digit) => char::from_u32('٠' as u32 + digit).unwrap_or(c),
            None => c,
        })
        .collect()
}

fn first_draft() -> Wedding {
    Wedding {
        groom: name("Owies", "أويس"),
        bride: name("Israa", "إسراء"),
        groom_family: wording("The family of Sheikh Mohamed Abdellatif", "آل الشيخ محمد عبداللطيف"),
        bride_family: wording("The family of Abdelkarim Nour Eldin Hussein", "آل عبدالكريم نور الدين حسين"),
        title: Wording {
            en: Some("Wedding Celebration".to_string()),
            ar: None,
        },
        invite: wording(
            "By the grace and generosity of Allah, and with hearts full of joy and gratitude, we are delighted to invite you to share the joy of the wedding of",
            "بفضل الله وكرمه، وبقلوب يملؤها الفرح والامتنان، يسعدنا دعوتكم لمشاركتنا فرحة زفاف",
        ),
        blessing: wording(
            "Asking Allah to bless them, to bestow His blessings upon them, and to unite them in goodness, and to fill their days with affection, mercy and happiness.",
            "سائلين الله أن يبارك لهما ويبارك عليهما ويجمع بينهما في خير، وأن يجعل أيامهما مودة ورحمة وسعادة.",
        ),
        closing: wording("Your presence completes our joy", "حضوركم يكتمل به الفرح"),
        day: laravel::time::civil::date(2026, 12, 17),
        time_zone: "Asia/Riyadh".to_string(),
        agenda: vec![AgendaItem {
            title: name("Wedding Celebration", "حفل الزفاف"),
            start: "20:00".to_string(),
            end: Some("23:30".to_string()),
            place: wording("Al-Amiri Palace", "قصر الأميري"),
            address: wording("Imam Muslim Road, Alshifa, Riyadh", "طريق الإمام مسلم، حي الشفا، الرياض"),
            map: Some(
                "https://www.google.com/maps/search/?api=1&query=%D9%82%D8%B5%D8%B1+%D8%A7%D9%84%D8%A3%D9%85%D9%8A%D8%B1%D9%8A+%D8%B7%D8%B1%D9%8A%D9%82+%D8%A7%D9%84%D8%A5%D9%85%D8%A7%D9%85+%D9%85%D8%B3%D9%84%D9%85+%D8%A7%D9%84%D8%B1%D9%8A%D8%A7%D8%B6"
                    .to_string(),
            ),
        }],
        dress_code: Wording::default(),
        rsvp_by: Wording::default(),
    }
}

fn name(en: &str, ar: &str) -> Name {
    Name {
        en: en.to_string(),
        ar: ar.to_string(),
    }
}

fn wording(en: &str, ar: &str) -> Wording {
    Wording {
        en: Some(en.to_string()),
        ar: Some(ar.to_string()),
    }
}
