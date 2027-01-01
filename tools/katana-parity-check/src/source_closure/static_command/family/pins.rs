pub(super) const INPUT_COUNT: usize = 43;
pub(super) const LEGACY_COUNT: usize = 33;

pub(super) const EXTRA: &[(&str, &str)] = &[
    (
        "crates/katana-ui/src/app/action/file_open.rs",
        "c588c5ebf9387bf771adefac6fb8a2e71c83dca30f8c0f86305552b8be099fa6",
    ),
    (
        "crates/katana-ui/src/app/action/process_document.rs",
        "db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
    ),
    (
        "crates/katana-ui/src/app/action/process_tabs.rs",
        "91cd1cdc2936b85cf045d8d7740010211a1a8c43fd101bde698ff14a868d82ff",
    ),
    (
        "crates/katana-ui/src/app/workspace/mod.rs",
        "c2e433dff43897a35fbdf7c6fc23ef97febbf4ccc62d39903a7685e036099dd4",
    ),
    (
        "crates/katana-ui/src/app/workspace/open/mod.rs",
        "dc09565bbc19956a508a0c097b6d0ba2995103a9d5d7b3dcec5aac3fe72d2275",
    ),
    (
        "crates/katana-ui/src/app/workspace/open/handlers.rs",
        "d43fcc41b18f9ea513e3ecb0664e7a583426dacfe8b5e5c1a124ddfc363637b1",
    ),
    (
        "crates/katana-ui/src/app/workspace/open/session.rs",
        "c73ba1f73e2e88664b1969124f8f06608d057afee544407cfe4119768217428c",
    ),
    (
        "crates/katana-ui/src/app/workspace/manage.rs",
        "69aaefda615db43bc22ebcce1f4ca6975d0a65dc3ade5958f159e0f540ef1777",
    ),
    (
        "crates/katana-ui/src/app/workspace/poll.rs",
        "a027ec71f797a16c9de80ce276fd00c7359f1e4180a642baf10bbc3a45e89d49",
    ),
    (
        "crates/katana-ui/src/app/doc_close.rs",
        "c1723c2fdb336b0f0f96752c3dbc1f5f374766f272672db7e94927443f570738",
    ),
];

pub(super) fn all() -> Result<Vec<(&'static str, &'static str)>, String> {
    let legacy = super::super::pins::FILES;
    if legacy.len() != LEGACY_COUNT || legacy.len() + EXTRA.len() != INPUT_COUNT {
        return Err("family input manifest count differs".into());
    }
    let pins = legacy.iter().chain(EXTRA).copied().collect::<Vec<_>>();
    let paths = pins
        .iter()
        .map(|(path, _)| *path)
        .collect::<std::collections::BTreeSet<_>>();
    if paths.len() != INPUT_COUNT {
        return Err("duplicate family input pin".into());
    }
    Ok(pins)
}
