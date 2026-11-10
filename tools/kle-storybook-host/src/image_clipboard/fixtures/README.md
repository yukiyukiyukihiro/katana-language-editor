# Independent Codec Fixtures

`colors.jpg` and `colors.tiff` are fixed 2x2 fixtures generated with Pillow12.3.0,
not the product's Rust normalizer. Pixel order is row-major red/green/blue/white.
TIFF retains alpha17/51/123/255 exactly. JPEG is RGB, quality100, subsampling0;
its decoded constant expectations and a documented rounding bound are separate
from the product implementation.

`native-only.heic` is a fixed64x64 four-quadrant RGB image encoded with macOS
ImageIO through sips. It exercises the AppKit decode bridge where the Rust image
decoder has no HEIC support; it is not an OS clipboard or KUC E2E receipt.
Generation commands, decoded probe values and hashes are retained in
`tmp/acceptance/image-clipboard-integration-20261024/` for parent review.
