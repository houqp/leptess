extern crate image;
extern crate leptess;

use std::io::Cursor;

use leptess::LepTess;

#[test]
fn test_read_pix() {
    let img = image::open("./tests/di.png").unwrap();
    let mut tiff_buffer = Vec::new();
    img.write_to(&mut Cursor::new(&mut tiff_buffer), image::ImageFormat::Tiff)
        .unwrap();

    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();

    lt.set_image_from_mem(&tiff_buffer).unwrap();

    let text = lt.get_utf8_text().unwrap();

    let mut lines = text.lines();
    assert_eq!(
        "We hold these truths to be self-evident, that all men",
        lines.nth(14).unwrap()
    );
    assert_eq!(
        "are created equal, that they are endowed by their",
        lines.nth(0).unwrap()
    );
}

#[test]
fn test_set_image_data() {
    let img = image::open("./tests/di.png").unwrap().to_luma8();

    let mut api = leptess::tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    api.set_image_data(
        img.as_raw(),
        img.width() as i32,
        img.height() as i32,
        1,
        img.width() as i32,
    )
    .unwrap();

    let text = api.get_utf8_text().unwrap();

    let mut lines = text.lines();
    assert_eq!(
        "We hold these truths to be self-evident, that all men",
        lines.nth(14).unwrap()
    );

    // the buffer must be large enough for the given dimensions
    assert_eq!(
        api.set_image_data(&[0, 0, 0], 2, 2, 1, 2),
        Err(leptess::tesseract::TessSetImageError::DimensionsExceedImageSize())
    );

    // dimensions that cannot describe an image are reported instead of loading nothing and
    // reporting success
    for (width, height, bytes_per_pixel, bytes_per_line) in
        [(-3, -2, 1, -2), (0, 2, 1, 2), (2, 0, 1, 2), (2, 2, 1, 0)]
    {
        assert_eq!(
            api.set_image_data(
                &[0, 0, 0, 0],
                width,
                height,
                bytes_per_pixel,
                bytes_per_line
            ),
            Err(leptess::tesseract::TessSetImageError::InvalidDimensions())
        );
    }

    // plumbing accepts a 16 bit pixel format, which Tesseract cannot copy
    for bytes_per_pixel in [-1, 2, 5] {
        assert_eq!(
            api.set_image_data(&[255, 255], 1, 1, bytes_per_pixel, 2),
            Err(leptess::tesseract::TessSetImageError::UnsupportedPixelFormat(bytes_per_pixel))
        );
    }

    // a 1-bit image is still valid with bytes_per_pixel = 0 and a padded row size
    api.set_image_data(&[0xff], 8, 1, 0, 1).unwrap();
    assert_eq!(api.get_image_dimensions(), Some((8, 1)));

    // the 24 and 32 bit formats are accepted; the 32 bit case uses dimensions that differ from
    // the 24 bit one, so its assertion cannot be satisfied by the image the earlier call left
    api.set_image_data(&[0; 12], 2, 2, 3, 6).unwrap();
    assert_eq!(api.get_image_dimensions(), Some((2, 2)));
    api.set_image_data(&[0; 16], 4, 1, 4, 16).unwrap();
    assert_eq!(api.get_image_dimensions(), Some((4, 1)));
}

/// Geometry whose `c_int` products wrap in plumbing must be rejected before reaching the native
/// call, which would otherwise read `height * bytes_per_line` bytes from a far shorter slice.
#[test]
fn test_set_image_data_overflow_bounds() {
    use leptess::tesseract::TessSetImageError;

    let mut api = leptess::tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();

    // `height * bytes_per_line` wraps to zero as a `c_int`, so plumbing sees a zero-sized image
    // and accepts a one byte buffer; the native call would read four gigabytes out of bounds.
    // The wrapper bounds the buffer in `usize` instead, so the only outcome is an error.
    let res = api.set_image_data(&[0u8; 1], 1, 65536, 1, 65536);
    assert!(matches!(
        res,
        Err(TessSetImageError::DimensionsExceedImageSize())
            | Err(TessSetImageError::DimensionsExceedMemory())
    ));

    // `width * bytes_per_pixel` wraps to a negative `c_int`, so plumbing's row check passes and
    // the native call would read `width * bytes_per_pixel` bytes from a four byte buffer. The
    // wrapper computes the row in `usize`, where it is plainly larger than `bytes_per_line`.
    assert_eq!(
        api.set_image_data(&[0u8; 4], 600_000_000, 1, 4, 4),
        Err(TessSetImageError::ImageWidthExceedsBytesPerLine())
    );

    // A buffer a 64 bit machine can back with a real slice, but that plumbing can only compute as a
    // wrapping `c_int`: 512 * 4_194_304 is 2 GiB, above `c_int::MAX`. Overflow checking panics inside
    // plumbing, and a release build either reports a fully backed buffer as out of memory or lets the
    // wrapped size pass its own bound. The wrapper refuses the geometry up front.
    assert_eq!(
        api.set_image_data(&[0u8; 8], 1, 512, 1, 4_194_304),
        Err(TessSetImageError::DimensionsExceedMemory())
    );

    // For a bitonal image plumbing compares `width` against `bytes_per_line * 8`, so a stride of
    // 268_435_456 bytes, one more than `c_int::MAX / 8`, overflows that product. One bit per pixel
    // fits the stride easily, so the stride is the only reason this is not handed to plumbing.
    assert_eq!(
        api.set_image_data(&[0u8; 1], 1, 1, 0, 268_435_456),
        Err(TessSetImageError::DimensionsExceedMemory())
    );
    // A stride of exactly `c_int::MAX / 8` bits is not refused on that account: the buffer bound is
    // the check that rejects this call, which it would also do for a supported pixel format.
    assert_eq!(
        api.set_image_data(&[0u8; 1], 1, 1, 0, 268_435_455),
        Err(TessSetImageError::DimensionsExceedImageSize())
    );

    // after the rejected calls no image was loaded, so the api is left without pixels to read
    assert_eq!(api.get_image_dimensions(), None);
}

/// Leptonica refuses to create a `Pix` whose row needs `1 << 24` words or more, whatever the total
/// allocation would be, and Tesseract 5.2.0 then copies into the result of that failed creation
/// without checking it. A short image can ask for such a row while its `Pix` stays well under the
/// size the wrapper bounds, so the row bound has to be enforced here too.
#[test]
fn test_set_image_data_words_per_line_bound() {
    use leptess::tesseract::TessSetImageError;

    let mut api = leptess::tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();

    // Every supported format reaches the bound, at a width set by the depth of the `Pix` Leptonica
    // builds rather than by `bytes_per_pixel`: 1 bit for a bitonal image, 8 for grayscale and 32 for
    // both 24 and 32 bit input. Each buffer fully backs `height * bytes_per_line`, so the row bound
    // is the only one of these geometries that the wrapper's other checks would have allowed.
    for (width, bytes_per_pixel, bytes_per_line) in [
        (536_870_912, 0, 67_108_864),
        (67_108_864, 1, 67_108_864),
        (16_777_216, 3, 50_331_648),
        (16_777_216, 4, 67_108_864),
    ] {
        let image_data = vec![0u8; bytes_per_line as usize];
        assert_eq!(
            api.set_image_data(&image_data, width, 1, bytes_per_pixel, bytes_per_line),
            Err(TessSetImageError::DimensionsExceedMemory()),
            "width {width}, {bytes_per_pixel} bytes per pixel"
        );
    }

    // The bound is exclusive: a row of exactly `(1 << 24) - 1` words is one Leptonica does create,
    // so that geometry has to be rejected by the buffer bound instead of reaching the native call.
    assert_eq!(
        api.set_image_data(&[0u8; 1], 16_777_215, 1, 3, 50_331_645),
        Err(TessSetImageError::DimensionsExceedImageSize())
    );

    // nothing was loaded by the rejected calls, and the api is not left pointing at a `Pix` that was
    // never created
    assert_eq!(api.get_image_dimensions(), None);
}
