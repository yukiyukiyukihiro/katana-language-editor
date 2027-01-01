"""封印・起動・過去原本の照合で同じコントローラーを使用する。"""

from hashlib import sha256


# 先頭の共通行数、移動前の全文、順序付きの責務別入力。
IMAGES = {
    "frame_guard.py": (
        46, "3e6fbf184cae4756954a683f093c9aa4cffdd052c2a9479da6cd963442ddef9b",
        (
            ("requirements.inc", "8132313cde1188c12a21a4eb3418bafbba96fe169623f1c24401569bb88ee516"),
            ("seals.inc", "aab98e847a02f5555644a07db36562c1b3c025e311d319790fd89f00845c6496"),
            ("metadata.inc", "77d467e77e7162a337dc5f0f7b15f0170d24dc41c5710e3783a31e319ce3d9dc"),
            ("publication.inc", "1eb792aee8d8f1e0577192850d9c2aa8652ad66bac0f84b00df014781f00e170"),
            ("dispatch.inc", "ec8e6ec266aba1a864d5d86680c5b5558c49d00bb394b3a90cb44322d704176f"),
        ),
    ),
    "measure.py": (
        4, "f1ebe679b2385ae550c380e25da521f47d5ccb728576aa845544a7ec4d4dd44c",
        (
            ("deadline.inc", "76644d2b942f488b7202a9218667d09f48cbe77ce958b9d46321c285016d4904"),
            ("target.inc", "4cc7a9527b23feec83dd90f96823c5bc3cdfd025f9003ae1441bbd3a98bd6962"),
            ("sampling.inc", "62239b8e3935b3bbd6cee1e22b61706e5823c2229faa5099a365666a231081be"),
            ("resolver.inc", "e08f2bd7bb0cafc7fef6450ab4036d5e23428d46b17f203f6dde21dc0af81b48"),
            ("command.inc", "29bab7642e3063c2157cc672f45001735b7c367b21b593c2b0da0daec894bcc0"),
        ),
    ),
    "owned_control.py": (
        23, "7a7e3a70575b7705ce1cf871d1b758b0b5cd76b4ff6d3c652b30f3786065d671",
        (
            ("identity.inc", "42be25c003c132b8ca1ccadd3ac0835a66787b5e75549ee96628b975a1d44897"),
            ("observations.inc", "b7d9782580fbad08d65450908f4893e5b5014dad566532ca373d3c4947971799"),
            ("lifecycle.inc", "ad20925f560d1097f82c442f536b3bdde2ca3aacb6e90bb0b79c3bfc7c3ff876"),
        ),
    ),
    "resolver_run.sh": (
        1, "d15c6abb6518b87dbb32676c20a0dacd171907ffc217e8ff84f0c7d00ac1fbc4",
        (
            ("observers.inc", "156c8fc5f4ed55bd8577c18762a19ac2c52e30963a6bf821a5ffa3e658042938"),
            ("budget.inc", "4649589abd21533507fff23140c523f9f1a63472d44937b7803c9b0305c96984"),
            ("supervision.inc", "903012ec5721286bec39a28c064d08c56baba2262b8915d925b6ae5eccf68cf0"),
        ),
    ),
    "run.sh": (
        1, "7843314f2b7a01ac059346be8f827fab382fd14aa97912d79fcde700df5920a3",
        (
            ("observers.inc", "7ad399d8c3f8f1ef03e649140bae84778a6b622b6d581568da2c99bf0f32634a"),
            ("budget.inc", "4d22b1c44ecf893a6119d6956d4503e4915e286ccc0bcfd976b8e60265b36120"),
            ("supervision.inc", "3909a923b40dd0ddafbf5352d4f9817d2086971316f405ac373c77fdc0436007"),
        ),
    ),
    "original-run.sh.data": (
        139, "7ecf5b815041ba58f4de748d6a06c1b630803bbae5f2dc757141527fcbb080c8",
        (
            ("original-run-supervision.inc", "fd43544b430cc1b4c9f454b37a366b3d8f1507836fcc3ab6c99d435c31ee4193"),
        ),
    ),
}


def regular(path):
    if path.resolve(strict=True) != path or not path.is_file():
        raise ValueError("controller member is not a regular input: " + str(path))
    return path.read_bytes()


def assemble(path, read=regular, expected=None):
    raw = read(path)
    if path.name in IMAGES:
        length, original, parts = IMAGES[path.name]
        folder = path.parent
        if path.name != "original-run.sh.data":
            folder = path.parents[1] / "controller_sections" / path.stem
            if folder.resolve(strict=True) != folder or {p.name for p in folder.iterdir()} != {n for n, _ in parts}:
                raise ValueError("controller section inventory changed: " + path.name)
        buffers = raw.splitlines(keepends=True)[:length]
        for name, checksum in parts:
            data = read(folder / name)
            if sha256(data).hexdigest() != checksum:
                raise ValueError("controller section changed: " + name)
            buffers.append(data)
        if path.name == "original-run.sh.data":
            # 過去原本の終了処理は入口に残し、分離した監視処理の後ろへ戻す。
            buffers.extend(raw.splitlines(keepends=True)[length:])
        raw = b"".join(buffers)
        if sha256(raw).hexdigest() != original:
            raise ValueError("controller differed from retained image: " + path.name)
    if expected is not None and sha256(raw).hexdigest() != expected:
        raise ValueError("controller does not match caller contract: " + path.name)
    return raw
