//! The FAQ, written from what the app does, as the README says it, so no answer promises what it doesn't: the closed
//! beta, activation by hand with no online payment, what guests see, attachments and their removal, and the
//! languages. The help page and the landing page draw it, and the help page's structured data says the same words.

use laravel::head::schema::Faq;
use serde::Serialize;

use crate::config::services::Registration;
use crate::http::Lang;
use crate::http::handlers::marketing::RequestBy;
use crate::http::handlers::marketing::pricing::{self, PackagePrice};
use crate::models::User;
use crate::support::package_requests::Contact;
use crate::support::retention;

/// How many questions the landing page shows before leading to the help page.
pub const LANDING_QUESTIONS: usize = 4;

/// The refund rule and the removal of attachments, word for word as the Package tab and the pricing page say them
/// (`packageRules` in `resources/js/packages.ts`, which a test holds to these).
pub const REFUND: [&str; 2] = [
    "تُسترد قيمة الباقة كاملة إن طلبت ذلك خلال 14 يوماً من تفعيلها، ما دامت الدعوة لم تُنشر قط ولم يصلها أي رد من الضيوف. عند الاسترداد أو الإلغاء تُحجب الدعوة عن الضيوف، ولا يُحذف شيء.",
    "A package is refunded in full if you ask within 14 days of its activation, as long as the invitation has never been published and has no RSVPs. On a refund or cancellation the invitation is hidden from guests, and nothing is deleted.",
];
pub const RETENTION: [&str; 2] = [
    "بعد انتهاء مدة الدعوة بتسعين يوماً تُحذف الصور والرسائل الصوتية والفيديو التي أرفقها الضيوف، بعد رسالة إلى بريد صاحب الدعوة قبل ذلك بأربعة عشر يوماً على الأقل لتنزيلها. تبقى أسماء الضيوف ورسائلهم وصورة الدعوة، وإن بدأت مدة جديدة بباقة جديدة فلا يُحذف شيء.",
    "Ninety days after the invitation’s period ends, the photos, voice notes and videos guests attached are deleted, after an email to the invitation’s owner at least fourteen days before so they can download them. Guests’ names and wishes and the invitation’s photo stay, and if a new package starts a new period nothing is deleted.",
];

/// What the answers depend on, so each says what the platform does now.
pub struct Facts {
    /// Whether anyone may make an account, or accounts are opened by invitation.
    registration_open: bool,
    /// How the Package tab lets a customer ask for a package; neither while no contact is set.
    request_by: RequestBy,
    /// Whether guests' attachments are removed some time after a period ends.
    retention: bool,
    /// The packages sold now, cheapest first, for their names, prices and periods.
    packages: Vec<PackagePrice>,
    /// The pages the answers lead to, in the page's language.
    pricing: String,
    gallery: String,
    refunds: String,
    privacy: String,
}

impl Facts {
    pub async fn now(lang: Lang, user: Option<&User>) -> laravel::Result<Self> {
        Ok(Self {
            registration_open: laravel::config().section::<Registration>().open,
            request_by: RequestBy::of(&Contact::current()),
            retention: retention::switched_off().is_none(),
            packages: PackagePrice::on_sale(lang, pricing::shown_currency(None, user).await?).await?,
            pricing: lang.path("/pricing"),
            gallery: lang.path("/templates"),
            refunds: lang.path("/refunds"),
            privacy: lang.path("/privacy"),
        })
    }
}

#[derive(Serialize)]
pub struct Question {
    id: &'static str,
    question: &'static str,
    answer: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    items: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    link: Option<Link>,
}

#[derive(Serialize)]
pub struct Link {
    text: &'static str,
    href: String,
}

fn link(text: &'static str, href: &str) -> Option<Link> {
    Some(Link {
        text,
        href: href.to_string(),
    })
}

fn question(id: &'static str, question: &'static str, answer: Vec<String>) -> Question {
    Question {
        id,
        question,
        answer,
        items: Vec::new(),
        link: None,
    }
}

fn said(paragraphs: &[&str]) -> Vec<String> {
    paragraphs.iter().map(|paragraph| paragraph.to_string()).collect()
}

/// Every question and its answer in the page's language. `contact` is where the page's own contact links are: the
/// help page's contact section or the landing page's join section.
pub fn questions(lang: Lang, facts: &Facts, contact: &str) -> Vec<Question> {
    match lang {
        Lang::Ar => arabic(facts, contact),
        Lang::En => english(facts, contact),
    }
}

/// The questions as `FAQPage` structured data: each answer's paragraphs and list, without its link.
pub fn schema(questions: &[Question]) -> Faq {
    questions.iter().fold(Faq::new(), |faq, question| {
        let answer = question
            .answer
            .iter()
            .chain(&question.items)
            .cloned()
            .collect::<Vec<_>>();

        faq.question(question.question, answer.join("\n"))
    })
}

/// A package's name, price and how long it keeps the invitation up, as its pricing line says it.
fn period(offer: &PackagePrice, lang: Lang) -> String {
    match (lang, offer.limits.days) {
        (Lang::Ar, Some(days)) => format!("«{}»، {}: تبقى الدعوة {days} يوماً من التفعيل", offer.name, offer.price),
        (Lang::Ar, None) => format!("«{}»، {}: تبقى الدعوة بلا نهاية", offer.name, offer.price),
        (Lang::En, Some(days)) => format!("{}, {}: Stays up {days} days from activation", offer.name, offer.price),
        (Lang::En, None) => format!("{}, {}: Stays up with no end", offer.name, offer.price),
    }
}

fn arabic(facts: &Facts, contact: &str) -> Vec<Question> {
    let channel = match (facts.request_by.whatsapp, facts.request_by.email) {
        (true, true) => Some("برسالة واتساب أو بريد"),
        (true, false) => Some("برسالة واتساب"),
        (false, true) => Some("برسالة بريد"),
        (false, false) => None,
    };
    let mut free = said(&[
        "نعم. التصميم والمعاينة مجانيان، بكل التصاميم والخيارات، في معاينة خاصة لا يراها غيركم. ولا تحتاجون إلى باقة إلا لنشر الدعوة للضيوف.",
    ]);
    if !facts.registration_open {
        free.push("ومرحب الآن في مرحلة تجريبية، نفتح فيها الحسابات بدعوة.".to_string());
    }
    let has_packages = !facts.packages.is_empty();

    vec![
        Question {
            link: link("شاهد التصاميم", &facts.gallery),
            ..question(
                "what",
                "ما دعوة مرحب، وكيف يفتحها الضيوف؟",
                said(&[
                    "دعوة مرحب صفحة لزفافكم أو أي مناسبة على عنوان خاص بها، تصمّمونها بالعربية والإنجليزية. ترسلون رابطها لضيوفكم على واتساب أو غيره، فيفتحونها من هواتفهم بلا تطبيق ولا حساب.",
                    "يقرأ الضيوف الدعوة، ويرون العدّ التنازلي إلى يوم المناسبة وبرنامج الحفل وطريق القاعة، ويضيفون الموعد إلى تقويمهم، ويتركون لكم تهنئة، ويردّون بالحضور أو الاعتذار حين تفتحون الردود.",
                ]),
            )
        },
        question("free", "هل يمكن التجربة قبل الدفع؟", free),
        question(
            "paying",
            "كيف ندفع ثمن الباقة الآن؟",
            vec![
                "لا دفع إلكترونياً بعد، وتُفعَّل كل باقة يدوياً. تُدفع الباقة مرة واحدة لكل دعوة، بالريال السعودي.".to_string(),
                match channel {
                    Some(channel) => format!(
                        "حين تصبح الدعوة جاهزة تطلبون باقتها {channel} من تبويب «الباقة» في صفحة الدعوة، بزرّ «اطلب هذه الباقة»، فنردّ عليكم بطريقة الدفع، وحين يصلنا المبلغ نفعّل الباقة، فتظهر في التبويب وتستطيعون نشر الدعوة."
                    ),
                    None => "حين تصبح الدعوة جاهزة تطلبون باقتها من تبويب «الباقة» في صفحة الدعوة، وسنضيف هناك قريباً طريقة التواصل معنا لطلبها. ثم نردّ عليكم بطريقة الدفع، وحين يصلنا المبلغ نفعّل الباقة.".to_string(),
                },
                "لا نعد بمدة محددة للرد أو التفعيل.".to_string(),
            ],
        ),
        question(
            "languages",
            "بأي لغة تكون الدعوة؟",
            said(&[
                "بالعربية والإنجليزية معاً: تكتبون كل نص باللغتين، ويختار الضيف لغته في الدعوة، ويتذكرها متصفحه. والنص الذي تتركونه فارغاً في لغة لا يظهر فيها.",
                "أما لوحة التحكم وإنشاء الحساب فبالعربية الآن.",
            ]),
        ),
        question(
            "occasions",
            "لأي مناسبة تصلح الدعوة؟",
            said(&[
                "للزفاف والخطوبة وعقد القران باسمي العروسين، وللتخرج وعيد الميلاد والمولود أو العقيقة وأي مناسبة أخرى باسم واحد.",
                "تختارون نوع المناسبة حين تنشئون الدعوة، فيتبعه نص البداية وما يقرؤه الضيوف حول تفاصيلكم، ويمكن تغييره حتى تُنشر الدعوة أول مرة. والتصاميم والباقات هي نفسها لكل المناسبات.",
            ]),
        ),
        match facts.registration_open {
            true => question(
                "account",
                "كيف نحصل على حساب؟",
                said(&["أنشئوا حساباً مجاناً من «ابدأ مجاناً»، وأكّدوا البريد الإلكتروني من الرسالة التي تصلكم، ثم أنشئوا دعوتكم."]),
            ),
            false => Question {
                link: link("تواصل معنا", contact),
                ..question(
                    "account",
                    "كيف نحصل على حساب؟",
                    said(&["مرحب في مرحلة تجريبية، ونفتح الحسابات بدعوة. راسلونا من وسائل التواصل، وسنرد عليكم."]),
                )
            },
        },
        Question {
            items: facts.packages.iter().map(|offer| period(offer, Lang::Ar)).collect(),
            link: if has_packages { link("قارن الباقات", &facts.pricing) } else { None },
            ..question(
                "packages",
                "ماذا تشمل كل باقة، وكم تبقى الدعوة؟",
                said(&[if has_packages {
                    "تختلف الباقات في عدد التصاميم، والموسيقى، ومرفقات الضيوف، وعدد التهاني والردود، ومساحة الملفات، والمدة التي تبقى فيها الدعوة محسوبة من التفعيل:"
                } else {
                    "لا باقات معروضة الآن. يبقى التصميم والمعاينة مجانيين."
                }]),
            )
        },
        question(
            "changes",
            "هل يمكن تعديل الدعوة بعد إرسالها؟",
            said(&[
                "نعم. تعدّلون التفاصيل والتصميم متى شئتم، ضمن ما تشمله باقتكم، ويبقى الرابط نفسه. ما تكتبونه يُحفظ مسودة لا يراها الضيوف، فإذا حفظتم التفاصيل رآها الضيوف، وتتبعها صورة معاينة الرابط.",
            ]),
        ),
        question(
            "address",
            "هل يمكن تغيير عنوان الدعوة؟",
            said(&[
                "تختارون العنوان حين تنشئون الدعوة، ويمكن تغييره من تبويب «الإعدادات». ويبقى العنوان القديم محجوزاً لدعوتكم، ويوصل الضيوف إلى الجديد ما دامت الدعوة منشورة، فلا تتعطل الروابط التي أرسلتموها.",
                "لكن الضيف الذي أرسل تهنئة من العنوان القديم لا يستطيع تعديلها من الجديد.",
            ]),
        ),
        Question {
            link: link("سياسة الخصوصية", &facts.privacy),
            ..question(
                "wishes",
                "من يرى تهاني الضيوف وردودهم؟",
                said(&[
                    "لا تظهر تهنئة في الدعوة حتى توافقوا عليها، وللمرفق موافقته أيضاً. ويستطيع الضيف أن يجعل رسالته أو مرفقه خاصاً فلا يراه غيركم، وأن يعدّل تهنئته من المتصفح الذي أرسلها منه.",
                    "ولا يرى ردود الحضور إلا أنتم، ويمكنكم تنزيل كل التهاني والردود.",
                ]),
            )
        },
        question(
            "attachments",
            "ماذا يرفق الضيوف، وهل تُحذف المرفقات؟",
            said(&[
                "إن شملتها باقتكم يرفق الضيف مع تهنئته صورة أو رسالة صوتية أو فيديو: حتى 10 م.ب للصورة والرسالة الصوتية، و50 م.ب للفيديو، ضمن مساحة ملفات الباقة. ويستطيع إزالة مرفقه من المتصفح الذي أرسله منه.",
                if facts.retention {
                    RETENTION[0]
                } else {
                    "وتبقى المرفقات ما بقيت الدعوة، حتى تحذفوا التهنئة أو الدعوة أو حسابكم."
                },
            ]),
        ),
        question(
            "after",
            "ماذا يحدث بعد المناسبة؟",
            said(&[
                "تبقى الدعوة مقروءة، ويقول مكان العدّ التنازلي إن المناسبة انتهت. ويستطيع الضيوف إرسال التهاني وتعديلها حتى ثلاثين يوماً بعد يومها، وتبقى التهاني الموافق عليها معروضة.",
                "وحين تنتهي مدة الباقة لا يظهر على عنوان الدعوة إلا صفحة بأسمائكم تقول إنها انتهت، وتبقى لكم لوحة التحكم بكل التهاني والردود. والباقة الجديدة بعد انتهاء المدة تبدأ مدة جديدة بسعرها الكامل.",
            ]),
        ),
        Question {
            link: link("سياسة الاسترداد", &facts.refunds),
            ..question(
                "refunds",
                "هل تُسترد قيمة الباقة؟",
                said(&[
                    REFUND[0],
                    "وفي غير ذلك يكون الاسترداد وفق تقديرنا. وحذف الدعوة أو الحساب يحذف باقتها دون استرداد، فاطلبوا الاسترداد قبل الحذف.",
                ]),
            )
        },
        Question {
            link: link("سياسة الخصوصية", &facts.privacy),
            ..question(
                "delete",
                "كيف نحذف بياناتنا؟",
                said(&[
                    "تحذفون الدعوة من تبويب «الإعدادات»، وحسابكم بكل ما فيه من صفحة الحساب، بكلمة المرور وكتابة البريد الإلكتروني. ولا يمكن التراجع عن الحذف.",
                    "أما الدعوة التي تُعرض على نطاق خاص بها أو كصفحة المنصة الرئيسية، وحساب صاحبها، فلا تُحذف من لوحة التحكم: نحذفهما نحن حين تطلبون ذلك.",
                ]),
            )
        },
    ]
}

fn english(facts: &Facts, contact: &str) -> Vec<Question> {
    let channel = match (facts.request_by.whatsapp, facts.request_by.email) {
        (true, true) => Some("by a WhatsApp message or an email"),
        (true, false) => Some("by a WhatsApp message"),
        (false, true) => Some("by email"),
        (false, false) => None,
    };
    let mut free = said(&[
        "Yes. Designing and previewing are free, with every design and option, in a private preview only you can see. You need a package only to publish the invitation to your guests.",
    ]);
    if !facts.registration_open {
        free.push("Marhab is in a closed beta for now, and accounts are opened by invitation.".to_string());
    }
    let has_packages = !facts.packages.is_empty();

    vec![
        Question {
            link: link("See the designs", &facts.gallery),
            ..question(
                "what",
                "What is a Marhab invitation, and how do guests open it?",
                said(&[
                    "A Marhab invitation is a page for your wedding or any occasion, at an address of its own, which you design in Arabic and English. You send its link to your guests on WhatsApp or anywhere else, and they open it on their phones, with no app and no account.",
                    "Guests read the invitation, see the countdown to the day, the programme and the way to the venue, add the date to their calendar, leave you a wish and, once you open replies, say whether they are coming.",
                ]),
            )
        },
        question("free", "Can we try it before paying?", free),
        question(
            "paying",
            "How do we pay for a package now?",
            vec![
                "There is no online payment yet, and each package is activated by hand. A package is paid once per invitation, in Saudi riyals.".to_string(),
                match channel {
                    Some(channel) => format!(
                        "When the invitation is ready, you ask for its package {channel} from the Package tab of the invitation’s dashboard. We reply with how to pay, and once the payment reaches us we activate the package, which then shows in the tab, and you can publish the invitation."
                    ),
                    None => "When the invitation is ready, you ask for its package from the Package tab of the invitation’s dashboard, where a way to reach us is coming soon. We then reply with how to pay, and once the payment reaches us we activate the package.".to_string(),
                },
                "We do not promise how soon we reply or activate it.".to_string(),
            ],
        ),
        question(
            "languages",
            "Which language is the invitation in?",
            said(&[
                "Arabic and English together: you write each text in both, and each guest picks their language on the invitation, which their browser remembers. A text you leave blank in one language does not show in it.",
                "The dashboard and sign-up are in Arabic for now.",
            ]),
        ),
        question(
            "occasions",
            "Which occasions is an invitation for?",
            said(&[
                "A wedding, an engagement or a marriage contract, with the couple’s two names, and a graduation, a birthday, a newborn or aqiqah, or any other occasion, with one name.",
                "You choose the occasion when you create the invitation. The starting text and what guests read around your details follow it, and you can change it until the invitation is first published. The designs and packages are the same for every occasion.",
            ]),
        ),
        match facts.registration_open {
            true => question(
                "account",
                "How do we get an account?",
                said(&["Make a free account with “Start free”, confirm your email address from the message you receive, then create your invitation."]),
            ),
            false => Question {
                link: link("Contact us", contact),
                ..question(
                    "account",
                    "How do we get an account?",
                    said(&["Marhab is in a closed beta, and accounts are opened by invitation. Message us and we will get back to you."]),
                )
            },
        },
        Question {
            items: facts.packages.iter().map(|offer| period(offer, Lang::En)).collect(),
            link: if has_packages { link("Compare the packages", &facts.pricing) } else { None },
            ..question(
                "packages",
                "What does each package include, and how long does the invitation stay up?",
                said(&[if has_packages {
                    "The packages differ in how many designs they include, music, guests’ attachments, how many wishes and RSVPs they take, file storage and how long the invitation stays up, counted from activation:"
                } else {
                    "No packages are on sale right now. Designing and previewing stay free."
                }]),
            )
        },
        question(
            "changes",
            "Can we change the invitation after sending it?",
            said(&[
                "Yes. You change the details and the design whenever you like, within what your package includes, and the link stays the same. What you type is kept as a draft guests do not see; once you save the details, guests see them, and the link preview picture follows.",
            ]),
        ),
        question(
            "address",
            "Can we change the invitation’s address?",
            said(&[
                "You choose the address when you create the invitation, and can change it from the Settings tab. The old address stays kept for your invitation and takes guests to the new one while the invitation is published, so the links you sent keep working.",
                "A guest who sent a wish from the old address cannot change it from the new one, though.",
            ]),
        ),
        Question {
            link: link("Privacy policy", &facts.privacy),
            ..question(
                "wishes",
                "Who sees guests’ wishes and RSVPs?",
                said(&[
                    "A wish shows on the invitation only once you approve it, and its attachment needs your approval too. A guest can keep their message or attachment private, for you alone, and change their wish from the browser they sent it from.",
                    "Only you see the RSVPs, and you can download every wish and answer.",
                ]),
            )
        },
        question(
            "attachments",
            "What can guests attach, and are attachments deleted?",
            said(&[
                "Where your package includes them, a guest attaches a photo, a voice note or a video to their wish: up to 10 MB for a photo or voice note and 50 MB for a video, within the package’s file storage. They can remove their attachment from the browser they sent it from.",
                if facts.retention {
                    RETENTION[1]
                } else {
                    "Attachments stay as long as the invitation does, until you delete the wish, the invitation or your account."
                },
            ]),
        ),
        question(
            "after",
            "What happens after the day?",
            said(&[
                "The invitation stays readable, and where the countdown was it says the occasion is over. Guests can send and change wishes until thirty days after the day, and the approved wishes stay on show.",
                "When the package’s period ends, the invitation’s address shows only a page with your names saying it has ended, and you keep the dashboard with every wish and answer. A new package after the period starts a new period at its full price.",
            ]),
        ),
        Question {
            link: link("Refund policy", &facts.refunds),
            ..question(
                "refunds",
                "Can a package be refunded?",
                said(&[
                    REFUND[1],
                    "Otherwise, a refund is at our discretion. Deleting the invitation or your account deletes its package without a refund, so ask for a refund before deleting.",
                ]),
            )
        },
        Question {
            link: link("Privacy policy", &facts.privacy),
            ..question(
                "delete",
                "How do we delete our data?",
                said(&[
                    "You delete an invitation from its Settings tab, and your account, with everything in it, from the account page, with your password and your email address typed out. Deleting cannot be undone.",
                    "An invitation served at a domain of its own or as the platform’s home page, and its owner’s account, cannot be deleted from the dashboard: we delete them when you ask.",
                ]),
            )
        },
    ]
}
