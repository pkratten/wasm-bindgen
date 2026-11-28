#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "::js_sys::Object",
        js_name = "XRSubImage",
        typescript_type = "XRSubImage"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrSubImage` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrSubImage;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrViewport")]
    #[wasm_bindgen(method, getter, js_class = "XRSubImage", js_name = "viewport")]
    #[doc = "Getter for the `viewport` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRSubImage/viewport)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrSubImage`, `XrViewport`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn viewport(this: &XrSubImage) -> XrViewport;
}
