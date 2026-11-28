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
        js_name = "XRLayerEvent",
        typescript_type = "XRLayerEvent"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrLayerEvent` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRLayerEvent)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrLayerEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrLayerEvent;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayer")]
    #[wasm_bindgen(method, getter, js_class = "XRLayerEvent", js_name = "layer")]
    #[doc = "Getter for the `layer` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRLayerEvent/layer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrLayer`, `XrLayerEvent`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn layer(this: &XrLayerEvent) -> XrLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerEventInit")]
    #[wasm_bindgen(catch, constructor, js_class = "XRLayerEvent")]
    #[doc = "The `new XrLayerEvent(..)` constructor, creating a new instance of `XrLayerEvent`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRLayerEvent/XRLayerEvent)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrLayerEvent`, `XrLayerEventInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new(type_: &str, event_init_dict: &XrLayerEventInit) -> Result<XrLayerEvent, JsValue>;
}
