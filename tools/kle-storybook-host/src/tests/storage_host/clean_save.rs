use super::{FileFixture, apply};
use crate::context::ContextProjection;
use std::{error::Error, fs};

#[test]
fn readonly_and_externally_changed_clean_file_save_are_noops() -> Result<(), Box<dyn Error>> {
    let fixture = FileFixture::new("text")?;
    let host = fixture.host(true)?;
    let original_permissions = fs::metadata(fixture.path())?.permissions();
    let mut readonly_permissions = original_permissions.clone();
    readonly_permissions.set_readonly(true);
    fs::set_permissions(fixture.path(), readonly_permissions)?;

    let menu = ContextProjection::for_state(&host.shared().borrow());
    assert!(menu.items[0].enabled);
    let before = host.state();
    apply(&host, vec!["save"])?;
    assert_eq!(host.state(), before);
    assert_eq!(fixture.read()?, "text");

    fs::set_permissions(fixture.path(), original_permissions)?;
    fixture.write("external")?;
    let before = host.state();
    apply(&host, vec!["save"])?;
    assert_eq!(host.state(), before);
    assert_eq!(fixture.read()?, "external");
    Ok(())
}
