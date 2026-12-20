//! Input is lowercase and punctuation-normalized by the host.
#![cfg_attr(target_arch = "wasm32", no_std)]
pub fn classify(s: &str, _: u32) -> &'static str {
    if s == "help" {
        return "spam-guard-v1";
    }
    let (mut contact, mut gift, mut device, mut pressure, mut credentials, mut link) =
        (false, false, false, false, false, false);
    let mut prev = "";
    for word in s.split(' ') {
        match (prev, word) {
            ("dm", "me" | "if")
            | ("message" | "inbox" | "contact", "me")
            | ("direct", "message")
            | ("a", "dm") => contact = true,
            ("for", "free")
            | ("give", "out" | "away")
            | ("giving", "away")
            | ("free", "nitro")
            | (_, "giveaway") => gift = true,
            (_, "macbook" | "laptop" | "iphone" | "playstation" | "ps5" | "ipad")
            | ("graphics", "card")
            | ("gaming", "pc") => {
                device = true;
                gift |= prev == "free"
            }
            ("first", "come" | "serve" | "to")
            | ("limited", "time")
            | ("act", "now")
            | (_, "hurry") => pressure = true,
            ("seed" | "recovery", "phrase") | ("your", "wallet" | "account") => credentials = true,
            (_, "https") => link = true,
            _ => {}
        }
        prev = word;
    }
    if contact && gift && (device || pressure) {
        return "giveaway";
    }
    if credentials && (contact || link) {
        return "credentials";
    }
    if gift && contact {
        return "solicitation";
    }
    if (gift && device) || (contact && pressure) {
        return "offer";
    }
    "clear"
}
kestrel_guest::export!(crate::classify);
#[test]
fn scam_and_controls() {
    assert_eq!(
        classify(
            "hello i want to give out my southeast technical institute macbook 2022 for free it s in good health and good as new alongside a charger so it s perfect i come to give it out because i just got a new model and i thought of giving out the old one to someone who can t afford one and is in need of it strictly first come first serve dm if are interested",
            0
        ),
        "giveaway"
    );
    assert_eq!(
        classify("i have a macbook 2022 with a broken charger", 0),
        "clear"
    );
    assert_eq!(classify("dm me for the meeting notes", 0), "clear");
    assert_eq!(
        classify("please verify your account https example org", 0),
        "credentials"
    );
}
