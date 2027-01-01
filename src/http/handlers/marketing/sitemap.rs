use laravel::prelude::*;

use crate::http::Lang;
use crate::http::handlers::marketing::{self, PAGES};
use crate::support::hosts::Hosts;
use crate::support::legal::{self, Policy};
use crate::support::themes;

/// Every marketing page search engines may index, in each language it answers in, each with its alternates: the
/// pages, every theme's demo, and each legal text once it is approved.
pub async fn show() -> laravel::Result<Response> {
    let hosts = Hosts::current();
    let mut pages = Vec::new();
    for (name, page) in PAGES {
        if !legal::POLICIES.contains(&name) || !Policy::find(name)?.is_draft() {
            pages.push(page.to_string());
        }
    }
    pages.extend(
        themes::library()
            .iter()
            .map(|theme| format!("/templates/{}", theme.slug)),
    );

    let mut xml = String::from(concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">"#,
        "\n",
    ));
    for page in &pages {
        xml.push_str(&entries(page, &hosts));
    }
    xml.push_str("</urlset>\n");

    Ok(xml
        .with_header("content-type", "application/xml; charset=utf-8")
        .with_header("cache-control", "public, max-age=3600"))
}

/// A page's `<url>` in each language it answers in, each naming them all and `x-default`, as its head does.
fn entries(page: &str, hosts: &Hosts) -> String {
    let url = |lang: Lang| escape(&format!("{}{}", hosts.platform_url(), lang.path(page)));
    let languages: Vec<Lang> = Lang::ALL
        .into_iter()
        .filter(|lang| marketing::has_address(*lang, page, hosts))
        .collect();
    let default = if languages.contains(&Lang::Ar) {
        Lang::Ar
    } else {
        Lang::En
    };
    let alternates: String = languages
        .iter()
        .map(|lang| (lang.code(), *lang))
        .chain([("x-default", default)])
        .map(|(hreflang, lang)| {
            format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"{hreflang}\" href=\"{}\"/>\n",
                url(lang)
            )
        })
        .collect();

    languages
        .iter()
        .map(|lang| format!("  <url>\n    <loc>{}</loc>\n{alternates}  </url>\n", url(*lang)))
        .collect()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
