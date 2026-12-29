#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::all)]

use leptonica_sys::*;

include!(concat!(env!("OUT_DIR"), "/capi_bindings.rs"));
include!(concat!(env!("OUT_DIR"), "/public_types_bindings.rs"));

#[cfg(test)]
mod tests {
    use super::*;
    use leptonica_sys::{pixDestroy, pixRead};
    use std::ffi::CStr;
    use std::ptr;

    #[test]
    fn ocr() {
        unsafe {
            let cube = TessBaseAPICreate();
            TessBaseAPIInit3(cube, ptr::null(), b"eng\0".as_ptr().cast());
            let mut image = pixRead(b"img.png\0".as_ptr().cast());
            TessBaseAPISetImage2(cube, image);
            TessBaseAPIRecognize(cube, ptr::null_mut());
            let text = TessBaseAPIGetUTF8Text(cube);
            assert_eq!(
                CStr::from_ptr(text).to_str(),
                Ok(include_str!("../img.txt").replace("\r\n", "\n").as_str())
            );
            TessDeleteText(text);
            pixDestroy(&mut image);
            TessBaseAPIDelete(cube);
        }
    }

    #[test]
    #[allow(path_statements)]
    fn defined_constants() {
        kMinCredibleResolution;
        kMaxCredibleResolution;
    }
}
