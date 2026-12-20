//! Optional extra restrictions on a cosmetic booster role. Only "allow" passes.
#![cfg_attr(target_arch = "wasm32", no_std)]
pub fn policy(name: &str, _seed: u32) -> &'static str {
    if !(2..=24).contains(&name.len())
        || name.starts_with('-')
        || name.contains("  ")
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" -_".contains(&b))
        || [
            "discord",
            "support",
            "official",
            "security",
            "owner",
            "moderator",
            "admin",
            "staff",
        ]
        .iter()
        .any(|word| {
            name.as_bytes()
                .windows(word.len())
                .any(|w| w.eq_ignore_ascii_case(word.as_bytes()))
        })
    {
        "deny"
    } else {
        "allow"
    }
}
kestrel_guest::export!(crate::policy);
#[test]
fn boundaries() {
    assert_eq!(policy("Copper Finch", 0), "allow");
    for name in ["", "Support", "!staff", "dIscOrd help", "@here", "a  b"] {
        assert_eq!(policy(name, 0), "deny")
    }
}
