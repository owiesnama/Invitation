use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};
use serde::Serialize;

use crate::models::{InvitationPolicy, Occasion};

/// Everything the invitation says, as the couple wrote it in the dashboard. Themes decide only how it looks.
#[laravel::input]
#[derive(Clone, Debug, Serialize)]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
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

/// The details as the owner left them in the builder: like [`Wedding`] with nothing required, so unfinished work can
/// be kept, but with every other rule, so a draft never holds what could never be applied.
#[laravel::input]
#[derive(Clone, Debug, Serialize)]
#[validate(authorize(InvitationPolicy::update, route("invitation")))]
pub struct WeddingDraft {
    pub groom: NameDraft,
    pub bride: NameDraft,
    pub groom_family: Wording,
    pub bride_family: Wording,
    pub title: Wording,
    pub invite: Wording,
    pub blessing: Wording,
    pub closing: Wording,
    #[validate(invalid = "اختر يوم الزفاف من التقويم.")]
    pub day: Option<Date>,
    #[validate(timezone.message("اختر منطقة زمنية من القائمة."))]
    pub time_zone: Option<String>,
    #[validate(max_items(12).message("يتسع البرنامج لـ :max فقرة على الأكثر."))]
    pub agenda: Vec<AgendaItemDraft>,
    pub dress_code: Wording,
    pub rsvp_by: Wording,
}

#[laravel::input]
#[derive(Clone, Debug, Serialize)]
pub struct AgendaItemDraft {
    pub title: NameDraft,
    #[validate(regex(r"\A([01][0-9]|2[0-3]):[0-5][0-9]\z").message("اكتب الوقت بصيغة ساعة:دقيقة."))]
    pub start: Option<String>,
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

#[laravel::input]
#[derive(Clone, Debug, Default, Serialize)]
pub struct NameDraft {
    #[validate(max_length(120).message("اكتب :max حرفاً على الأكثر."))]
    pub en: Option<String>,
    #[validate(max_length(120).message("اكتب :max حرفاً على الأكثر."))]
    pub ar: Option<String>,
}

impl NameDraft {
    /// A name written once, kept in the language whose letters it is in.
    fn written(name: Option<&str>) -> Self {
        let name = name.map(str::to_string);
        let arabic = name
            .as_deref()
            .is_some_and(|name| name.chars().any(|letter| matches!(letter, '\u{0600}'..='\u{06FF}')));

        match arabic {
            true => Self { ar: name, en: None },
            false => Self { ar: None, en: name },
        }
    }
}

impl WeddingDraft {
    /// A draft for `occasion` with its starter text and what is already known of the couple, or none when nothing
    /// is. What isn't known is left missing, so the placeholder's names or day are never applied as theirs.
    pub fn started(occasion: Occasion, groom: Option<&str>, bride: Option<&str>, day: Option<Date>) -> Option<Self> {
        if groom.is_none() && bride.is_none() && day.is_none() {
            return None;
        }
        let Wedding {
            groom_family,
            bride_family,
            title,
            invite,
            blessing,
            closing,
            time_zone,
            agenda,
            dress_code,
            rsvp_by,
            ..
        } = placeholder_for(occasion);

        Some(Self {
            groom: NameDraft::written(groom),
            bride: NameDraft::written(bride),
            groom_family,
            bride_family,
            title,
            invite,
            blessing,
            closing,
            day,
            time_zone: Some(time_zone),
            agenda: agenda
                .into_iter()
                .map(|item| AgendaItemDraft {
                    title: NameDraft {
                        en: Some(item.title.en),
                        ar: Some(item.title.ar),
                    },
                    start: Some(item.start),
                    end: item.end,
                    place: item.place,
                    address: item.address,
                    map: item.map,
                })
                .collect(),
            dress_code,
            rsvp_by,
        })
    }

    /// The required fields the draft still lacks, by the names the form gives them, so the builder can list what
    /// is left before the details can be applied.
    pub fn missing(&self) -> Vec<String> {
        let mut missing = Vec::new();
        let mut name = |path: &str, name: &NameDraft| {
            for (language, value) in [("ar", &name.ar), ("en", &name.en)] {
                if value.as_deref().is_none_or(str::is_empty) {
                    missing.push(format!("{path}.{language}"));
                }
            }
        };

        name("groom", &self.groom);
        name("bride", &self.bride);
        for (index, item) in self.agenda.iter().enumerate() {
            name(&format!("agenda.{index}.title"), &item.title);
        }

        if self.day.is_none() {
            missing.push("day".to_string());
        }
        if self.time_zone.as_deref().is_none_or(str::is_empty) {
            missing.push("time_zone".to_string());
        }
        if self.agenda.is_empty() {
            missing.push("agenda".to_string());
        }
        for (index, item) in self.agenda.iter().enumerate() {
            if item.start.as_deref().is_none_or(str::is_empty) {
                missing.push(format!("agenda.{index}.start"));
            }
        }

        missing
    }

    /// The draft with any of `old`'s starter text the owner never changed in `new`'s words, and the rest as written.
    pub fn reworded(mut self, old: &Wedding, new: &Wedding) -> Self {
        for (text, old, new) in [
            (&mut self.title, &old.title, &new.title),
            (&mut self.invite, &old.invite, &new.invite),
            (&mut self.blessing, &old.blessing, &new.blessing),
            (&mut self.closing, &old.closing, &new.closing),
        ] {
            if text.en == old.en {
                text.en = new.en.clone();
            }
            if text.ar == old.ar {
                text.ar = new.ar.clone();
            }
        }
        if let (Some(item), Some(old), Some(new)) = (self.agenda.first_mut(), old.agenda.first(), new.agenda.first()) {
            if item.title.en.as_ref() == Some(&old.title.en) {
                item.title.en = Some(new.title.en.clone());
            }
            if item.title.ar.as_ref() == Some(&old.title.ar) {
                item.title.ar = Some(new.title.ar.clone());
            }
        }

        self
    }
}

/// The card a messaging app shows when the invitation's link is shared. Crawlers never run JavaScript, so it is built here.
#[derive(Clone, Debug, Serialize)]
pub struct LinkPreview {
    pub title: String,
    pub site_name: String,
    pub description: String,
    pub summary: String,
}

/// The wedding day spelled out in one language, for text drawn outside the browser such as the share card.
#[derive(Clone, Debug, Serialize)]
pub struct DateWords {
    pub weekday: String,
    pub day: String,
    pub month: String,
    pub year: String,
    pub full: String,
    /// When the first agenda item starts.
    pub time: String,
}

impl Wedding {
    /// Whether this many days after the wedding day are over too, counted to midnight where the wedding takes place.
    /// An unreadable day or time zone counts as not over, so nothing closes by mistake.
    pub fn days_are_over(&self, days_after: i64) -> bool {
        self.end_of_days_after(days_after)
            .is_some_and(|end| laravel::now().timestamp() >= end)
    }

    /// The time zone the dashboard writes times in: the wedding's, or UTC when it no longer reads.
    /// The wedding's time zone, or UTC when it doesn't read, to write the couple's times in.
    pub fn shown_tz(&self) -> laravel::time::tz::TimeZone {
        laravel::time::tz::TimeZone::get(&self.time_zone).unwrap_or(laravel::time::tz::TimeZone::UTC)
    }

    pub fn shown_time_zone(&self) -> &str {
        if laravel::time::tz::TimeZone::get(&self.time_zone).is_ok() {
            &self.time_zone
        } else {
            "UTC"
        }
    }

    /// The midnight that ends the `days_after`th day after the wedding, in its time zone.
    pub fn end_of_days_after(&self, days_after: i64) -> Option<Timestamp> {
        let next_day = self.day.checked_add((days_after + 1).days()).ok()?;

        next_day
            .at(0, 0, 0, 0)
            .in_tz(&self.time_zone)
            .ok()
            .map(|midnight| midnight.timestamp())
    }
}

impl Wedding {
    pub fn date_in_arabic(&self) -> DateWords {
        DateWords {
            weekday: ARABIC_WEEKDAYS[weekday_index(self.day)].to_string(),
            day: arabic_digits(&self.day.day().to_string()),
            month: ARABIC_MONTHS[self.day.month() as usize - 1].to_string(),
            year: arabic_digits(&self.day.year().to_string()),
            full: arabic_date(self.day),
            time: twelve_hour(self.first_start(), true),
        }
    }

    pub fn date_in_english(&self) -> DateWords {
        let weekday = ENGLISH_WEEKDAYS[weekday_index(self.day)];
        let month = ENGLISH_MONTHS[self.day.month() as usize - 1];

        DateWords {
            weekday: weekday.to_string(),
            day: self.day.day().to_string(),
            month: month.to_string(),
            year: self.day.year().to_string(),
            full: format!("{weekday} {} {month} {}", self.day.day(), self.day.year()),
            time: twelve_hour(self.first_start(), false),
        }
    }

    fn first_start(&self) -> &str {
        self.agenda.first().map_or("", |item| item.start.as_str())
    }

    pub fn link_preview(&self, occasion: Occasion) -> LinkPreview {
        let couple = format!("{} و{}", self.groom.ar, self.bride.ar);
        let date = arabic_date(self.day);
        let venue = self.agenda.iter().find_map(|item| item.place.ar.as_deref());
        let (at_venue, and_venue) = match venue {
            Some(venue) => (format!(" في {venue}"), format!(" · {venue}")),
            None => Default::default(),
        };

        LinkPreview {
            title: format!("{} {couple}", occasion.invitation_ar()),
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

const ARABIC_WEEKDAYS: [&str; 7] = ["الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت", "الأحد"];
const ENGLISH_WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const ARABIC_MONTHS: [&str; 12] = [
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
const ENGLISH_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A day as the dashboard and the couple's emails write it, in Arabic with Latin digits and in English: «15 أبريل
/// 2027» and «15 April 2027».
pub fn written_day(day: Date) -> (String, String) {
    let month = day.month() as usize - 1;

    (
        format!("{} {} {}", day.day(), ARABIC_MONTHS[month], day.year()),
        format!("{} {} {}", day.day(), ENGLISH_MONTHS[month], day.year()),
    )
}

fn arabic_date(day: Date) -> String {
    let weekday = ARABIC_WEEKDAYS[weekday_index(day)];
    let month = ARABIC_MONTHS[day.month() as usize - 1];

    arabic_digits(&format!("{weekday} {} {month} {}", day.day(), day.year()))
}

fn weekday_index(day: Date) -> usize {
    day.weekday().to_monday_zero_offset() as usize
}

/// "20:30" as a guest reads it: "8:30 PM", or "٨:٣٠ م" in Arabic.
fn twelve_hour(clock: &str, arabic: bool) -> String {
    let Some((hours, minutes)) = clock.split_once(':') else {
        return clock.to_string();
    };
    let hours: u8 = hours.parse().unwrap_or(0);
    let on_clock_face = match hours % 12 {
        0 => 12,
        hour => hour,
    };

    match (arabic, hours < 12) {
        (true, morning) => arabic_digits(&format!(
            "{on_clock_face}:{minutes} {}",
            if morning { "ص" } else { "م" }
        )),
        (false, morning) => format!("{on_clock_face}:{minutes} {}", if morning { "AM" } else { "PM" }),
    }
}

fn arabic_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c.to_digit(10) {
            Some(digit) => char::from_u32('٠' as u32 + digit).unwrap_or(c),
            None => c,
        })
        .collect()
}

/// What a new wedding's invitation says until its couple write their own.
pub fn placeholder() -> Wedding {
    placeholder_for(Occasion::Wedding)
}

/// What a new invitation says until its couple write their own: wording that fits any such occasion, with places for
/// the couple's own details, and a day a few months ahead so the countdown has somewhere to run.
pub fn placeholder_for(occasion: Occasion) -> Wedding {
    let (title, invite, first_item) = match occasion {
        Occasion::Wedding => (
            wording("Wedding Celebration", "حفل زفاف"),
            wording(
                "With hearts full of joy, we are delighted to invite you to share the wedding of",
                "بقلوب يملؤها الفرح، يسعدنا دعوتكم لمشاركتنا فرحة زفاف",
            ),
            name("Wedding Celebration", "حفل الزفاف"),
        ),
        Occasion::Engagement => (
            wording("Engagement Celebration", "حفل خطوبة"),
            wording(
                "With hearts full of joy, we are delighted to invite you to share the engagement of",
                "بقلوب يملؤها الفرح، يسعدنا دعوتكم لمشاركتنا فرحة خطوبة",
            ),
            name("Engagement Celebration", "حفل الخطوبة"),
        ),
        Occasion::MarriageContract => (
            wording("Marriage Contract", "عقد قران"),
            wording(
                "With hearts full of joy, we are delighted to invite you to the marriage contract of",
                "بقلوب يملؤها الفرح، يسعدنا دعوتكم لحضور عقد قران",
            ),
            name("Marriage Contract", "عقد القران"),
        ),
    };

    Wedding {
        groom: name("Groom's name", "اسم العريس"),
        bride: name("Bride's name", "اسم العروس"),
        groom_family: Wording::default(),
        bride_family: Wording::default(),
        title,
        invite,
        blessing: Wording::default(),
        closing: wording("Your presence completes our joy", "حضوركم يكتمل به الفرح"),
        day: laravel::time::today().plus(6.months()),
        time_zone: "Asia/Riyadh".to_string(),
        agenda: vec![AgendaItem {
            title: first_item,
            start: "20:00".to_string(),
            end: None,
            place: Wording::default(),
            address: Wording::default(),
            map: None,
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

/// The made-up couple every demo shows: invented names, families, wording and hall, with no address or map link, and
/// a fixed day well ahead, so a demo's share card changes only when its theme's does. A test fails a year before
/// the day arrives.
pub fn sample() -> Wedding {
    Wedding {
        groom: name("Yousif", "يوسف"),
        bride: name("Sara", "سارة"),
        groom_family: wording("The family of Khalid Al-Amin", "آل خالد الأمين"),
        bride_family: wording("The family of Hamza Al-Nour", "آل حمزة النور"),
        title: wording("Wedding Celebration", "حفل زفاف"),
        invite: wording(
            "With hearts full of joy, we are delighted to invite you to share the wedding of",
            "بقلوب يملؤها الفرح، يسعدنا دعوتكم لمشاركتنا فرحة زفاف",
        ),
        blessing: wording(
            "May Allah bless them both and bring them together in goodness.",
            "بارك الله لهما وبارك عليهما وجمع بينهما في خير.",
        ),
        closing: wording("Your presence completes our joy", "حضوركم يكتمل به الفرح"),
        day: laravel::time::civil::date(2031, 4, 17),
        time_zone: "Asia/Riyadh".to_string(),
        agenda: vec![
            AgendaItem {
                title: name("Welcoming the guests", "استقبال الضيوف"),
                start: "19:30".to_string(),
                end: Some("20:30".to_string()),
                place: wording("Jasmine Hall", "قاعة الياسمين"),
                address: Wording::default(),
                map: None,
            },
            AgendaItem {
                title: name("Wedding Celebration", "حفل الزفاف"),
                start: "20:30".to_string(),
                end: Some("23:30".to_string()),
                place: wording("Jasmine Hall", "قاعة الياسمين"),
                address: Wording::default(),
                map: None,
            },
        ],
        dress_code: wording("Formal", "رسمي"),
        rsvp_by: wording("Kindly reply by 1 April", "نرجو الرد قبل ١ أبريل"),
    }
}
