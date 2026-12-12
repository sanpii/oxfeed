pub fn get(name: &str) -> Option<cookie::Cookie<'_>> {
    cookies().get(name).cloned()
}

pub fn set(name: &str, value: &str, remember_me: bool) {
    let mut cookie = match get(name) {
        Some(cookie) => cookie,
        None => cookie::Cookie::new(name, value),
    };

    if remember_me {
        let duration = std::time::Duration::from_hours(365 * 24);
        cookie.set_max_age(Some(duration));
    }

    document().set_cookie(&cookie.encoded().to_string()).ok();
}

pub fn delete(name: &str) {
    let Some(mut cookie) = get(name) else {
        return;
    };

    let duration = std::time::Duration::default();
    cookie.set_max_age(Some(duration));

    document().set_cookie(&cookie.encoded().to_string()).ok();
}

fn cookies() -> cookie::CookieJar {
    let raw = document().cookie().unwrap_or_default();

    let mut jar = cookie::CookieJar::new();

    for cookie in cookie::Cookie::split_parse_encoded(raw) {
        let Ok(cookie) = cookie else {
            continue;
        };

        jar.add(cookie);
    }

    jar
}

fn document() -> web_sys::HtmlDocument {
    use wasm_bindgen::JsCast as _;

    web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .dyn_into()
        .unwrap()
}
