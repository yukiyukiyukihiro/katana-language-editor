"""Synthetic manifests and metadata used by KUC governance tests."""

EXPECTED_VERSION = "0.11.0"
CHECKSUM = "a" * 64


def manifest(version=f"={EXPECTED_VERSION}", **overrides):
    declaration = {"version": version, "features": ["egui", "text-raster"]}
    declaration.update(overrides)
    return {"workspace": {"dependencies": {"katana-ui-core": declaration}}}


def metadata(source="registry+https://github.com/rust-lang/crates.io-index", req=f"={EXPECTED_VERSION}", resolved_source=None):
    consumer_id = "kle-consumer 1.0.0 (path+file:///workspace)"
    kuc_source = resolved_source or source
    kuc_id = f"katana-ui-core {EXPECTED_VERSION} ({kuc_source})"
    return {
        "packages": [
            {
                "name": "kle-consumer",
                "id": consumer_id,
                "dependencies": [{"name": "katana-ui-core", "source": source, "req": req}],
            },
            {"name": "katana-ui-core", "id": kuc_id, "version": EXPECTED_VERSION, "source": kuc_source, "dependencies": []},
        ],
        "workspace_members": [consumer_id],
        "resolve": {"nodes": [
            {"id": consumer_id, "deps": [{"name": "katana-ui-core", "pkg": kuc_id}]},
            {"id": kuc_id, "deps": []},
        ]},
    }


def lockfile(source="registry+https://github.com/rust-lang/crates.io-index", checksum=CHECKSUM):
    return {"package": [{"name": "katana-ui-core", "version": EXPECTED_VERSION, "source": source, "checksum": checksum}]}
