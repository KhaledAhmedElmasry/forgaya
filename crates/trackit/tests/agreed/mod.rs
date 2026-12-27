//! What every TrackIt has to answer, the pretend ones and the real one. `calls.json` holds
//! the calls. The pretend TrackIt of the window tests is asked them too.

use std::collections::BTreeMap;

use forgaya_actions::{Account, SignIn};
use forgaya_trackit::TrackIt;
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// A title that is sent, as what is different from the example in `titles`.
type Change = Map<String, Value>;

#[derive(Deserialize)]
struct Calls {
    titles: BTreeMap<String, Change>,
    refused: BTreeMap<String, Vec<Change>>,
    kept: BTreeMap<String, Kept>,
}

/// What is sent, call after call, and what is in the account then.
#[derive(Deserialize)]
struct Kept {
    send: Vec<Vec<Change>>,
    items: Value,
}

/// Someone who sends whatever they like, as Forgaya never would.
pub struct Sender {
    address: String,
    sign_in: SignIn,
}

impl Sender {
    pub fn with_a_new_account(address: &str, email: &str, password: &str) -> Self {
        let new = TrackIt::new(address).sign_up(email, password);
        Self {
            address: address.to_owned(),
            sign_in: new.ok().expect("a new account").sign_in,
        }
    }

    /// The number of the answer, and what is in it.
    pub fn send(&self, body: &Value) -> (u16, Value) {
        let mut answer = ureq::post(format!("{}/api/sync", self.address))
            .config()
            .http_status_as_error(false)
            .build()
            .header("Cookie", format!("wt_session={}", self.sign_in.as_str()))
            .send_json(body)
            .unwrap();
        (
            answer.status().as_u16(),
            answer.body_mut().read_json().unwrap(),
        )
    }

    /// The titles in the account, without the times that the website gave them.
    fn items(&self) -> Value {
        let mut answer = ureq::get(format!("{}/api/sync", self.address))
            .header("Cookie", format!("wt_session={}", self.sign_in.as_str()))
            .call()
            .unwrap();
        let mut items = answer.body_mut().read_json::<Value>().unwrap()["data"]["items"].take();
        for item in items.as_array_mut().unwrap() {
            let item = item.as_object_mut().unwrap();
            assert!(item.remove("changedAt").is_some_and(|at| at.is_i64()));
            item.remove("addedAt");
        }
        items
    }
}

/// Asks everything in `calls.json`, each time with a new account.
pub fn answers_as_agreed(address: &str, password: &str) {
    let Calls {
        titles,
        refused,
        kept,
    } = serde_json::from_str(include_str!("calls.json")).unwrap();
    let body = |changes: &[Change]| {
        let changes: Vec<_> = changes.iter().map(|it| whole(&titles, it)).collect();
        json!({ "changes": changes })
    };
    let mut accounts = 0;
    let mut new_sender = || {
        accounts += 1;
        let email = format!("agreed-{accounts}@example.com");
        Sender::with_a_new_account(address, &email, password)
    };

    for (about, changes) in &refused {
        let sender = new_sender();
        let (status, answer) = sender.send(&body(changes));
        assert_eq!(status, 400, "{about}: {answer}");
        assert_eq!(answer["error"]["code"], "VALIDATION_ERROR", "{about}");
        assert_eq!(sender.items(), json!([]), "{about}");
    }
    for body in [json!({}), json!({ "changes": null }), json!([])] {
        assert_eq!(new_sender().send(&body).0, 400, "{body}");
    }

    for (about, Kept { send, items }) in &kept {
        let sender = new_sender();
        for changes in send {
            let (status, answer) = sender.send(&body(changes));
            assert_eq!(status, 200, "{about}: {answer}");
        }
        assert_eq!(sender.items(), *items, "{about}");
    }
}

fn whole(titles: &BTreeMap<String, Change>, change: &Change) -> Value {
    let kind = if change.get("mediaType").is_some_and(|kind| kind == "tv") {
        "tv"
    } else {
        "movie"
    };
    let mut title = titles[kind].clone();
    title.extend(change.clone());
    for name in title.remove("without").iter().flat_map(Value::as_array) {
        title.retain(|field, _| !name.iter().any(|name| name == field));
    }
    title.into()
}
