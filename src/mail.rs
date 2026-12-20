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
