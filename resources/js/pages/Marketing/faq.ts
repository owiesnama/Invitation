import { features, packageRules } from '@/packages';
import type { Lang, PackagePrice } from '@/types';

/** What the answers depend on, from the server (`marketing::help::Facts`), so each says what the platform does now. */
export interface FaqFacts {
    registration_open: boolean;
    /** How the Package tab lets a couple ask for a package; neither while no contact is set. */
    request_by: { whatsapp: boolean; email: boolean };
    /** Whether guests' attachments are removed some time after a period ends. */
    retention: boolean;
    packages: PackagePrice[];
    help: string;
    pricing: string;
    gallery: string;
    refunds: string;
    privacy: string;
}

export interface Question {
    id: string;
    question: string;
    answer: string[];
    items?: string[];
    link?: { text: string; href: string };
}

/** How many questions the landing page shows before leading to the help page. */
export const LANDING_QUESTIONS = 4;

/* Written from what the app does, as the README says it, so no answer promises what it doesn't: the closed beta,
   activation by hand with no online payment, what guests see, attachments and their removal, and the languages.
   `contact` is where the page's own contact links are: the help page's contact section or the landing page's join. */
export function questions(lang: Lang, facts: FaqFacts, contact: string): Question[] {
    return lang === 'ar' ? arabic(facts, contact) : english(facts, contact);
}

function period(offer: PackagePrice, lang: Lang): string {
    const days = features(offer, lang).find(({ feature }) => feature === 'days')?.text ?? '';

    return lang === 'ar' ? `«${offer.name}»، ${offer.price}: ${days}` : `${offer.name}, ${offer.price}: ${days}`;
}

function arabic(facts: FaqFacts, contact: string): Question[] {
    const channel =
        facts.request_by.whatsapp && facts.request_by.email
            ? 'برسالة واتساب أو بريد'
            : facts.request_by.whatsapp
              ? 'برسالة واتساب'
              : facts.request_by.email
                ? 'برسالة بريد'
                : null;

    return [
        {
            id: 'what',
            question: 'ما دعوة مرحب، وكيف يفتحها الضيوف؟',
            answer: [
                'دعوة مرحب صفحة لزفافكما على عنوان خاص بها، تصمّمانها بالعربية والإنجليزية. ترسلان رابطها لضيوفكما على واتساب أو غيره، فيفتحونها من هواتفهم بلا تطبيق ولا حساب.',
                'يقرأ الضيوف الدعوة، ويرون العدّ التنازلي إلى يوم الزفاف وبرنامج الحفل وطريق القاعة، ويضيفون الموعد إلى تقويمهم، ويتركون لكما تهنئة، ويردّون بالحضور أو الاعتذار حين تفتحان الردود.',
            ],
            link: { text: 'شاهد التصاميم', href: facts.gallery },
        },
        {
            id: 'free',
            question: 'هل يمكن التجربة قبل الدفع؟',
            answer: [
                'نعم. التصميم والمعاينة مجانيان، بكل التصاميم والخيارات، في معاينة خاصة لا يراها غيركما. ولا تحتاجان إلى باقة إلا لنشر الدعوة للضيوف.',
                ...(facts.registration_open ? [] : ['ومرحب الآن في مرحلة تجريبية، نفتح فيها الحسابات بدعوة.']),
            ],
        },
        {
            id: 'paying',
            question: 'كيف ندفع ثمن الباقة الآن؟',
            answer: [
                'لا دفع إلكترونياً بعد، وتُفعَّل كل باقة يدوياً. تُدفع الباقة مرة واحدة لكل دعوة، بالريال السعودي.',
                channel
                    ? `حين تصبح الدعوة جاهزة تطلبان باقتها ${channel} من تبويب «الباقة» في صفحة الدعوة، بزرّ «اطلب هذه الباقة»، فنردّ عليكما بطريقة الدفع، وحين يصلنا المبلغ نفعّل الباقة، فتظهر في التبويب وتستطيعان نشر الدعوة.`
                    : 'حين تصبح الدعوة جاهزة تطلبان باقتها من تبويب «الباقة» في صفحة الدعوة، وسنضيف هناك قريباً طريقة التواصل معنا لطلبها. ثم نردّ عليكما بطريقة الدفع، وحين يصلنا المبلغ نفعّل الباقة.',
                'لا نعد بمدة محددة للرد أو التفعيل.',
            ],
        },
        {
            id: 'languages',
            question: 'بأي لغة تكون الدعوة؟',
            answer: [
                'بالعربية والإنجليزية معاً: تكتبان كل نص باللغتين، ويختار الضيف لغته في الدعوة، ويتذكرها متصفحه. والنص الذي تتركانه فارغاً في لغة لا يظهر فيها.',
                'أما لوحة التحكم وإنشاء الحساب فبالعربية الآن.',
            ],
        },
        {
            id: 'account',
            question: 'كيف نحصل على حساب؟',
            answer: facts.registration_open
                ? ['أنشئا حساباً مجاناً من «ابدأ مجاناً»، وأكّدا البريد الإلكتروني من الرسالة التي تصلكما، ثم أنشئا دعوتكما.']
                : ['مرحب في مرحلة تجريبية، ونفتح الحسابات بدعوة. راسلانا من وسائل التواصل، وسنرد عليكما.'],
            link: facts.registration_open ? undefined : { text: 'تواصل معنا', href: contact },
        },
        {
            id: 'packages',
            question: 'ماذا تشمل كل باقة، وكم تبقى الدعوة؟',
            answer: facts.packages.length
                ? ['تختلف الباقات في عدد التصاميم، والموسيقى، ومرفقات الضيوف، وعدد التهاني والردود، ومساحة الملفات، والمدة التي تبقى فيها الدعوة محسوبة من التفعيل:']
                : ['لا باقات معروضة الآن. يبقى التصميم والمعاينة مجانيين.'],
            items: facts.packages.map((offer) => period(offer, 'ar')),
            link: facts.packages.length ? { text: 'قارن الباقات', href: facts.pricing } : undefined,
        },
        {
            id: 'changes',
            question: 'هل يمكن تعديل الدعوة بعد إرسالها؟',
            answer: [
                'نعم. تعدّلان التفاصيل والتصميم متى شئتما، ضمن ما تشمله باقتكما، ويبقى الرابط نفسه. ما تكتبانه يُحفظ مسودة لا يراها الضيوف، فإذا حفظتما التفاصيل رآها الضيوف، وتتبعها صورة معاينة الرابط.',
            ],
        },
        {
            id: 'address',
            question: 'هل يمكن تغيير عنوان الدعوة؟',
            answer: [
                'تختاران العنوان حين تنشئان الدعوة، ويمكن تغييره من تبويب «الإعدادات». ويبقى العنوان القديم محجوزاً لدعوتكما، ويوصل الضيوف إلى الجديد ما دامت الدعوة منشورة، فلا تتعطل الروابط التي أرسلتماها.',
                'لكن الضيف الذي أرسل تهنئة من العنوان القديم لا يستطيع تعديلها من الجديد.',
            ],
        },
        {
            id: 'wishes',
            question: 'من يرى تهاني الضيوف وردودهم؟',
            answer: [
                'لا تظهر تهنئة في الدعوة حتى توافقا عليها، وللمرفق موافقته أيضاً. ويستطيع الضيف أن يجعل رسالته أو مرفقه خاصاً فلا يراه غيركما، وأن يعدّل تهنئته من المتصفح الذي أرسلها منه.',
                'ولا يرى ردود الحضور إلا أنتما، ويمكنكما تنزيل كل التهاني والردود.',
            ],
            link: { text: 'سياسة الخصوصية', href: facts.privacy },
        },
        {
            id: 'attachments',
            question: 'ماذا يرفق الضيوف، وهل تُحذف المرفقات؟',
            answer: [
                'إن شملتها باقتكما يرفق الضيف مع تهنئته صورة أو رسالة صوتية أو فيديو: حتى 10 م.ب للصورة والرسالة الصوتية، و50 م.ب للفيديو، ضمن مساحة ملفات الباقة. ويستطيع إزالة مرفقه من المتصفح الذي أرسله منه.',
                facts.retention
                    ? packageRules.ar.retention
                    : 'وتبقى المرفقات ما بقيت الدعوة، حتى تحذفا التهنئة أو الدعوة أو حسابكما.',
            ],
        },
        {
            id: 'after',
            question: 'ماذا يحدث بعد الزفاف؟',
            answer: [
                'تبقى الدعوة مقروءة، ويقول مكان العدّ التنازلي إن الزفاف تمّ. ويستطيع الضيوف إرسال التهاني وتعديلها حتى ثلاثين يوماً بعد يوم الزفاف، وتبقى التهاني الموافق عليها معروضة.',
                'وحين تنتهي مدة الباقة لا يظهر على عنوان الدعوة إلا صفحة بأسمائكما تقول إنها انتهت، وتبقى لكما لوحة التحكم بكل التهاني والردود. والباقة الجديدة بعد انتهاء المدة تبدأ مدة جديدة بسعرها الكامل.',
            ],
        },
        {
            id: 'refunds',
            question: 'هل تُسترد قيمة الباقة؟',
            answer: [
                packageRules.ar.refund,
                'وفي غير ذلك يكون الاسترداد وفق تقديرنا. وحذف الدعوة أو الحساب يحذف باقتها دون استرداد، فاطلبا الاسترداد قبل الحذف.',
            ],
            link: { text: 'سياسة الاسترداد', href: facts.refunds },
        },
        {
            id: 'delete',
            question: 'كيف نحذف بياناتنا؟',
            answer: [
                'تحذفان الدعوة من تبويب «الإعدادات»، وحسابكما بكل ما فيه من صفحة الحساب، بكلمة المرور وكتابة البريد الإلكتروني. ولا يمكن التراجع عن الحذف.',
                'أما الدعوة التي تُعرض على نطاق خاص بها أو كصفحة المنصة الرئيسية، وحساب صاحبها، فلا تُحذف من لوحة التحكم: نحذفهما نحن حين تطلبان ذلك.',
            ],
            link: { text: 'سياسة الخصوصية', href: facts.privacy },
        },
    ];
}

function english(facts: FaqFacts, contact: string): Question[] {
    const channel =
        facts.request_by.whatsapp && facts.request_by.email
            ? 'by a WhatsApp message or an email'
            : facts.request_by.whatsapp
              ? 'by a WhatsApp message'
              : facts.request_by.email
                ? 'by email'
                : null;

    return [
        {
            id: 'what',
            question: 'What is a Marhab invitation, and how do guests open it?',
            answer: [
                'A Marhab invitation is a page for your wedding at an address of its own, which you design in Arabic and English. You send its link to your guests on WhatsApp or anywhere else, and they open it on their phones, with no app and no account.',
                'Guests read the invitation, see the countdown to the wedding day, the programme and the way to the venue, add the date to their calendar, leave you a wish and, once you open replies, say whether they are coming.',
            ],
            link: { text: 'See the designs', href: facts.gallery },
        },
        {
            id: 'free',
            question: 'Can we try it before paying?',
            answer: [
                'Yes. Designing and previewing are free, with every design and option, in a private preview only you can see. You need a package only to publish the invitation to your guests.',
                ...(facts.registration_open ? [] : ['Marhab is in a closed beta for now, and accounts are opened by invitation.']),
            ],
        },
        {
            id: 'paying',
            question: 'How do we pay for a package now?',
            answer: [
                'There is no online payment yet, and each package is activated by hand. A package is paid once per invitation, in Saudi riyals.',
                channel
                    ? `When the invitation is ready, you ask for its package ${channel} from the Package tab of the invitation’s dashboard. We reply with how to pay, and once the payment reaches us we activate the package, which then shows in the tab, and you can publish the invitation.`
                    : 'When the invitation is ready, you ask for its package from the Package tab of the invitation’s dashboard, where a way to reach us is coming soon. We then reply with how to pay, and once the payment reaches us we activate the package.',
                'We do not promise how soon we reply or activate it.',
            ],
        },
        {
            id: 'languages',
            question: 'Which language is the invitation in?',
            answer: [
                'Arabic and English together: you write each text in both, and each guest picks their language on the invitation, which their browser remembers. A text you leave blank in one language does not show in it.',
                'The dashboard and sign-up are in Arabic for now.',
            ],
        },
        {
            id: 'account',
            question: 'How do we get an account?',
            answer: facts.registration_open
                ? ['Make a free account with “Start free”, confirm your email address from the message you receive, then create your invitation.']
                : ['Marhab is in a closed beta, and accounts are opened by invitation. Message us and we will get back to you.'],
            link: facts.registration_open ? undefined : { text: 'Contact us', href: contact },
        },
        {
            id: 'packages',
            question: 'What does each package include, and how long does the invitation stay up?',
            answer: facts.packages.length
                ? ['The packages differ in how many designs they include, music, guests’ attachments, how many wishes and RSVPs they take, file storage and how long the invitation stays up, counted from activation:']
                : ['No packages are on sale right now. Designing and previewing stay free.'],
            items: facts.packages.map((offer) => period(offer, 'en')),
            link: facts.packages.length ? { text: 'Compare the packages', href: facts.pricing } : undefined,
        },
        {
            id: 'changes',
            question: 'Can we change the invitation after sending it?',
            answer: [
                'Yes. You change the details and the design whenever you like, within what your package includes, and the link stays the same. What you type is kept as a draft guests do not see; once you save the details, guests see them, and the link preview picture follows.',
            ],
        },
        {
            id: 'address',
            question: 'Can we change the invitation’s address?',
            answer: [
                'You choose the address when you create the invitation, and can change it from the Settings tab. The old address stays kept for your invitation and takes guests to the new one while the invitation is published, so the links you sent keep working.',
                'A guest who sent a wish from the old address cannot change it from the new one, though.',
            ],
        },
        {
            id: 'wishes',
            question: 'Who sees guests’ wishes and RSVPs?',
            answer: [
                'A wish shows on the invitation only once you approve it, and its attachment needs your approval too. A guest can keep their message or attachment private, for you alone, and change their wish from the browser they sent it from.',
                'Only you see the RSVPs, and you can download every wish and answer.',
            ],
            link: { text: 'Privacy policy', href: facts.privacy },
        },
        {
            id: 'attachments',
            question: 'What can guests attach, and are attachments deleted?',
            answer: [
                'Where your package includes them, a guest attaches a photo, a voice note or a video to their wish: up to 10 MB for a photo or voice note and 50 MB for a video, within the package’s file storage. They can remove their attachment from the browser they sent it from.',
                facts.retention
                    ? packageRules.en.retention
                    : 'Attachments stay as long as the invitation does, until you delete the wish, the invitation or your account.',
            ],
        },
        {
            id: 'after',
            question: 'What happens after the wedding?',
            answer: [
                'The invitation stays readable, and where the countdown was it says the wedding took place. Guests can send and change wishes until thirty days after the wedding day, and the approved wishes stay on show.',
                'When the package’s period ends, the invitation’s address shows only a page with your names saying it has ended, and you keep the dashboard with every wish and answer. A new package after the period starts a new period at its full price.',
            ],
        },
        {
            id: 'refunds',
            question: 'Can a package be refunded?',
            answer: [
                packageRules.en.refund,
                'Otherwise, a refund is at our discretion. Deleting the invitation or your account deletes its package without a refund, so ask for a refund before deleting.',
            ],
            link: { text: 'Refund policy', href: facts.refunds },
        },
        {
            id: 'delete',
            question: 'How do we delete our data?',
            answer: [
                'You delete an invitation from its Settings tab, and your account, with everything in it, from the account page, with your password and your email address typed out. Deleting cannot be undone.',
                'An invitation served at a domain of its own or as the platform’s home page, and its owner’s account, cannot be deleted from the dashboard: we delete them when you ask.',
            ],
            link: { text: 'Privacy policy', href: facts.privacy },
        },
    ];
}
