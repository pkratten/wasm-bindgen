#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "XRHandTrackingStateInit")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrHandTrackingStateInit` dictionary."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrHandTrackingStateInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrHandTrackingStateInit;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrHandTrackingFrequencyHint")]
    #[doc = "Get the `frequencyHint` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrHandTrackingFrequencyHint`, `XrHandTrackingStateInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "frequencyHint")]
    pub fn get_frequency_hint(
        this: &XrHandTrackingStateInit,
    ) -> Option<XrHandTrackingFrequencyHint>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrHandTrackingFrequencyHint")]
    #[doc = "Change the `frequencyHint` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrHandTrackingFrequencyHint`, `XrHandTrackingStateInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "frequencyHint")]
    pub fn set_frequency_hint(this: &XrHandTrackingStateInit, val: XrHandTrackingFrequencyHint);
}
#[cfg(web_sys_unstable_apis)]
impl XrHandTrackingStateInit {
    #[doc = "Construct a new `XrHandTrackingStateInit`."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrHandTrackingStateInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new() -> Self {
        #[allow(unused_mut)]
        let mut ret: Self = ::wasm_bindgen::JsCast::unchecked_into(::js_sys::Object::new());
        ret
    }
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrHandTrackingFrequencyHint")]
    #[deprecated = "Use `set_frequency_hint()` instead."]
    pub fn frequency_hint(&mut self, val: XrHandTrackingFrequencyHint) -> &mut Self {
        self.set_frequency_hint(val);
        self
    }
}
#[cfg(web_sys_unstable_apis)]
impl Default for XrHandTrackingStateInit {
    fn default() -> Self {
        Self::new()
    }
}
