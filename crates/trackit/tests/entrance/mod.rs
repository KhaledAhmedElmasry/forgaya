//! What a viewer does on the website before Forgaya comes into it.

use forgaya_actions::SignIn;
use serde_json::{Value, json};

/// Makes an account there, and gives its sign-in and its recovery codes.
pub fn sign_up(address: &str, email: &str, password: &str) -> (SignIn, Vec<String>) {
    let (sign_in, mut data) = ask(address, "/api/auth/signup", email, password);
    let codes = serde_json::from_value(data["recoveryCodes"].take()).unwrap();
    (sign_in, codes)
}

pub fn log_in(address: &str, email: &str, password: &str) -> SignIn {
    ask(address, "/api/auth/login", email, password).0
}

fn ask(address: &str, path: &str, email: &str, password: &str) -> (SignIn, Value) {
    let mut answer = ureq::post(format!("{address}{path}"))
        .send_json(json!({ "email": email, "password": password }))
        .unwrap_or_else(|error| panic!("{email} was refused: {error}"));
    let cookies = answer.headers().get_all("set-cookie").iter();
    let sign_in = cookies
        .filter_map(|cookie| cookie.to_str().ok()?.strip_prefix("wt_session="))
        .filter_map(|cookie| cookie.split(';').next())
        .find(|value| !value.is_empty())
        .map(|value| SignIn::new(value.to_owned()))
        .unwrap();
    let mut body: Value = answer.body_mut().read_json().unwrap();
    (sign_in, body["data"].take())
}
