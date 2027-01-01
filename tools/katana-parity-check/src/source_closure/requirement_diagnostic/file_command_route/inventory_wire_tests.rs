#![cfg(test)]

use super::super::{Command, Registration};
use crate::source_closure::{
    fingerprint::sha256_hex,
    requirement_reference_catalog::model::{Span, SyntaxEvidence},
};
use std::collections::BTreeMap;

const LEGACY_WIRE: &[u8] = br#"{"path":"file.rs","file_sha256":"file-hash","inventory_extension":{"raw":"e","span":{"start":0,"end":1},"sha256":"evidence-hash"},"commands":[{"id":"a","source":{"raw":"a","span":{"start":0,"end":1},"sha256":"evidence-hash"},"fields":{"action":{"raw":"a","span":{"start":0,"end":1},"sha256":"evidence-hash"}}},{"id":"b","source":{"raw":"b","span":{"start":0,"end":1},"sha256":"evidence-hash"},"fields":{"action":{"raw":"b","span":{"start":0,"end":1},"sha256":"evidence-hash"}}}]}"#;

type Mutation = (&'static str, fn(&mut Registration));
const LEGACY_FIELD_MUTATION_COUNT: usize = 20;
const MUTATIONS: &[Mutation] = &[
    ("path", |r| r.path.push('x')),
    ("file digest", |r| r.file_sha256.push('x')),
    ("extension source", |r| r.inventory_extension.raw.push('x')),
    ("extension span start", |r| {
        r.inventory_extension.span.start += 1
    }),
    ("extension span end", |r| {
        r.inventory_extension.span.end += 1
    }),
    ("extension digest", |r| {
        r.inventory_extension.sha256.push('x')
    }),
    ("command id", |r| r.commands[0].id.push('x')),
    ("command source", |r| r.commands[0].source.raw.push('x')),
    ("command span start", |r| {
        r.commands[0].source.span.start += 1
    }),
    ("command span end", |r| r.commands[0].source.span.end += 1),
    ("command digest", |r| r.commands[0].source.sha256.push('x')),
    ("command order", |r| r.commands.swap(0, 1)),
    ("command population", |r| {
        r.commands.pop();
    }),
    ("field population", |r| {
        r.commands[0].fields.remove("action");
    }),
    ("field evidence", |r| {
        r.commands[0].fields.insert("action".into(), evidence("x"));
    }),
    ("field name", |r| {
        r.commands[0].fields.insert("extra".into(), evidence("x"));
    }),
    ("field span", |r| {
        for value in r.commands[0].fields.values_mut() {
            value.span.end += 1;
        }
    }),
    ("field digest", |r| {
        for value in r.commands[0].fields.values_mut() {
            value.sha256.push('x');
        }
    }),
    ("field span start", |r| {
        for value in r.commands[0].fields.values_mut() {
            value.span.start += 1;
        }
    }),
    ("field name without population change", |r| {
        let count = r.commands[0].fields.len();
        if let Some(value) = r.commands[0].fields.remove("action") {
            r.commands[0].fields.insert("renamed".into(), value);
        }
        assert_eq!(r.commands[0].fields.len(), count);
    }),
];

#[test]
fn registration_preserves_exact_legacy_four_field_bytes_and_order() -> Result<(), String> {
    let actual = serialize(&fixture())?;
    assert_eq!(actual, LEGACY_WIRE);
    Ok(())
}

#[test]
fn internal_owner_changes_do_not_change_legacy_wire_or_digest() -> Result<(), String> {
    let mut registration = fixture();
    let before = positive_baseline()?;
    let original_owner = registration.owner.clone();
    registration.owner = "ForeignOwner".into();
    assert_ne!(registration.owner, original_owner);
    let after = serialize(&registration)?;
    assert_eq!(after, before);
    assert_eq!(sha256_hex(&after), sha256_hex(&before));
    Ok(())
}

#[test]
fn each_legacy_field_and_command_order_remains_digest_bound() -> Result<(), String> {
    let before = positive_baseline()?;
    assert_eq!(MUTATIONS.len(), LEGACY_FIELD_MUTATION_COUNT);
    for &(label, mutate) in MUTATIONS {
        let mut registration = fixture();
        mutate(&mut registration);
        let after = serialize(&registration)?;
        assert_ne!(after, before, "no-op wire mutation: {label}");
        assert_ne!(sha256_hex(&after), sha256_hex(&before), "{label}");
    }
    Ok(())
}

#[test]
fn registration_population_and_order_remain_digest_bound() -> Result<(), String> {
    positive_baseline()?;
    let mut other = fixture();
    other.path = "other.rs".into();
    let mut registrations = vec![fixture(), other];
    let before = serde_json::to_vec(&registrations).map_err(|error| error.to_string())?;
    registrations.swap(0, 1);
    assert_digest_changes(&registrations, &before)?;
    registrations.swap(0, 1);
    registrations.pop();
    assert_digest_changes(&registrations, &before)
}

fn positive_baseline() -> Result<Vec<u8>, String> {
    let bytes = serialize(&fixture())?;
    assert_eq!(bytes, LEGACY_WIRE);
    Ok(bytes)
}

fn assert_digest_changes(value: &[Registration], before: &[u8]) -> Result<(), String> {
    let after = serde_json::to_vec(value).map_err(|error| error.to_string())?;
    assert_ne!(after, before);
    assert_ne!(sha256_hex(&after), sha256_hex(before));
    Ok(())
}

fn serialize(value: &Registration) -> Result<Vec<u8>, String> {
    serde_json::to_vec(value).map_err(|error| error.to_string())
}

fn fixture() -> Registration {
    Registration {
        path: "file.rs".into(),
        owner: "OriginalOwner".into(),
        file_sha256: "file-hash".into(),
        inventory_extension: evidence("e"),
        commands: vec![command("a"), command("b")],
    }
}

fn command(id: &str) -> Command {
    Command {
        id: id.into(),
        source: evidence(id),
        fields: BTreeMap::from([("action".into(), evidence(id))]),
    }
}

fn evidence(raw: &str) -> SyntaxEvidence {
    SyntaxEvidence {
        raw: raw.into(),
        span: Span { start: 0, end: 1 },
        sha256: "evidence-hash".into(),
    }
}
