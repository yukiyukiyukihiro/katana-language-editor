#[path = "tests/basic.rs"]
mod basic;
#[path = "tests/close.rs"]
mod close;
#[path = "tests/collapse.rs"]
mod collapse;
#[path = "tests/path_references.rs"]
mod path_references;
#[path = "tests/path_values.rs"]
mod path_values;
#[path = "tests/preparation.rs"]
mod preparation;
#[path = "tests/reorder.rs"]
mod reorder;
#[path = "tests/support.rs"]
mod support;
#[path = "tests/values.rs"]
mod values;
#[path = "tests/wire.rs"]
mod wire;

use crate::TextTabGroup;

fn group(id: &str, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.to_owned(),
        name: format!("name-{id}"),
        color_hex: format!("#{id}"),
        collapsed: false,
        members: members.iter().map(|member| (*member).to_owned()).collect(),
    }
}
