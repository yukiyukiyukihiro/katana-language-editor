use super::ViewSourcePin;

/* WHY: 表示コマンドの登録元、入力・振り分け、状態の保存・復元をそれぞれ元ファイルに照合する。 */
pub(super) const REVIEWED: &[ViewSourcePin] = &[
    ViewSourcePin {
        requirement: "view.command-toggle-split",
        row_sha256: "sha256:3d00ed02cb849fbe72ca96b50e091622b987f6ee36fa184f0bf1b6268ba016ed",
        ordinals: &[0, 2],
        reference_sha256: "sha256:a6cdb47233bc1025af72e5f1816d5dcb0db81c3f2710d03a8d4c2dcf6b10af00",
    },
    ViewSourcePin {
        requirement: "view.command-toggle-code-preview.from-split",
        row_sha256: "sha256:36dc19d27feacbc8b410b9e9712bd13d9585b6ea81494ea80df10233fc10d1dc",
        ordinals: &[0, 2],
        reference_sha256: "sha256:fa01aaf50d2a88fc0d8c13a7803d0dbf0a9c6700811f3bbf39c6b5e96e6f38c1",
    },
    ViewSourcePin {
        requirement: "view.command-toggle-code-preview.from-preview",
        row_sha256: "sha256:f8086ab10983010c80a459640e752e9a09b8d0c0dd9a8b952f342e96d4ef6e4a",
        ordinals: &[0, 2],
        reference_sha256: "sha256:7c010f772d92e177080a09af64adf61ff6d4cbf3ed585015ed44ab7c187e7453",
    },
    ViewSourcePin {
        requirement: "view.command-toggle-code-preview.from-code",
        row_sha256: "sha256:952d50a8fc505a07d1c0803f28ef9fc89e291ab9b928978380eb4c7a3cadd410",
        ordinals: &[0, 2],
        reference_sha256: "sha256:d2ae4359a12c9757c759a87a4e06f286dd8853881e7ba94df50e012987706bb5",
    },
    ViewSourcePin {
        requirement: "view.set-mode.split",
        row_sha256: "sha256:afff7c3abea6a943a97ec7a80c77af91f8801318240c021d6439e976cbcd5b5a",
        ordinals: &[0, 2],
        reference_sha256: "sha256:a4a2227bf172a3ec54aa7a222db2b4c85547a045dca89e8e25530a290faab795",
    },
    ViewSourcePin {
        requirement: "view.set-mode.preview-only",
        row_sha256: "sha256:2fbdd1f057ddae25ed5820cab63eec120b2cb98c6e949ff645ff5825d42c1e8a",
        ordinals: &[0, 2],
        reference_sha256: "sha256:6b866579628303141263aad03093dd405ac6abfbe223988cb282fab98c71c558",
    },
    ViewSourcePin {
        requirement: "view.set-mode.code-only",
        row_sha256: "sha256:b64d2b1417ba0250ed0ca67c435b376321576051cb1a0d05fbdb8ba6c3ca09f6",
        ordinals: &[0, 2],
        reference_sha256: "sha256:f32bca36bc9f755038683edd4a638e28af4e8d107d46fe1c2297996067415a31",
    },
    ViewSourcePin {
        requirement: "view.split-direction.horizontal-to-vertical",
        row_sha256: "sha256:cb5137b50dbe992389dd3236feea49c61c83dd5be41c8b0f5930e52a40189e21",
        ordinals: &[0, 2],
        reference_sha256: "sha256:9fd981b8b8309bf57cc561dbde9a03ab40ad870264e96ff686dcc1b660707dc9",
    },
    ViewSourcePin {
        requirement: "view.split-direction.vertical-to-horizontal",
        row_sha256: "sha256:1098b69435feac78fb330e3f61cf15edc0807f920fd80320ed91e92a78cc1974",
        ordinals: &[0, 2],
        reference_sha256: "sha256:def6bdc22f6552524a5e8c8c41abb7c81bf6da337546aeca1a11a06edbec624e",
    },
    ViewSourcePin {
        requirement: "view.pane-order.editor-to-preview-first",
        row_sha256: "sha256:5ae84ebd7d078ff59a6c953d19e491d14ad12fb645b61317a83de55e14788984",
        ordinals: &[0, 2],
        reference_sha256: "sha256:62bae39665675201c107ef05bc8f8c93f23e674f5f5d1dc9a3f166a2f23606aa",
    },
    ViewSourcePin {
        requirement: "view.pane-order.preview-to-editor-first",
        row_sha256: "sha256:0ea70cd0336894b163e9c24e7f2085feaf543d595082f10bf2daa3e969a814f4",
        ordinals: &[0, 2],
        reference_sha256: "sha256:a7f6306b5044312cb81e7532f75c868a0e18fd043c804f7eb2e0ad0ff0bf7e9d",
    },
    ViewSourcePin {
        requirement: "view.scroll-sync.enable",
        row_sha256: "sha256:313a6c3f0763ca6dbd589280900d7175306db88d4c0c78bffaaeba9ceba18258",
        ordinals: &[0, 2],
        reference_sha256: "sha256:7dac2c4be1d9c5b730dc5112bfe4808a7466d66aaa60222119136fe92dd59bb0",
    },
    ViewSourcePin {
        requirement: "view.scroll-sync.disable",
        row_sha256: "sha256:43ee92b40cf3acf64162aaae5433ee26b8da9613d65d306a584adac756473f6f",
        ordinals: &[0, 2],
        reference_sha256: "sha256:0048b1d6cc921f4563a0eac29ed5d07dbeb86fdb4de17cba88a0b8d584bf478a",
    },
    ViewSourcePin {
        requirement: "view.layout-persistence",
        row_sha256: "sha256:28f78f9e52e48b559dd65fc7572f3bcee54fa9139f994caef17ca3b690640d57",
        ordinals: &[0, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22],
        reference_sha256: "sha256:ff28c6e33481ec68785c056e9df5a69985aafa7b903238b94e9311272718d728",
    },
];
