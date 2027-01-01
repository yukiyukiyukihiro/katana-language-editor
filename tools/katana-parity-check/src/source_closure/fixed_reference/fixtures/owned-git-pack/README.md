# Owned packed Git fixture

This PACK/IDX pair was generated once from the independent literals in
`tmp/acceptance/git-object-authority-design-20261021/generate-owned-fixture.py`.
The generator SHA-256 is
`35534e864202e6ac174ceb79818baeb9a36c7f38a7ce25f1576046738a1eb484`; the
Dulwich 1.2.17 wheel SHA-256 is
`82555d6ea6d728ed722fdfcde6658e3d2b1774ad916260fdfd90a2e7af64291a`.

The PACK SHA-256 is
`2501812b8850faa92f55716fe323debf30a499eda557d3ce5d7103f06a6809d4`, and
the IDX SHA-256 is
`1b610783b55e89eae49a3bb5a1d8c51ecfd6adfde0cf8b0904d846824ce8426f`.
The PACK's Git trailer checksum is
`203c38fc06baf55a23b012cfe70ab95a837755df`; the IDX's SHA-1 file digest is
`8b896ff46965b0e9ee8000a0cf50905e9adb3e59`.

The object graph pins commit `5312197bb0ab8116f80fed97ca2740b41ea4d39e`,
base blob `8eb65a80a0c6ab5f21ad044b9598081f4c2d5bd9`, edited blob
`c35d9e44092fa8908fd10f2d57d7fc866389d154`, and tree
`4720e1d6080ff964decbacb7c056595e9efc5168`. The generator identity is
`Owned fixture <fixture@example.invalid>`; `.invalid` is reserved for examples.
`expected-edited-body.txt` was authored from the generator's UTF-8 literal and
is independently embedded in the Rust regression, not derived from a reader.

The fixture was independently authored and is published under this project's
license. This is fixture data, not vendored Dulwich source; Dulwich was only the
one-time writer. The generated `deltify` request is not proof of a delta: the
Rust regression requires `HeaderExt::num_deltas()` to be present for both
blobs and positive for at least one. A separate corruption regression empties
a copied PACK while retaining its IDX and only claims rejection of that
unreadable/truncated pack; it does not assume that OID verification validates
the complete PACK trailer checksum.
