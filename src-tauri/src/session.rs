//! Which Session to show, from a `slides-club://` link or whatever was pasted. Pure, so it's
//! tested without a window. See CONTRACT.md: these shapes match slides.club's own.

/// A Session id: 22 characters of URL-safe base64 (128 random bits).
pub fn is_session_id(id: &str) -> bool {
    id.len() == 22
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The Session id in `input`, if it names one: this build's link (`<scheme>://audience/<id>`), a
/// Session's address on this build's site (`<origin>/s/<id>` or `<origin>/s/<id>/audience`), or a
/// bare id. Anything else, including another site's address, is refused.
pub fn session_from(input: &str, scheme: &str, origin: &str) -> Option<String> {
    let input = input.trim();
    let link = format!("{scheme}://audience/");
    let page = format!("{origin}/s/");
    let id = if let Some(rest) = input.strip_prefix(&link) {
        rest.trim_end_matches('/')
    } else if let Some(rest) = input.strip_prefix(&page) {
        let rest = rest.trim_end_matches('/');
        rest.strip_suffix("/audience").unwrap_or(rest)
    } else {
        input
    };
    is_session_id(id).then(|| id.to_string())
}

/// The page the app shows for a Session: its Audience view on this build's site.
pub fn audience_url(origin: &str, id: &str) -> String {
    format!("{origin}/s/{id}/audience")
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "AbCdEfGhIjKlMnOpQr_-12";
    const SCHEME: &str = "slides-club";
    const ORIGIN: &str = "https://slides.club";

    #[test]
    fn an_id_is_22_url_safe_characters() {
        assert!(is_session_id(ID));
        assert!(!is_session_id("short"));
        assert!(!is_session_id("AbCdEfGhIjKlMnOpQr_-1!"));
        assert!(!is_session_id(&format!("{ID}x")));
    }

    #[test]
    fn reads_the_link_the_presenter_view_opens() {
        assert_eq!(
            session_from(&format!("slides-club://audience/{ID}"), SCHEME, ORIGIN),
            Some(ID.into())
        );
        assert_eq!(
            session_from(&format!("slides-club://audience/{ID}/"), SCHEME, ORIGIN),
            Some(ID.into())
        );
    }

    #[test]
    fn reads_a_pasted_session_link_or_id() {
        assert_eq!(
            session_from(&format!(" https://slides.club/s/{ID} "), SCHEME, ORIGIN),
            Some(ID.into())
        );
        assert_eq!(
            session_from(
                &format!("https://slides.club/s/{ID}/audience"),
                SCHEME,
                ORIGIN
            ),
            Some(ID.into())
        );
        assert_eq!(session_from(ID, SCHEME, ORIGIN), Some(ID.into()));
    }

    #[test]
    fn refuses_anything_else() {
        assert_eq!(session_from("", SCHEME, ORIGIN), None);
        assert_eq!(
            session_from(&format!("https://evil.example/s/{ID}"), SCHEME, ORIGIN),
            None
        );
        assert_eq!(
            session_from(
                &format!("slides-club-preview://audience/{ID}"),
                SCHEME,
                ORIGIN
            ),
            None
        );
        assert_eq!(
            session_from(&format!("slides-club://audience/{ID}/../x"), SCHEME, ORIGIN),
            None
        );
        assert_eq!(
            session_from("slides-club://audience/", SCHEME, ORIGIN),
            None
        );
    }

    #[test]
    fn shows_the_audience_view_on_this_builds_site() {
        assert_eq!(
            audience_url(ORIGIN, ID),
            format!("https://slides.club/s/{ID}/audience")
        );
    }
}
