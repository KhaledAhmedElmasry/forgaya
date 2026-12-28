use serde_json::{Value, json};

use forgaya_actions::{Account, SignIn};
use forgaya_trackit::TrackIt;
use ureq::http::Response;
use ureq::{Agent, Body};

/// Someone who uses TrackIt in a browser. Each method is one of its own buttons.
pub struct Website {
    address: String,
    agent: Agent,
    sign_in: SignIn,
}

impl Website {
    pub fn open(address: &str, email: &str, password: &str) -> Self {
        let sign_in = TrackIt::new(address).sign_in(email, password).unwrap();
        Self {
            address: address.to_owned(),
            agent: Agent::new_with_defaults(),
            sign_in,
        }
    }

    pub fn add(&self, kind: &str, id: u32) {
        self.press(
            "",
            &json!({ "tmdbId": id, "mediaType": kind, "title": "Added There" }),
        );
    }

    pub fn remove(&self, kind: &str, id: u32) {
        let url = format!("{}/api/tracking?tmdbId={id}&mediaType={kind}", self.address);
        let answer = self
            .agent
            .delete(url)
            .header("Cookie", self.cookie())
            .call();
        data_of(answer.unwrap());
    }

    pub fn tick_movie(&self, id: u32) {
        self.press("/movie", &json!({ "tmdbId": id }));
    }

    pub fn tick_episode(&self, id: u32, season: u16, episode: u16) {
        self.press(
            "/episode",
            &json!({
                "tmdbId": id, "seasonNumber": season, "episodeNumber": episode,
                "totalAiredEpisodes": 12,
            }),
        );
    }

    /// The title as its page shows it. It is `null` when it is not in a list.
    pub fn title(&self, kind: &str, id: u32) -> Value {
        let path = format!("/api/tracking/item?tmdbId={id}&mediaType={kind}");
        self.get(&path)["data"]["item"].take()
    }

    /// Everything that Forgaya gets.
    pub fn synced(&self) -> Vec<Value> {
        let items = self.get("/api/sync")["data"]["items"].take();
        items.as_array().unwrap().clone()
    }

    fn get(&self, path: &str) -> Value {
        let url = format!("{}{path}", self.address);
        let answer = self.agent.get(url).header("Cookie", self.cookie()).call();
        data_of(answer.unwrap())
    }

    fn press(&self, button: &str, body: &Value) {
        let url = format!("{}/api/tracking{button}", self.address);
        let answer = self.agent.post(url).header("Cookie", self.cookie());
        data_of(answer.send_json(body).unwrap());
    }

    fn cookie(&self) -> String {
        format!("wt_session={}", self.sign_in.as_str())
    }
}

fn data_of(mut answer: Response<Body>) -> Value {
    let answer: Value = answer.body_mut().read_json().unwrap();
    assert_eq!(answer["success"], true, "{answer}");
    answer
}
