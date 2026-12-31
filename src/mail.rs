use laravel::mail::Mailable;

/// The link that confirms a new account's email address, in Arabic and English.
#[derive(Mailable)]
#[mail(subject = "تأكيد بريدك الإلكتروني · Confirm your email address")]
pub struct VerifyYourEmail {
    pub name: String,
    pub url: String,
}

/// The link that sets a new password, in Arabic and English.
#[derive(Mailable)]
#[mail(subject = "إعادة تعيين كلمة المرور · Reset your password")]
pub struct ResetYourPassword {
    pub name: String,
    pub url: String,
}

/// Tells the couple, after their invitation's period, that their guests' attachments will be removed and that each
/// can be downloaded from the dashboard until then, in Arabic and English.
#[derive(Mailable)]
#[mail(subject = "ستُحذف مرفقات ضيوفك قريباً · Your guests' attachments will soon be removed")]
pub struct AttachmentsWillBeRemoved {
    pub name: String,
    /// The couple's names, in each language.
    pub couple_ar: String,
    pub couple_en: String,
    pub attachments: u64,
    /// The first day they may be removed, in each language.
    pub removed_from_ar: String,
    pub removed_from_en: String,
    /// The invitation's page in the dashboard, where each attachment downloads.
    pub url: String,
}
