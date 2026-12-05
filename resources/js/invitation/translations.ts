import type { Lang } from '@/types';

export const translations = {
  en: {
    and: "&",
    verseEn: "“And among His signs is that He created for you, from among yourselves, spouses so that you may find tranquility in them; and He placed between you affection and mercy.”",
    verseRef: "Surat Ar-Rum, 30:21",
    invite: "By the grace and generosity of Allah, and with hearts full of joy and gratitude, we are delighted to invite you to share the joy of the wedding of",
    occasion: "Wedding Celebration",
    dua: "Asking Allah to bless them, to bestow His blessings upon them, and to unite them in goodness, and to fill their days with affection, mercy and happiness.",
    presence: "Your presence completes our joy",
    playMusic: "Play music", pauseMusic: "Pause music", navWish: "Wishes", navMap: "Location", navMusic: "Music", navCal: "Save date",
    countdownTitle: "Counting down to the day", days: "Days", hours: "Hours", minutes: "Minutes", seconds: "Seconds",
    married: "Today we celebrate. Thank you for being part of our joy.",
    detailsTitle: "Wedding Details", ceremony: "Marriage Contract", celebration: "Wedding Celebration",
    directions: "Get directions", dress: "Dress code", rsvp: "RSVP",
    addCal: "Add to Google Calendar",
    wishesTitle: "Wishes for the Couple",
    wishesLede: "Leave a few kind words for the bride and groom. Wishes appear here once the couple has seen them.",
    yourName: "Your name", yourWish: "Your wish", send: "Send wish", update: "Update my wish",
    sending: "Sending…", sent: "Thank you! Your wish will appear once the couple approves it.",
    minePending: "Your wish is waiting for the couple's approval.",
    mineApproved: "Your wish is on the wall. If you edit it, it will need approval again.",
    mineRejected: "Your wish wasn't added to the wall.",
    needBoth: "Please add your name and a short message.",
    failed: "Your wish didn't save. Check your connection and try again.",
    tooMany: "Too many attempts. Please wait a minute and try again.",
    empty: "No wishes yet. Be the first to write one.",
    calTitle: (g: string, b: string) => `Wedding of ${g} & ${b}`
  },
  ar: {
    and: "و",
    verseEn: "", verseRef: "سورة الروم، الآية ٢١",
    invite: "بفضل الله وكرمه، وبقلوب يملؤها الفرح والامتنان، يسعدنا دعوتكم لمشاركتنا فرحة زفاف",
    occasion: "",
    dua: "سائلين الله أن يبارك لهما ويبارك عليهما ويجمع بينهما في خير، وأن يجعل أيامهما مودة ورحمة وسعادة.",
    presence: "حضوركم يكتمل به الفرح",
    playMusic: "تشغيل الموسيقى", pauseMusic: "إيقاف الموسيقى", navWish: "التهاني", navMap: "الموقع", navMusic: "موسيقى", navCal: "احفظ الموعد",
    countdownTitle: "العدّ التنازلي لليوم الموعود", days: "يوم", hours: "ساعة", minutes: "دقيقة", seconds: "ثانية",
    married: "اليوم نحتفل. شكراً لكونكم جزءاً من فرحتنا.",
    detailsTitle: "تفاصيل حفل الزفاف", ceremony: "عقد القران", celebration: "حفل الزفاف",
    directions: "الاتجاهات على الخريطة", dress: "الزي", rsvp: "تأكيد الحضور",
    addCal: "أضف إلى تقويم Google",
    wishesTitle: "تهاني للعروسين",
    wishesLede: "اترك كلمات طيبة للعريس والعروس. تظهر التهاني هنا بعد اطلاع العروسين عليها.",
    yourName: "اسمك", yourWish: "تهنئتك", send: "أرسل التهنئة", update: "حدّث تهنئتي",
    sending: "جارٍ الإرسال…", sent: "شكراً لك! ستظهر تهنئتك بعد موافقة العروسين.",
    minePending: "تهنئتك بانتظار موافقة العروسين.",
    mineApproved: "تهنئتك معروضة على الجدار. إذا عدّلتها ستحتاج إلى موافقة جديدة.",
    mineRejected: "لم تُضف تهنئتك إلى الجدار.",
    needBoth: "يرجى كتابة اسمك ورسالة قصيرة.",
    failed: "لم تُحفظ التهنئة. تحقق من الاتصال وحاول مجدداً.",
    tooMany: "محاولات كثيرة. انتظر دقيقة ثم حاول مجدداً.",
    empty: "لا توجد تهانٍ بعد. كن أول من يكتب.",
    calTitle: (g: string, b: string) => `زفاف ${g} و${b}`
  }
};

export type Translation = (typeof translations)[Lang];
