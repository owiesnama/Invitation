use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp, ToSpan};
use laravel::validation::{Rule, Rules};
use serde::Serialize;

use crate::models::{Invitation, InvitationPolicy, Occasion};

/// Everything the invitation says, as the couple wrote it in the dashboard. Themes decide only how it looks.
#[laravel::input]
#[derive(Clone, Debug, Serialize)]
#[validate(authorize(InvitationPolicy::update, route("invitation")), rules = Self::rules)]
pub struct Wedding {
    /// The couple, for an occasion that joins two, and only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groom: Option<Name>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bride: Option<Name>,
    /// Whose day it is, or what it is called, for any other occasion, and only then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub honoree: Option<Name>,
    #[serde(default)]
    pub groom_family: Wording,
    #[serde(default)]
    pub bride_family: Wording,
    /// Left out of the JSON when blank, as `honoree` is, so a couple's details are stored as they always were.
    #[serde(default, skip_serializing_if = "Wording::is_blank")]
    pub honoree_family: Wording,
    /// The occasion, shown as the invitation's title.
    pub title: Wording,
    pub invite: Wording,
    pub blessing: Wording,
    pub closing: Wording,
    #[validate(required.message("اختر يوم المناسبة."), invalid = "اختر يوم المناسبة من التقويم.")]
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
#[derive(Clone, Debug, Default, Serialize)]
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
    /// A draft keeps the names of both kinds of occasion, so changing the occasion and back loses none.
    #[serde(default)]
    pub groom: NameDraft,
    #[serde(default)]
    pub bride: NameDraft,
    #[serde(default, skip_serializing_if = "NameDraft::is_blank")]
    pub honoree: NameDraft,
    #[serde(default)]
    pub groom_family: Wording,
    #[serde(default)]
    pub bride_family: Wording,
    #[serde(default, skip_serializing_if = "Wording::is_blank")]
    pub honoree_family: Wording,
    pub title: Wording,
    pub invite: Wording,
    pub blessing: Wording,
    pub closing: Wording,
    #[validate(invalid = "اختر يوم المناسبة من التقويم.")]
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

impl Wording {
    fn is_blank(&self) -> bool {
        self.ar.is_none() && self.en.is_none()
    }
}

impl NameDraft {
    fn is_blank(&self) -> bool {
        self.ar.is_none() && self.en.is_none()
    }

    fn of(name: Option<&Name>) -> Self {
        Self {
            ar: name.map(|name| name.ar.clone()),
            en: name.map(|name| name.en.clone()),
        }
    }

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

impl Wedding {
    /// The names are required by what the invitation is for, never by what the request says it is.
    async fn rules(&self, request: &Request, mut rules: Rules) -> laravel::Result<Rules> {
        let invitation: Invitation = request.model("invitation").await?;

        for (field, name) in self.names_for(invitation.occasion) {
            if name.is_none() {
                for language in ["ar", "en"] {
                    rules = rules.field(
                        format!("{field}.{language}"),
                        [Rule::required().message("هذا الحقل مطلوب.")],
                    );
                }
            }
        }

        Ok(rules)
    }

    fn names_for(&self, occasion: Occasion) -> Vec<(&'static str, &Option<Name>)> {
        if occasion.is_for_a_couple() {
            vec![("groom", &self.groom), ("bride", &self.bride)]
        } else {
            vec![("honoree", &self.honoree)]
        }
    }

    pub fn is_named_for(&self, occasion: Occasion) -> bool {
        self.names_for(occasion).iter().all(|(_, name)| name.is_some())
    }

    /// The details without the names another kind of occasion would have.
    pub fn only_for(self, occasion: Occasion) -> Self {
        if occasion.is_for_a_couple() {
            Self {
                honoree: None,
                honoree_family: Wording::default(),
                ..self
            }
        } else {
            Self {
                groom: None,
                bride: None,
                groom_family: Wording::default(),
                bride_family: Wording::default(),
                ..self
            }
        }
    }

    /// Whom the invitation is for, as it is read: the couple's two names joined, or the one name.
    pub fn names(&self) -> Names {
        let first = self
            .honoree
            .as_ref()
            .or(self.groom.as_ref())
            .cloned()
            .unwrap_or_default();
        let second = self.bride.clone().filter(|_| self.honoree.is_none());

        match &second {
            Some(second) => Names {
                ar: format!("{} و{}", first.ar, second.ar),
                en: format!("{} & {}", first.en, second.en),
                spaced_ar: format!("{} و {}", first.ar, second.ar),
                second: Some(second.clone()),
                first,
            },
            None => Names {
                ar: first.ar.clone(),
                en: first.en.clone(),
                spaced_ar: first.ar.clone(),
                second: None,
                first,
            },
        }
    }
}

/// The names an invitation is known by, in both languages.
#[derive(Clone, Debug, Serialize)]
pub struct Names {
    pub ar: String,
    pub en: String,
    /// With a space on both sides of the «و», as it is drawn large on a share card.
    pub spaced_ar: String,
    pub first: Name,
    pub second: Option<Name>,
}

impl WeddingDraft {
    /// A draft for `occasion` with its starter text and what is already known of the couple, or none when nothing
    /// is. What isn't known is left missing, so the placeholder's names or day are never applied as theirs.
    pub fn started(occasion: Occasion, groom: Option<&str>, bride: Option<&str>, day: Option<Date>) -> Option<Self> {
        // A couple's names say nothing of an occasion with one name.
        let (groom, bride) = match occasion.is_for_a_couple() {
            true => (groom, bride),
            false => (None, None),
        };
        if groom.is_none() && bride.is_none() && day.is_none() {
            return None;
        }
        let Wedding {
            groom_family,
            bride_family,
            honoree_family,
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
            honoree: NameDraft::default(),
            groom_family,
            bride_family,
            honoree_family,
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
    pub fn missing(&self, occasion: Occasion) -> Vec<String> {
        let mut missing = Vec::new();
        let mut name = |path: &str, name: &NameDraft| {
            for (language, value) in [("ar", &name.ar), ("en", &name.en)] {
                if value.as_deref().is_none_or(str::is_empty) {
                    missing.push(format!("{path}.{language}"));
                }
            }
        };

        if occasion.is_for_a_couple() {
            name("groom", &self.groom);
            name("bride", &self.bride);
        } else {
            name("honoree", &self.honoree);
        }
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

    /// The draft as details, with `placeholder`'s in place of each required field it lacks, as the builder's preview
    /// shows it. One that lacks none ([`WeddingDraft::missing`]) keeps only what the owner wrote.
    pub fn completed_from(self, placeholder: &Wedding) -> Wedding {
        let filled = |value: Option<String>, fallback: &str| {
            value
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| fallback.to_string())
        };
        let name = |name: NameDraft, fallback: &Name| Name {
            en: filled(name.en, &fallback.en),
            ar: filled(name.ar, &fallback.ar),
        };
        let first = &placeholder.agenda[0];
        let agenda = match self.agenda.is_empty() {
            true => placeholder.agenda.clone(),
            false => self
                .agenda
                .into_iter()
                .map(|item| AgendaItem {
                    title: name(item.title, &first.title),
                    start: filled(item.start, &first.start),
                    end: item.end,
                    place: item.place,
                    address: item.address,
                    map: item.map,
                })
                .collect(),
        };
        let for_a_couple = placeholder.honoree.is_none();

        Wedding {
            groom: placeholder.groom.as_ref().map(|fallback| name(self.groom, fallback)),
            bride: placeholder.bride.as_ref().map(|fallback| name(self.bride, fallback)),
            honoree: placeholder
                .honoree
                .as_ref()
                .map(|fallback| name(self.honoree, fallback)),
            groom_family: if for_a_couple {
                self.groom_family
            } else {
                Wording::default()
            },
            bride_family: if for_a_couple {
                self.bride_family
            } else {
                Wording::default()
            },
            honoree_family: if for_a_couple {
                Wording::default()
            } else {
                self.honoree_family
            },
            title: self.title,
            invite: self.invite,
            blessing: self.blessing,
            closing: self.closing,
            day: self.day.unwrap_or(placeholder.day),
            time_zone: filled(self.time_zone, &placeholder.time_zone),
            agenda,
            dress_code: self.dress_code,
            rsvp_by: self.rsvp_by,
        }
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
        for (name, old, new) in [
            (&mut self.groom, &old.groom, &new.groom),
            (&mut self.bride, &old.bride, &new.bride),
            (&mut self.honoree, &old.honoree, &new.honoree),
        ] {
            let (old, new) = (NameDraft::of(old.as_ref()), NameDraft::of(new.as_ref()));
            if name.en == old.en {
                name.en = new.en;
            }
            if name.ar == old.ar {
                name.ar = new.ar;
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
        let names = self.names().ar;
        let date = arabic_date(self.day);
        let venue = self.agenda.iter().find_map(|item| item.place.ar.as_deref());
        let (at_venue, and_venue) = match venue {
            Some(venue) => (format!(" في {venue}"), format!(" · {venue}")),
            None => Default::default(),
        };

        LinkPreview {
            title: format!("{} {names}", occasion.invitation_ar()),
            description: format!(
                "{} {names}، {date}{at_venue}.",
                self.invite.ar.as_deref().unwrap_or_default()
            )
            .trim_start()
            .to_string(),
            summary: format!("{date}{and_venue}. {}", self.closing.ar.as_deref().unwrap_or_default())
                .trim_end()
                .to_string(),
            site_name: names,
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
        Occasion::Graduation => (
            wording("Graduation Celebration", "حفل تخرج"),
            wording(
                "With hearts full of joy, we are delighted to invite you to celebrate the graduation of",
                "بقلوب يملؤها الفرح، يسعدنا دعوتكم لمشاركتنا فرحة تخرج",
            ),
            name("Graduation Celebration", "حفل التخرج"),
        ),
        Occasion::Birthday => (
            wording("Birthday Celebration", "حفل عيد ميلاد"),
            wording(
                "With hearts full of joy, we are delighted to invite you to celebrate the birthday of",
                "بقلوب يملؤها الفرح، يسعدنا دعوتكم للاحتفال معنا بعيد ميلاد",
            ),
            name("Birthday Celebration", "حفل عيد الميلاد"),
        ),
        Occasion::Newborn => (
            wording("Aqiqah", "عقيقة"),
            wording(
                "With thanks to Allah, we are delighted to invite you to the aqiqah of",
                "بحمد الله وشكره، يسعدنا دعوتكم لحضور عقيقة",
            ),
            name("Aqiqah", "العقيقة"),
        ),
        // Its name may already be its title, such as «لقاء العائلة», so it starts with none.
        Occasion::Other => (
            Wording::default(),
            wording(
                "With hearts full of joy, we are delighted to invite you to",
                "بقلوب يملؤها الفرح، يسعدنا دعوتكم إلى",
            ),
            name("Welcoming the guests", "استقبال الضيوف"),
        ),
    };

    let couple = occasion.is_for_a_couple();
    let honoree = match occasion {
        Occasion::Wedding | Occasion::Engagement | Occasion::MarriageContract => None,
        Occasion::Graduation => Some(name("Graduate's name", "اسم الخريج أو الخريجة")),
        Occasion::Birthday => Some(name("Name", "اسم المحتفى به أو بها")),
        Occasion::Newborn => Some(name("Baby's name", "اسم المولود أو المولودة")),
        Occasion::Other => Some(name("Name of the occasion", "اسم المناسبة")),
    };

    Wedding {
        groom: couple.then(|| name("Groom's name", "اسم العريس")),
        bride: couple.then(|| name("Bride's name", "اسم العروس")),
        honoree,
        groom_family: Wording::default(),
        bride_family: Wording::default(),
        honoree_family: Wording::default(),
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
        groom: Some(name("Yousif", "يوسف")),
        bride: Some(name("Sara", "سارة")),
        honoree: None,
        groom_family: wording("The family of Khalid Al-Amin", "آل خالد الأمين"),
        bride_family: wording("The family of Hamza Al-Nour", "آل حمزة النور"),
        honoree_family: Wording::default(),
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

/// The details the demos for `occasion` are drawn with: a couple's wedding, or a graduation with one name.
pub fn sample_for(occasion: Occasion) -> Wedding {
    let wedding = sample();
    if occasion != Occasion::Graduation {
        return wedding;
    }
    let mut agenda = wedding.agenda;
    agenda[1].title = name("Graduation Celebration", "حفل التخرج");

    Wedding {
        groom: None,
        bride: None,
        honoree: Some(name("Layan", "ليان")),
        groom_family: Wording::default(),
        bride_family: Wording::default(),
        honoree_family: wording("The family of Khalid Al-Amin", "آل خالد الأمين"),
        title: wording("Graduation Celebration", "حفل تخرج"),
        invite: wording(
            "With hearts full of joy, we are delighted to invite you to celebrate the graduation of",
            "بقلوب يملؤها الفرح، يسعدنا دعوتكم لمشاركتنا فرحة تخرج",
        ),
        blessing: wording(
            "May Allah bless her and open every door of goodness to her.",
            "بارك الله لها وفتح لها أبواب الخير والتوفيق.",
        ),
        agenda,
        ..wedding
    }
}
