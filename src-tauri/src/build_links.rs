//! Build links: turns a link from a build site into the Path of Building code
//! behind it.
//!
//! Only the sites Path of Building itself imports from are fetched, at the
//! same "raw code" addresses PoB uses (PoB2's Modules/BuildSiteTools.lua).
//! Those sites publish them for PoB. Other build sites, such as Maxroll's
//! planner pages or Mobalytics, aren't fetched or scraped; the app explains how to
//! copy the build from there instead.

use std::time::Duration;

pub(crate) const USER_AGENT: &str = concat!(
    "poe2-build-planner/",
    env!("CARGO_PKG_VERSION"),
    " (desktop build planner; imports user-pasted build links)"
);

/// What a pasted link points to.
#[derive(Debug, PartialEq, Eq)]
pub enum Link {
    /// A site PoB imports from: fetch the code at `url`.
    Raw { site: &'static str, url: String },
    /// A build site we don't fetch from: tell the user how to get the code.
    Guide { site: &'static str, hint: &'static str },
    /// A web link we don't know.
    Unknown,
}

struct RawSite {
    site: &'static str,
    /// Host (without "www.") and path prefix of the link.
    host: &'static str,
    prefix: &'static str,
    /// Raw code address; `{id}` is replaced by the rest of the link's path.
    raw: &'static str,
}

/// The sites in PoB2's own import list, with its download addresses.
const RAW_SITES: &[RawSite] = &[
    RawSite { site: "Maxroll", host: "maxroll.gg", prefix: "/poe2/pob/", raw: "https://maxroll.gg/poe2/api/pob/{id}" },
    RawSite { site: "pob.codes", host: "pob.codes", prefix: "/b/", raw: "https://api.pob.codes/{id}/raw" },
    RawSite { site: "pobb.in", host: "pobb.in", prefix: "/", raw: "https://pobb.in/pob/{id}" },
    RawSite { site: "poe.ninja", host: "poe.ninja", prefix: "/poe2/pob/", raw: "https://poe.ninja/poe2/pob/raw/{id}" },
    RawSite { site: "poe.ninja", host: "poe2.ninja", prefix: "/pob/", raw: "https://poe.ninja/poe2/pob/raw/{id}" },
    RawSite { site: "poe2db", host: "poe2db.tw", prefix: "/pob/", raw: "https://poe2db.tw/pob/{id}/raw" },
    RawSite { site: "Pastebin", host: "pastebin.com", prefix: "/", raw: "https://pastebin.com/raw/{id}" },
    RawSite { site: "Rentry", host: "rentry.co", prefix: "/", raw: "https://rentry.co/paste/{id}/raw" },
];

const MAXROLL_HINT: &str = "Maxroll planner and guide pages aren't read directly. On the planner, use its Path of Building export: paste the maxroll.gg/poe2/pob/… link it gives you, or the code itself. A .build file from the guide works too (Open .build).";
const MOBALYTICS_HINT: &str = "Mobalytics pages aren't read directly. Use the build's Path of Building export on Mobalytics, then paste the code (or a pobb.in / pastebin link) here.";
const GENERIC_HINT: &str = "This site isn't one Path of Building imports from. Use the site's Path of Building export, then paste the code or a pobb.in, poe.ninja or pastebin link here.";

/// Splits "https://host/path?query#frag" into (host without "www.", path).
fn split_url(text: &str) -> Option<(String, String)> {
    let rest = text.strip_prefix("https://").or_else(|| text.strip_prefix("http://"))?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = rest[..end].to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    let mut path = rest[end..].to_string();
    if let Some(i) = path.find(['?', '#']) {
        path.truncate(i);
    }
    if path.is_empty() {
        path.push('/');
    }
    Some((host, path))
}

/// What the pasted text points to, or None when it isn't a web link.
pub fn classify(text: &str) -> Option<Link> {
    let text = text.trim();
    let (host, path) = split_url(text)?;
    for s in RAW_SITES {
        if host != s.host {
            continue;
        }
        if let Some(id) = path.strip_prefix(s.prefix) {
            let id = id.trim_end_matches('/');
            // An id is one path segment of URL-safe characters.
            if !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Some(Link::Raw { site: s.site, url: s.raw.replace("{id}", id) });
            }
        }
    }
    Some(match host.as_str() {
        "maxroll.gg" => Link::Guide { site: "Maxroll", hint: MAXROLL_HINT },
        "mobalytics.gg" => Link::Guide { site: "Mobalytics", hint: MOBALYTICS_HINT },
        _ => Link::Unknown,
    })
}

/// Downloads the build code behind a link. Errors are messages for the user.
pub fn fetch_code(text: &str) -> Result<String, String> {
    let (site, url) = match classify(text) {
        Some(Link::Raw { site, url }) => (site, url),
        Some(Link::Guide { hint, .. }) => return Err(hint.to_string()),
        Some(Link::Unknown) => return Err(GENERIC_HINT.to_string()),
        None => return Err("That isn't a web link.".to_string()),
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let mut response = match agent.get(&url).header("User-Agent", USER_AGENT).call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(404)) => return Err(format!("{site} doesn't have that build (it may have been deleted).")),
        Err(ureq::Error::StatusCode(429)) => return Err(format!("{site} asked us to slow down. Wait a minute and try again.")),
        Err(ureq::Error::StatusCode(code)) => return Err(format!("{site} answered with an error ({code}). Try again later.")),
        Err(e) => return Err(format!("Couldn't reach {site}: {e}")),
    };
    let body = response
        .body_mut()
        .with_config()
        .limit(5 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("Couldn't read the build from {site}: {e}"))?;
    let code = body.trim().to_string();
    if code.is_empty() || code.starts_with('<') {
        return Err(format!("{site} didn't return a build code for that link."));
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(text: &str) -> String {
        match classify(text) {
            Some(Link::Raw { url, .. }) => url,
            other => panic!("{text}: {other:?}"),
        }
    }

    #[test]
    fn pob_sites_map_to_their_raw_addresses() {
        assert_eq!(raw("https://pobb.in/AbC-12_x"), "https://pobb.in/pob/AbC-12_x");
        assert_eq!(raw(" https://pobb.in/AbC/ "), "https://pobb.in/pob/AbC");
        assert_eq!(raw("https://poe.ninja/poe2/pob/1a2b"), "https://poe.ninja/poe2/pob/raw/1a2b");
        assert_eq!(raw("https://maxroll.gg/poe2/pob/xyz9"), "https://maxroll.gg/poe2/api/pob/xyz9");
        assert_eq!(raw("https://pastebin.com/abcd1234?x=1"), "https://pastebin.com/raw/abcd1234");
        assert_eq!(raw("https://www.pob.codes/b/q_w-e"), "https://api.pob.codes/q_w-e/raw");
        assert_eq!(raw("https://poe2db.tw/pob/42"), "https://poe2db.tw/pob/42/raw");
    }

    #[test]
    fn other_build_sites_get_a_hint() {
        assert!(matches!(
            classify("https://maxroll.gg/poe2/planner/abc123"),
            Some(Link::Guide { site: "Maxroll", .. })
        ));
        assert!(matches!(
            classify("https://mobalytics.gg/poe-2/builds/some-build"),
            Some(Link::Guide { site: "Mobalytics", .. })
        ));
        assert_eq!(classify("https://example.com/build"), Some(Link::Unknown));
        // Paths with more segments, or odd characters, aren't build ids.
        assert_eq!(classify("https://pobb.in/a/b"), Some(Link::Unknown));
        assert_eq!(classify("https://pastebin.com/a%20b"), Some(Link::Unknown));
        assert_eq!(classify("eNrtfQ..."), None);
    }
}

#[cfg(test)]
mod live {
    /// Needs the internet: `cargo test -- --ignored live`.
    #[test]
    #[ignore]
    fn fetches_a_pastebin_link() {
        let r = super::fetch_code("https://pastebin.com/doesnotexist0");
        eprintln!("{r:?}");
        assert!(r.is_err());
    }
}
