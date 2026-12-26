use leptess::capi::{TessPageSegMode_PSM_SINGLE_LINE, TessPageSegMode_PSM_SINGLE_WORD};
use leptess::{
    LepTess, Variable,
    leptonica::{self, BoxGeometry},
    tesseract,
};
use regex::Regex;
use std::path::Path;

#[test]
fn test_source_resolution() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    assert_eq!(lt.get_source_y_resolution(), 0);
}

#[test]
fn test_get_text() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();

    let text = lt.get_utf8_text().unwrap();

    let mut lines = text.lines();
    assert_eq!(
        "We hold these truths to be self-evident, that all men",
        lines.nth(14).unwrap()
    );
    assert_eq!(
        "are created equal, that they are endowed by their",
        lines.next().unwrap()
    );
}

#[test]
fn test_get_hocr_text() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    let text = lt.get_hocr_text(0).unwrap();

    assert!(text.contains("<div class='ocr_page'"));
    assert!(text.contains("self-evident,"));
}

#[test]
fn test_get_alto_text() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    let text = lt.get_alto_text(0).unwrap();

    let re = Regex::new(r#"<Page WIDTH="([0-9])+" HEIGHT="([0-9])+" PHYSICAL_IMG_NR="([0-9])+" ID="page_([0-9])+">"#).unwrap();
    assert!(re.is_match(&text));
    assert!(text.contains("CONTENT=\"Declaration\"/>"));
}

#[test]
fn test_get_tsv_text() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    let text = lt.get_tsv_text(0).unwrap();

    let re = Regex::new(r"([-0-9]+\t){11}.*").unwrap();
    assert!(re.is_match(&text));
    assert!(text.contains("Declaration"));
}

#[test]
fn test_get_lstm_box_text() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    let text = lt.get_lstm_box_text(0).unwrap();

    let re = Regex::new(r".?( [0-9]+){5}").unwrap();
    assert!(re.is_match(&text));
}

#[test]
fn test_get_word_str_box_text() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    let text = lt.get_word_str_box_text(0).unwrap();

    assert!(text.contains("WordStr"));
    assert!(text.contains("becomes necessary for one people to"));
    assert!(text.contains("to throw off such Government, and to provide new"));
}

#[test]
fn test_ocr_iterate_word() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();

    let boxes = lt
        .get_component_boxes(leptess::capi::TessPageIteratorLevel_RIL_WORD, true)
        .unwrap();

    if let Some(b) = (&boxes).into_iter().next() {
        lt.set_rectangle_from_box(&b);
        let text = lt.get_utf8_text().unwrap();

        assert_eq!(
            BoxGeometry {
                x: 118,
                y: 5,
                w: 17,
                h: 11
            },
            b.get_geometry()
        );
        assert_eq!("IN\n", text);
    }

    let mut iter = boxes.into_iter();
    let b = iter.nth(5).unwrap();
    lt.set_rectangle_from_box(&b);
    assert_eq!("The unanimous Declaration\n", lt.get_utf8_text().unwrap());

    let b = iter.nth(14).unwrap();
    lt.set_rectangle_from_box(&b);
    assert_eq!("people\n", lt.get_utf8_text().unwrap());
}

#[test]
fn test_low_lvl_get_text() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    api.set_image(&img);

    let text = api.get_utf8_text().unwrap();

    let mut lines = text.lines();
    assert_eq!(
        "We hold these truths to be self-evident, that all men",
        lines.nth(14).unwrap()
    );
    assert_eq!(
        "are created equal, that they are endowed by their",
        lines.next().unwrap()
    );
}

#[test]
fn test_low_lvl_ocr_iterate_word() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    api.set_image(&img);

    let boxes = api
        .get_component_images(leptess::capi::TessPageIteratorLevel_RIL_WORD, true)
        .unwrap();

    if let Some(b) = (&boxes).into_iter().next() {
        api.set_rectangle_from_box(&b);
        let text = api.get_utf8_text().unwrap();

        assert_eq!(
            BoxGeometry {
                x: 118,
                y: 5,
                w: 17,
                h: 11
            },
            b.get_geometry()
        );
        assert_eq!("IN\n", text);
    }

    let mut iter = boxes.into_iter();
    let b = iter.nth(5).unwrap();
    api.set_rectangle_from_box(&b);
    assert_eq!("The unanimous Declaration\n", api.get_utf8_text().unwrap());

    let b = iter.nth(14).unwrap();
    api.set_rectangle_from_box(&b);
    assert_eq!("people\n", api.get_utf8_text().unwrap());
}

#[test]
fn test_low_lvl_invalid_data_path() {
    let re = tesseract::TessApi::new(Some("tests_foo"), "eng");
    assert_eq!(Some(tesseract::TessInitError { code: -1 }), re.err());
}

#[test]
fn test_low_lvl_interior_nul_arguments() {
    // an interior NUL cannot be handed to the C API, so it is reported instead of panicking
    assert_eq!(
        Some(tesseract::TessInitError { code: -1 }),
        tesseract::TessApi::new(Some("./tests/tessdata"), "eng\0").err()
    );
    assert_eq!(
        Some(tesseract::TessInitError { code: -1 }),
        tesseract::TessApi::new(Some("./tests\0/tessdata"), "eng").err()
    );
    assert_eq!(
        Some(tesseract::TessInitError { code: -1 }),
        tesseract::TessApi::new_with_oem(
            Some("./tests\0/tessdata"),
            "eng",
            leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
        )
        .err()
    );
    assert_eq!(
        Some(tesseract::TessInitError { code: -1 }),
        LepTess::new(Some("./tests/tessdata"), "eng\0").err()
    );
}

#[cfg(not(windows))]
#[test]
fn test_low_lvl_read_data_path_from_env() {
    // SAFETY: No other test reads TESSDATA_PREFIX.
    unsafe { std::env::set_var("TESSDATA_PREFIX", "./tests/tessdata") };
    tesseract::TessApi::new(None, "eng").unwrap();
}

#[test]
fn test_set_page_seg_mode_single_word() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();

    let boxes = lt
        .get_component_boxes(leptess::capi::TessPageIteratorLevel_RIL_WORD, true)
        .unwrap();

    if let Some(b) = (&boxes).into_iter().next() {
        // Restrict OCR to a single word and switch to single-word mode.
        lt.set_rectangle_from_box(&b);
        lt.set_page_seg_mode(TessPageSegMode_PSM_SINGLE_WORD);
        let text = lt.get_utf8_text().unwrap();

        assert_eq!(
            BoxGeometry {
                x: 118,
                y: 5,
                w: 17,
                h: 11
            },
            b.get_geometry()
        );
        assert_eq!("IN\n", text);
    }
}

#[test]
fn test_get_page_seg_mode() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();

    lt.set_page_seg_mode(TessPageSegMode_PSM_SINGLE_WORD);
    assert_eq!(lt.get_page_seg_mode(), TessPageSegMode_PSM_SINGLE_WORD);

    lt.set_page_seg_mode(TessPageSegMode_PSM_SINGLE_LINE);
    assert_eq!(lt.get_page_seg_mode(), TessPageSegMode_PSM_SINGLE_LINE);
}

#[test]
fn test_low_lvl_get_page_seg_mode() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    api.set_image(&img);

    api.set_page_seg_mode(TessPageSegMode_PSM_SINGLE_LINE);
    assert_eq!(api.get_page_seg_mode(), TessPageSegMode_PSM_SINGLE_LINE);
}

#[test]
fn test_low_lvl_set_page_seg_mode_single_line() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    api.set_image(&img);

    let boxes = api
        .get_component_images(leptess::capi::TessPageIteratorLevel_RIL_TEXTLINE, true)
        .unwrap();

    if let Some(b) = (&boxes).into_iter().next() {
        // Restrict OCR to a single line and switch to single-line mode.
        api.set_rectangle_from_box(&b);
        api.set_page_seg_mode(TessPageSegMode_PSM_SINGLE_LINE);
        let text = api.get_utf8_text().unwrap();

        assert_eq!(
            BoxGeometry {
                x: 118,
                y: 5,
                w: 205,
                h: 14
            },
            b.get_geometry()
        );
        assert_eq!("IN CONGRESS, JULY 4, 1776\n", text);
    }
}

#[test]
fn test_set_variable() {
    let mut lt = LepTess::new(Some("./tests/tessdata"), "eng").unwrap();
    lt.set_image("./tests/di.png").unwrap();
    lt.set_variable(Variable::TesseditCharBlacklist, "aeiou")
        .unwrap();

    let text = lt.get_utf8_text().unwrap();

    let mut lines = text.lines();
    assert_eq!(
        "W hld ths trths t b slf-vdnt, tht ll mn",
        lines.nth(14).unwrap()
    );
}

#[test]
fn test_low_lvl_set_variable() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    api.set_variable(Variable::TesseditCharBlacklist, "aeiou")
        .unwrap();
    api.set_image(&img);

    let text = api.get_utf8_text().unwrap();

    let mut lines = text.lines();
    assert_eq!(
        "W hld ths trths t b slf-vdnt, tht ll mn",
        lines.nth(14).unwrap()
    );

    // interior NUL values are rejected instead of panicking
    assert_eq!(
        api.set_variable(Variable::TesseditCharBlacklist, "\0"),
        Err(tesseract::TessSetVariableError())
    );
}

#[test]
fn test_low_lvl_all_word_confidences() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    assert_eq!(api.all_word_confidences(), None);

    api.set_image(&img);
    let confidences = api.all_word_confidences().unwrap();
    assert!(!confidences.is_empty());
    assert!(confidences.iter().all(|c| (0..=100).contains(c)));
    assert!((0..=100).contains(&api.mean_text_conf()));

    assert_eq!(api.recognize(), 0);
    assert_eq!(
        api.all_word_confidences().as_deref(),
        Some(confidences.as_slice())
    );
}

#[test]
fn test_low_lvl_new_with_oem() {
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new_with_oem(
        Some("./tests/tessdata"),
        "eng",
        leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
    )
    .unwrap();
    api.set_image(&img);

    let text = api.get_utf8_text().unwrap();
    assert!(text.contains("Declaration"));

    let invalid = tesseract::TessApi::new_with_oem(
        Some("tests_foo"),
        "eng",
        leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
    );
    assert_eq!(Some(tesseract::TessInitError { code: -1 }), invalid.err());
}

#[cfg(feature = "tesseract_5_2")]
#[test]
fn test_low_lvl_new_from_data() {
    let data = std::fs::read("./tests/tessdata/eng.traineddata").unwrap();
    let path = Path::new("./tests/di.png");
    let img = leptonica::pix_read(path).unwrap();

    let mut api = tesseract::TessApi::new_from_data(
        &data,
        "eng",
        leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
    )
    .unwrap();
    api.set_image(&img);

    let text = api.get_utf8_text().unwrap();
    assert!(text.contains("Declaration"));

    // data that is not a valid traineddata file is rejected instead of crashing
    let garbage = tesseract::TessApi::new_from_data(
        b"not a traineddata file",
        "eng",
        leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
    );
    assert_eq!(Some(tesseract::TessInitError { code: -1 }), garbage.err());

    // an interior NUL in the language name is rejected before initialization
    assert_eq!(
        Some(tesseract::TessInitError { code: -1 }),
        tesseract::TessApi::new_from_data(
            &data,
            "eng\0",
            leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
        )
        .err()
    );

    // an empty buffer would reach the native overload that reads it as a file path
    assert_eq!(
        Some(tesseract::TessInitError { code: -1 }),
        tesseract::TessApi::new_from_data(
            &[],
            "eng",
            leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
        )
        .err()
    );
}
