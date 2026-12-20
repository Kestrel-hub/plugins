//! A deterministic coin flip based on the host's event seed. Never use for wagers.
#![cfg_attr(target_arch = "wasm32", no_std)]
pub fn flip(input: &str, seed: u32) -> &'static str {
    if input == "help" {
        "Use !app coin to flip a coin."
    } else if seed.count_ones().is_multiple_of(2) {
        "Heads"
    } else {
        "Tails"
    }
}
kestrel_guest::export!(crate::flip);
#[test]
fn outcomes() {
    assert_eq!(flip("", 1), "Tails");
    assert_eq!(flip("", 3), "Heads");
}
