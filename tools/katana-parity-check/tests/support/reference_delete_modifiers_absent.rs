#[test]
fn modifier_absent_does_not_mutate_control_keys() -> Result<(), Box<dyn std::error::Error>> {
    for key in [Key::H, Key::K, Key::U, Key::W] {
        let result = observation(
            "one two\nthree",
            cursor(5),
            Some(key_event(key, Modifiers::NONE)),
            true,
        )?;
        assert_eq!(result.text, "one two\nthree");
        assert_eq!(result.cursor, cursor(5));
        assert!(!result.changed);
    }
    Ok(())
}
