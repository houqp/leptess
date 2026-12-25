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
    #[error("Tess set_image width, height and bytes per line must be positive")]
    InvalidDimensions(),
    #[error("Tess set_image unsupported bytes per pixel {0}, expected 0, 1, 3 or 4")]
    UnsupportedPixelFormat(c_int),
}

/// Error `tesseract_plumbing` returns when raw pixel data fails validation.
type SetImageSafetyError = tesseract_plumbing::TessBaseApiSetImageSafetyError;

/// Converts an argument into the C string the Tesseract C API requires.
///
/// An interior NUL cannot be represented as a C string, so it is rejected before any
/// initialization is attempted, reported as the same initialization error a failed init returns.
fn cstr_arg(s: &str) -> Result<CString, TessInitError> {
    CString::new(s).map_err(|_| TessInitError { code: -1 })
}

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
        let data_path_cstr = data_path.map(cstr_arg).transpose()?;
        let lang = cstr_arg(lang)?;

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
        let data_path_cstr = data_path.map(cstr_arg).transpose()?;
        let lang = cstr_arg(lang)?;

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
    /// # Errors
    ///
    /// [`TessInitError`] is returned when `data` is empty, when it is too large for the C API to
    /// address, or when Tesseract rejects it.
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
        let lang = cstr_arg(lang)?;

        // The C API takes the length as a c_int, which plumbing obtains by casting, and Tesseract
        // reads `data` as a file path whenever that length is zero. Both cases would make it read
        // memory that this slice does not provide.
        if data.is_empty() || data.len() > c_int::MAX as usize {
            return Err(TessInitError { code: -1 });
        }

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
    /// `bytes_per_pixel` selects the pixel format, and only these values are supported:
    ///
    /// | `bytes_per_pixel` | format |
    /// | --- | --- |
    /// | 0 | 1-bit monochrome, `bytes_per_line` holds the padded row size in bytes |
    /// | 1 | grayscale, 8 bits per pixel |
    /// | 3 | 24 bits per pixel |
    /// | 4 | 32 bits per pixel |
    ///
    /// For other images the row size is `width * bytes_per_pixel`.
    ///
    /// # Errors
    ///
    /// [`TessSetImageError::InvalidDimensions`] is returned when `width`, `height` or
    /// `bytes_per_line` is not positive. [`TessSetImageError::UnsupportedPixelFormat`] is returned
    /// for a `bytes_per_pixel` outside the table above. Neither case can describe an image that
    /// Tesseract is able to read, and the native code would leave the api without pixels while
    /// reporting success.
    ///
    /// The buffer and row bounds are checked here before calling into plumbing, using arithmetic
    /// that cannot overflow. [`TessSetImageError::DimensionsExceedMemory`] is returned when
    /// `height * bytes_per_line`, or the padded row size of a bitonal image, cannot be represented as
    /// the `c_int` plumbing multiplies, when the `Pix` Leptonica allocates for the geometry cannot be
    /// represented either, or needs a row of `1 << 24` words or more, which is the row length
    /// Leptonica refuses to create for any depth, [`TessSetImageError::DimensionsExceedImageSize`]
    /// when the buffer size is larger than `image_data`, and
    /// [`TessSetImageError::ImageWidthExceedsBytesPerLine`] when `width` pixels do not fit in
    /// `bytes_per_line`.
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
        // Negative dimensions can satisfy the arithmetic that plumbing uses to size the buffer
        // (for example height * bytes_per_line and width * bytes_per_pixel both go negative), while
        // the native call cannot build an image from them and still reports success.
        if width <= 0 || height <= 0 || bytes_per_line <= 0 {
            return Err(TessSetImageError::InvalidDimensions());
        }

        // The native copy understands 1, 8, 24 and 32 bit pixels only, and for any other value it
        // reports an error without copying pixels, leaving the api with no image to recognize.
        if !matches!(bytes_per_pixel, 0 | 1 | 3 | 4) {
            return Err(TessSetImageError::UnsupportedPixelFormat(bytes_per_pixel));
        }

        // Plumbing compares `width` against `bytes_per_line * 8` for a bitonal image, and that
        // stride in bits is a `c_int` product which overflows once `bytes_per_line` holds more than
        // `c_int::MAX` bits: it panics in an overflow-checked build and wraps otherwise. The `usize`
        // row check further down cannot rule that stride out, so reject it here instead.
        if bytes_per_pixel == 0 && bytes_per_line > c_int::MAX / 8 {
            return Err(TessSetImageError::DimensionsExceedMemory());
        }

        // Plumbing sizes the buffer and the row by multiplying `c_int` values, where a large
        // geometry can wrap to a small positive value and pass its checks, letting Tesseract read
        // `height * bytes_per_line` bytes from a slice that is much shorter. Recompute both bounds
        // in `usize`, which holds any positive `c_int`, so the products cannot wrap.
        let wide_width = width as usize;
        let wide_height = height as usize;
        let wide_line = bytes_per_line as usize;

        // The native call reads exactly `height * bytes_per_line` bytes from `image_data`.
        let buffer_size = wide_height
            .checked_mul(wide_line)
            .ok_or(TessSetImageError::DimensionsExceedMemory())?;

        // Plumbing recomputes this size as a `c_int` product, so a size above `c_int::MAX` can only
        // overflow there: it panics in an overflow-checked build, and once it wraps it either rejects
        // a fully backed buffer or passes plumbing's own bound. A size that does fit is computed
        // exactly, since both factors are positive.
        if buffer_size > c_int::MAX as usize {
            return Err(TessSetImageError::DimensionsExceedMemory());
        }
        if buffer_size > image_data.len() {
            return Err(TessSetImageError::DimensionsExceedImageSize());
        }

        // A row must hold `width` pixels: one bit each for `bytes_per_pixel == 0`, otherwise
        // `bytes_per_pixel` bytes each. If the pixels run past `bytes_per_line`, the native call
        // reads the next row's bytes and, for the last row, past the end of the buffer.
        let row_bytes = match bytes_per_pixel {
            0 => wide_width.div_ceil(8),
            bytes_per_pixel => wide_width
                .checked_mul(bytes_per_pixel as usize)
                .ok_or(TessSetImageError::ImageWidthExceedsBytesPerLine())?,
        };
        if row_bytes > wide_line {
            return Err(TessSetImageError::ImageWidthExceedsBytesPerLine());
        }

        // The native call copies the pixels into a Leptonica `Pix` whose bit depth differs from
        // `bytes_per_pixel`: 1, 8, 32 and 32 bits for `bytes_per_pixel` of 0, 1, 3 and 4. Leptonica
        // derives its words per line from `width * depth` in a 32 bit int, then sizes the whole
        // image from that, so a geometry that passes the buffer and row checks above can still make
        // its own allocation arithmetic overflow or ask for a `Pix` larger than the ceiling plumbing
        // can describe. Recompute the allocation Leptonica will attempt in `usize` and reject it here
        // instead of letting the void native call leave the api without an image while returning a
        // success it never earned. A 24 bit image needs a 32 bit `Pix`, so that allocation can exceed
        // the input buffer by a third and clear the buffer bound while being unrepresentable there.
        let depth_bits: usize = match bytes_per_pixel {
            0 => 1,
            1 => 8,
            _ => 32,
        };
        // `width * depth` feeds Leptonica's `l_int32` words-per-line computation; above `c_int::MAX`
        // that product overflows and corrupts the line length it allocates from. As a positive `c_int`
        // product, `checked_mul` already fails on overflow, so `line_bits` is in range when it returns.
        let line_bits = width
            .checked_mul(depth_bits as c_int)
            .ok_or(TessSetImageError::DimensionsExceedMemory())?;
        // Words per line (rounded up from `line_bits`) times the height, in bytes, is the `Pix`
        // buffer Leptonica allocates; keep it within the same `c_int` ceiling the buffer bound uses.
        let words_per_line = (line_bits as usize).div_ceil(32);
        // Leptonica also caps a single row at 2^24 words, independently of the total size it can
        // allocate, so a one line image needing 2^24 words asks for a 64 MiB `Pix` that clears the
        // ceiling above and still gets nothing created. Tesseract does not check the copy target it
        // is handed for a 24 or 32 bit image, so that null reaches its copy loop and crashes. Refuse
        // the geometry here, for every depth, so the api keeps the error instead.
        if words_per_line >= (1 << 24) {
            return Err(TessSetImageError::DimensionsExceedMemory());
        }
        let pix_size = words_per_line
            .checked_mul(height as usize)
            .and_then(|words| words.checked_mul(4))
            .ok_or(TessSetImageError::DimensionsExceedMemory())?;
        if pix_size > c_int::MAX as usize {
            return Err(TessSetImageError::DimensionsExceedMemory());
        }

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
