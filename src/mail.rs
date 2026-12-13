use laravel::mail::Mailable;

/// The link that confirms a new account's email address, in Arabic and English.
#[derive(Mailable)]
#[mail(subject = "تأكيد بريدك الإلكتروني · Confirm your email address")]
pub struct VerifyYourEmail {
    pub name: String,
    pub url: String,
}
