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

    // the 24 and 32 bit formats are accepted
    api.set_image_data(&[0; 12], 2, 2, 3, 6).unwrap();
    assert_eq!(api.get_image_dimensions(), Some((2, 2)));
    api.set_image_data(&[0; 16], 2, 2, 4, 8).unwrap();
    assert_eq!(api.get_image_dimensions(), Some((2, 2)));
}
