/* WHY: SHA-256 pins identify fixed Git blobs independently of audit input. */
pub(super) const REVISION: &str = "4f6a6287c650a38633c7baeb544a92e739c68567";

macro_rules! source_pins {
    ($($name:ident: $path:literal => $sha:literal),+ $(,)?) => {
        $(pub(super) const $name: &str = $path;)+
        pub(super) const FILES: &[(&str, &str)] = &[$(($name, $sha)),+];
    };
}

source_pins! {
    DOCUMENT_CONTRACT: "crates/katana-ui/src/app/document_contract.rs" =>
        "b926b984d5e68927330bd90b07bf3d5e7f5f23ad1bc60e57c170ec84fdd35490",
    UI_LIB: "crates/katana-ui/src/lib.rs" =>
        "f13117b1d8f8a092bd183fa336fa8c02252836b819c77bce1a4476f9767fd564",
    ACTION_EXPORT: "crates/katana-ui/src/app_action.rs" =>
        "78a3b4ad8834b07ed93bdbb8fd3cebef7cbc93312419e65c745241c3f807791b",
    ACTION_TYPES: "crates/katana-ui/src/app_action_types.rs" =>
        "aa8ba0dd7834c1040c946675d89491262bcafbd2e73756a2eca2d27d1fba78e5",
    APP_STATE: "crates/katana-ui/src/app_state.rs" =>
        "73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541",
    STATE: "crates/katana-ui/src/state/mod.rs" =>
        "04aa2a2126359aea4e74566485ee774cf1e9321429318687fe0dbb1174feaad2",
    CONFIG: "crates/katana-ui/src/state/config.rs" =>
        "b089600c61fe037b93ed3131042ed868fbf382ea8f3becda9bfbb220444fb77c",
    CONTEXT: "crates/katana-ui/src/state/shortcut_context.rs" =>
        "07b9ec129d4f9c691e5eb4157b5a5458cee8962a9a1c52ad04844a6c8f522f35",
    INVENTORY: "crates/katana-ui/src/state/command_inventory/mod.rs" =>
        "d58148bb43e2c8bbde804bd0761053dff216faa09a28f38c8ef4571ba7006f85",
    ITEM_TYPES: "crates/katana-ui/src/state/command_inventory/types.rs" =>
        "5143365af4f7f5660b94f6ead6accb1d5b123c51db34a47a9aae81e1ad503461",
    APP_COMMANDS: "crates/katana-ui/src/state/command_inventory/app_commands.rs" =>
        "0a800ed2fdd929871cb2ccf535e770a360a2b0f1684bee1611f00c03934279ea",
    FILE_COMMANDS: "crates/katana-ui/src/state/command_inventory/file_commands.rs" =>
        "2cde3748ffd1e2228fd4ee45e914a010e795d7ceab1781fdb60b0643e5c6ed18",
    VIEW_COMMANDS: "crates/katana-ui/src/state/command_inventory/view_commands.rs" =>
        "f73e623798485c5e5e01ddf0cd3300590a957b1b9fe01d043715031aa7c7988a",
    HELP_COMMANDS: "crates/katana-ui/src/state/command_inventory/help_commands.rs" =>
        "0818252d8fc31ac00de34bfc401d4d84cf5c9d45f002f0f533eab67078708376",
    EDIT_COMMANDS: "crates/katana-ui/src/state/command_inventory/edit_commands.rs" =>
        "a203962783331bdd60c01773967df08827411fb06530fc345df499e64e7c9e03",
    SHELL_UI: "crates/katana-ui/src/shell_ui/mod.rs" =>
        "538fc8f735daf5303d2c36bd899b44a65d06bedb4732bd6da58004627ab16a79",
    SHORTCUTS: "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs" =>
        "6301928e5f5b6069d18f8e68e54a6ff3ad1ff6ca50588e100950d8a113f37a8d",
    UPDATE: "crates/katana-ui/src/shell_ui/shell_ui_update.rs" =>
        "3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
    KEYS: "crates/katana-ui/src/shell_ui/shortcut_keys.rs" =>
        "72d260b66d3384ba05263358c3de20692f7724153d1557fcc8a0054467222870",
    SHELL: "crates/katana-ui/src/shell/mod.rs" =>
        "be013dc77f791c249336e381e387f64443f9ac3acc119af3c94a9d57babb692a",
    SHELL_TYPES: "crates/katana-ui/src/shell/types.rs" =>
        "5663098c352d2ddd3ca54870cfb45e6c91caeb6079148672ee0afefff857a095",
    APP: "crates/katana-ui/src/app/mod.rs" =>
        "ca24b08805c822930f8a51c19d21ca5f82d222142b028b100fcc570991c7faa5",
    DOCUMENT: "crates/katana-ui/src/app/document.rs" =>
        "8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f",
    ACTION: "crates/katana-ui/src/app/action/mod.rs" =>
        "e69516184484471a5e3fe8c86c3b56e579d48bb8ec0513ea4b39b56172f8dc2a",
    DISPATCH: "crates/katana-ui/src/app/action/dispatch.rs" =>
        "24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
    SECONDARY: "crates/katana-ui/src/app/action/dispatch_secondary.rs" =>
        "ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
    TERTIARY: "crates/katana-ui/src/app/action/dispatch_tertiary.rs" =>
        "115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
    PLATFORM: "crates/katana-platform/src/lib.rs" =>
        "f581a9759a185f15be618786cb4f0d5cf998e1ce1562181dc1e17d85fd6621b4",
    SETTINGS: "crates/katana-platform/src/settings.rs" =>
        "61efaf086bb51db8fd7fbfeb637912f7bbb0cedbf1f6cf02846b5a36b9781c6e",
    SETTINGS_SERVICE: "crates/katana-platform/src/settings/service.rs" =>
        "ec1eba7ce6d11c49f50e4b893674cacf094db82a2809434f05a3f39c3a7f0f61",
    SETTINGS_TYPES: "crates/katana-platform/src/settings/types/mod.rs" =>
        "ce461ee8c835fe7fccfb5f6e1859585629930c1a31db423193b91939b5aed671",
    APP_SETTINGS: "crates/katana-platform/src/settings/types/app.rs" =>
        "be9d355084b192545ceb52f15b02ac8ff82a3f9f99c59c40c2d96e8bf8f5c430",
    OS_SETTINGS: "crates/katana-platform/src/settings/types/shortcut.rs" =>
        "540bf30d5d6cbbb36bd22f620d8ddc718fee7a8b99b63d6162326a173223808a",
}
