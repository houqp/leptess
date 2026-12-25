//! Low level wrapper for Tesseract C API

use crate::leptonica::BoxGeometry;
use crate::variable::Variable;

use super::leptonica;
use std::os::raw::c_int;
use thiserror;

use std::ffi::{CStr, CString};

pub use capi::kMaxCredibleResolution as MAX_CREDIBLE_RESOLUTION;
pub use capi::kMinCredibleResolution as MIN_CREDIBLE_RESOLUTION;
use capi::{TessPageIteratorLevel, TessPageIteratorLevel_RIL_BLOCK};

pub use capi::TessOcrEngineMode;
pub use capi::TessPageSegMode;

#[derive(thiserror::Error, Debug, PartialEq)]
#[error("TessInitError{{{}}}", .code)]
pub struct TessInitError {
    pub code: i32,
}

#[derive(thiserror::Error, Debug, PartialEq)]
#[error("Tess set_variable returned false")]
pub struct TessSetVariableError();

#[derive(thiserror::Error, Debug, PartialEq)]
pub enum TessSetImageError {
    #[error("Tess set_image image dimensions exceed available memory")]
    DimensionsExceedMemory(),
    #[error("Tess set_image image dimensions exceed the given image data")]
    DimensionsExceedImageSize(),
    #[error("Tess set_image image width exceeds bytes per line")]
    ImageWidthExceedsBytesPerLine(),
}

/// Error `tesseract_plumbing` returns when raw pixel data fails validation.
type SetImageSafetyError = tesseract_plumbing::TessBaseApiSetImageSafetyError;

fn set_image_error(e: SetImageSafetyError) -> TessSetImageError {
    match e {
        SetImageSafetyError::DimensionsExceedMemory() => {
            TessSetImageError::DimensionsExceedMemory()
        }
        SetImageSafetyError::DimensionsExceedImageSize() => {
            TessSetImageError::DimensionsExceedImageSize()
        }
        SetImageSafetyError::ImageWidthExceedsBytesPerLine() => {
            TessSetImageError::ImageWidthExceedsBytesPerLine()
        }
    }
}

#[derive(Debug)]
pub struct TessApi {
    pub raw: tesseract_plumbing::TessBaseApi,
}

impl TessApi {
    pub fn new<'a>(data_path: Option<&'a str>, lang: &'a str) -> Result<TessApi, TessInitError> {
        let data_path_cstr = data_path.map(|dp| CString::new(dp).unwrap());
        let lang = CString::new(lang).unwrap();

        let mut api = TessApi {
            raw: tesseract_plumbing::TessBaseApi::create(),
        };

        match api
            .raw
            .init_2(data_path_cstr.as_deref(), Some(lang.as_ref()))
        {
            Err(tesseract_plumbing::TessBaseApiInitError()) => Err(TessInitError { code: -1 }),
            Ok(()) => Ok(api),
        }
    }

    /// Start Tesseract with an explicit OCR engine mode.
    ///
    /// Use the `TessOcrEngineMode_OEM_*` constants available from [`crate::capi`].
    ///
    /// # Example
    ///
    /// ```no_run
    /// let api = leptess::tesseract::TessApi::new_with_oem(
    ///     Some("./tests/tessdata"),
    ///     "eng",
    ///     leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
    /// )
    /// .unwrap();
    /// ```
    pub fn new_with_oem(
        data_path: Option<&str>,
        lang: &str,
        oem: TessOcrEngineMode,
    ) -> Result<TessApi, TessInitError> {
        let data_path_cstr = data_path.map(|dp| CString::new(dp).unwrap());
        let lang = CString::new(lang).unwrap();

        let mut api = TessApi {
            raw: tesseract_plumbing::TessBaseApi::create(),
        };

        match api
            .raw
            .init_4(data_path_cstr.as_deref(), Some(lang.as_ref()), oem)
        {
            Err(tesseract_plumbing::TessBaseApiInitError()) => Err(TessInitError { code: -1 }),
            Ok(()) => Ok(api),
        }
    }

    /// Start Tesseract from language data that is already in memory, with an explicit OCR engine
    /// mode.
    ///
    /// `data` holds the contents of a `.traineddata` file and `lang` names the language it
    /// provides, so no `tessdata` directory is needed on disk. Use the
    /// `TessOcrEngineMode_OEM_*` constants available from [`crate::capi`].
    ///
    /// Requires the `tesseract_5_2` feature, which is enabled by default.
    ///
    /// # Example
    ///
    /// ```no_run
    /// let data = std::fs::read("./tests/tessdata/eng.traineddata").unwrap();
    /// let api = leptess::tesseract::TessApi::new_from_data(
    ///     &data,
    ///     "eng",
    ///     leptess::capi::TessOcrEngineMode_OEM_LSTM_ONLY,
    /// )
    /// .unwrap();
    /// ```
    #[cfg(feature = "tesseract_5_2")]
    pub fn new_from_data(
        data: &[u8],
        lang: &str,
        oem: TessOcrEngineMode,
    ) -> Result<TessApi, TessInitError> {
        let lang = CString::new(lang).unwrap();

        let mut api = TessApi {
            raw: tesseract_plumbing::TessBaseApi::create(),
        };

        match api.raw.init_1(data, Some(lang.as_ref()), oem) {
            Err(tesseract_plumbing::TessBaseApiInitError()) => Err(TessInitError { code: -1 }),
            Ok(()) => Ok(api),
        }
    }

    /// Provide an image for Tesseract to recognize.
    ///
    /// set_image clears all recognition results, and sets the rectangle to the full image, so it
    /// may be followed immediately by a `[Self::get_utf8_text]`, and it will automatically perform
    /// recognition.
    pub fn set_image(&mut self, img: &leptonica::Pix) {
        self.raw.set_image_2(&img.raw)
    }

    /// Provide an image for Tesseract to recognize from raw, uncompressed pixel data.
    ///
    /// `bytes_per_pixel` is 0 for 1-bit monochrome images, where `bytes_per_line` holds the
    /// padded row size in bytes. For other images the row size is `width * bytes_per_pixel`.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use leptess::tesseract::TessApi;
    ///
    /// // a 2x2 grayscale image
    /// let mut api = TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    /// api.set_image_data(&[0, 0, 0, 0], 2, 2, 1, 2).unwrap();
    /// ```
    pub fn set_image_data(
        &mut self,
        image_data: &[u8],
        width: c_int,
        height: c_int,
        bytes_per_pixel: c_int,
        bytes_per_line: c_int,
    ) -> Result<(), TessSetImageError> {
        self.raw
            .set_image(image_data, width, height, bytes_per_pixel, bytes_per_line)
            .map_err(set_image_error)
    }

    /// Get the dimensions of the currently loaded image, or None if no image is loaded.
    ///
    /// # Example
    /// ```rust
    /// let path = std::path::Path::new("tests/di.png");
    /// let img = leptess::leptonica::pix_read(&path).unwrap();
    ///
    /// let mut tes = leptess::tesseract::TessApi::new(Some("tests/tessdata"), "eng").unwrap();
    /// tes.set_image(&img);
    ///
    /// assert_eq!(tes.get_image_dimensions(), Some((442, 852)));
    /// ```
    pub fn get_image_dimensions(&self) -> Option<(u32, u32)> {
        let pix = self.raw.get_input_image()?;
        Some((pix.get_width() as u32, pix.get_height() as u32))
    }

    pub fn get_source_y_resolution(&self) -> i32 {
        self.raw.get_source_y_resolution()
    }

    /// Override image resolution.
    /// Can be used to suppress "Warning: Invalid resolution 0 dpi." output.
    pub fn set_source_resolution(&mut self, res: i32) {
        self.raw.set_source_resolution(res)
    }

    /// Set the current page segmentation mode.
    ///
    /// Controls how Tesseract segments the image into regions, columns, blocks, lines, etc.
    /// Use the `TessPageSegMode_PSM_*` constants (e.g. `TessPageSegMode_PSM_AUTO`,
    /// `TessPageSegMode_PSM_SINGLE_LINE`) available from [`crate::capi`].
    pub fn set_page_seg_mode(&mut self, mode: TessPageSegMode) {
        self.raw.set_page_seg_mode(mode)
    }

    /// Get the current page segmentation mode.
    pub fn get_page_seg_mode(&self) -> TessPageSegMode {
        self.raw.get_page_seg_mode()
    }

    pub fn recognize(&mut self) -> i32 {
        match self.raw.recognize() {
            Ok(()) => 0,
            Err(tesseract_plumbing::TessBaseApiRecogniseError()) => -1,
        }
    }

    pub fn set_rectangle(&mut self, left: i32, top: i32, width: i32, height: i32) {
        self.raw.set_rectangle(left, top, width, height);
    }

    pub fn set_rectangle_from_box(&mut self, b: &leptonica::Box) {
        let BoxGeometry { x, y, w, h } = b.get_geometry();
        self.set_rectangle(x, y, w, h);
    }

    pub fn get_utf8_text(&mut self) -> Result<String, std::str::Utf8Error> {
        let text = self.raw.get_utf8_text().unwrap();
        let cstr: &CStr = text.as_ref();
        match cstr.to_str() {
            Ok(s) => Ok(s.to_string()),
            Err(e) => Err(e),
        }
    }

    pub fn get_hocr_text(&mut self, page: c_int) -> Result<String, std::str::Utf8Error> {
        let text = self.raw.get_hocr_text(page).unwrap();
        let cstr: &CStr = text.as_ref();
        match cstr.to_str() {
            Ok(s) => Ok(s.to_string()),
            Err(e) => Err(e),
        }
    }

    pub fn get_alto_text(&mut self, page: c_int) -> Result<String, std::str::Utf8Error> {
        let text = self.raw.get_alto_text(page).unwrap();
        let cstr: &CStr = text.as_ref();
        match cstr.to_str() {
            Ok(s) => Ok(s.to_string()),
            Err(e) => Err(e),
        }
    }

    pub fn get_tsv_text(&mut self, page: c_int) -> Result<String, std::str::Utf8Error> {
        let text = self.raw.get_tsv_text(page).unwrap();
        let cstr: &CStr = text.as_ref();
        match cstr.to_str() {
            Ok(s) => Ok(s.to_string()),
            Err(e) => Err(e),
        }
    }

    pub fn get_lstm_box_text(&mut self, page: c_int) -> Result<String, std::str::Utf8Error> {
        let text = self.raw.get_lstm_box_text(page).unwrap();
        let cstr: &CStr = text.as_ref();
        match cstr.to_str() {
            Ok(s) => Ok(s.to_string()),
            Err(e) => Err(e),
        }
    }

    pub fn get_word_str_box_text(&mut self, page: c_int) -> Result<String, std::str::Utf8Error> {
        let text = self.raw.get_word_str_box_text(page).unwrap();
        let cstr: &CStr = text.as_ref();
        match cstr.to_str() {
            Ok(s) => Ok(s.to_string()),
            Err(e) => Err(e),
        }
    }

    pub fn mean_text_conf(&self) -> i32 {
        self.raw.mean_text_conf()
    }

    /// Get the confidence value (0 to 100) of every recognized word, in reading order.
    ///
    /// Recognition runs on demand, so this also works without calling [`Self::recognize`] first.
    /// Returns `None` when Tesseract cannot produce the confidence array, for example when no
    /// image has been set.
    pub fn all_word_confidences(&self) -> Option<Vec<i32>> {
        match self.raw.all_word_confidences() {
            Ok(confs) => Some(confs.as_slice().to_vec()),
            Err(_) => None,
        }
    }

    /// Set the value of an internal Tesseract parameter.
    ///
    /// # Example
    ///
    /// ```no_run
    /// let mut api = leptess::tesseract::TessApi::new(Some("./tests/tessdata"), "eng").unwrap();
    /// api.set_variable(leptess::Variable::TesseditCharBlacklist, "xyz").unwrap();
    /// ```
    pub fn set_variable(
        &mut self,
        name: Variable,
        value: &str,
    ) -> Result<(), TessSetVariableError> {
        let value = CString::new(value).map_err(|_| TessSetVariableError())?;
        self.raw
            .set_variable(name.as_cstr(), &value)
            .map_err(|_| TessSetVariableError())
    }

    pub fn get_regions(&self) -> Option<leptonica::Boxa> {
        self.get_component_images(TessPageIteratorLevel_RIL_BLOCK, false)
    }

    /// Get the given level kind of components (block, textline, word etc.) as a leptonica-style
    /// Boxa, in reading order.If text_only is true, then only text components are returned.
    pub fn get_component_images(
        &self,
        level: TessPageIteratorLevel,
        text_only: bool,
    ) -> Option<leptonica::Boxa> {
        match self
            .raw
            .get_component_images_1(level, if text_only { 1 } else { 0 })
        {
            Ok(boxa) => Some(leptonica::Boxa { raw: boxa }),
            Err(_) => None,
        }
    }
}
