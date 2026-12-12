impl Api {
    #[must_use]
    pub fn token() -> String {
        crate::cookies::get("token")
            .map(|x| x.value().to_string())
            .unwrap_or_default()
    }

    fn set_token(token: &str, remember_me: bool) {
        crate::cookies::set("token", token, remember_me);
    }

    fn clear_token() {
        crate::cookies::delete("token");
    }
}
