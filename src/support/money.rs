//! Amounts in SAR, which packages are priced and charged in, held as integer halalas.

/// Reads an amount written in SAR, such as `99` or `99.50`, into halalas.
pub fn parse_sar(written: &str) -> Option<u64> {
    let written = written.trim();
    let (riyals, halalas) = written.split_once('.').unwrap_or((written, "00"));
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(riyals) || !digits(halalas) || halalas.len() > 2 {
        return None;
    }

    let halalas = format!("{halalas:0<2}");

    riyals
        .parse::<u64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(halalas.parse().ok()?)
}

/// Writes halalas as SAR, such as `99 SAR` or `99.50 SAR`.
pub fn sar(halalas: u64) -> String {
    match halalas % 100 {
        0 => format!("{} SAR", halalas / 100),
        rest => format!("{}.{rest:02} SAR", halalas / 100),
    }
}
