#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "Event",
        extends = "::js_sys::Object",
        js_name = "XRVisibilityMaskChangeEvent",
        typescript_type = "XRVisibilityMaskChangeEvent"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrVisibilityMaskChangeEvent` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrVisibilityMaskChangeEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrVisibilityMaskChangeEvent;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSession")]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRVisibilityMaskChangeEvent",
        js_name = "session"
    )]
    #[doc = "Getter for the `session` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent/session)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrSession`, `XrVisibilityMaskChangeEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn session(this: &XrVisibilityMaskChangeEvent) -> XrSession;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrEye")]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRVisibilityMaskChangeEvent",
        js_name = "eye"
    )]
    #[doc = "Getter for the `eye` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent/eye)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEye`, `XrVisibilityMaskChangeEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn eye(this: &XrVisibilityMaskChangeEvent) -> XrEye;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRVisibilityMaskChangeEvent",
        js_name = "index"
    )]
    #[doc = "Getter for the `index` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent/index)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrVisibilityMaskChangeEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn index(this: &XrVisibilityMaskChangeEvent) -> u32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRVisibilityMaskChangeEvent",
        js_name = "vertices"
    )]
    #[doc = "Getter for the `vertices` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent/vertices)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrVisibilityMaskChangeEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn vertices(this: &XrVisibilityMaskChangeEvent) -> ::alloc::vec::Vec<f32>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRVisibilityMaskChangeEvent",
        js_name = "indices"
    )]
    #[doc = "Getter for the `indices` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent/indices)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrVisibilityMaskChangeEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn indices(this: &XrVisibilityMaskChangeEvent) -> ::alloc::vec::Vec<u32>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrVisibilityMaskChangeEventInit")]
    #[wasm_bindgen(catch, constructor, js_class = "XRVisibilityMaskChangeEvent")]
    #[doc = "The `new XrVisibilityMaskChangeEvent(..)` constructor, creating a new instance of `XrVisibilityMaskChangeEvent`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRVisibilityMaskChangeEvent/XRVisibilityMaskChangeEvent)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrVisibilityMaskChangeEvent`, `XrVisibilityMaskChangeEventInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new(
        type_: &str,
        event_init_dict: &XrVisibilityMaskChangeEventInit,
    ) -> Result<XrVisibilityMaskChangeEvent, JsValue>;
}
