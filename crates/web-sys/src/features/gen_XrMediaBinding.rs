#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "::js_sys::Object",
        js_name = "XRMediaBinding",
        typescript_type = "XRMediaBinding"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrMediaBinding` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrMediaBinding;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSession")]
    #[wasm_bindgen(catch, constructor, js_class = "XRMediaBinding")]
    #[doc = "The `new XrMediaBinding(..)` constructor, creating a new instance of `XrMediaBinding`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/XRMediaBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaBinding`, `XrSession`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new(session: &XrSession) -> Result<XrMediaBinding, JsValue>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "HtmlVideoElement", feature = "XrCylinderLayer",))]
    #[wasm_bindgen(method, js_class = "XRMediaBinding", js_name = "createCylinderLayer")]
    #[doc = "The `createCylinderLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/createCylinderLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HtmlVideoElement`, `XrCylinderLayer`, `XrMediaBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cylinder_layer(
        this: &XrMediaBinding,
        video: &HtmlVideoElement,
    ) -> XrCylinderLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "HtmlVideoElement",
        feature = "XrCylinderLayer",
        feature = "XrMediaCylinderLayerInit",
    ))]
    #[wasm_bindgen(method, js_class = "XRMediaBinding", js_name = "createCylinderLayer")]
    #[doc = "The `createCylinderLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/createCylinderLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HtmlVideoElement`, `XrCylinderLayer`, `XrMediaBinding`, `XrMediaCylinderLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cylinder_layer_with_init(
        this: &XrMediaBinding,
        video: &HtmlVideoElement,
        init: &XrMediaCylinderLayerInit,
    ) -> XrCylinderLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "HtmlVideoElement", feature = "XrEquirectLayer",))]
    #[wasm_bindgen(method, js_class = "XRMediaBinding", js_name = "createEquirectLayer")]
    #[doc = "The `createEquirectLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/createEquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HtmlVideoElement`, `XrEquirectLayer`, `XrMediaBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_equirect_layer(
        this: &XrMediaBinding,
        video: &HtmlVideoElement,
    ) -> XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "HtmlVideoElement",
        feature = "XrEquirectLayer",
        feature = "XrMediaEquirectLayerInit",
    ))]
    #[wasm_bindgen(method, js_class = "XRMediaBinding", js_name = "createEquirectLayer")]
    #[doc = "The `createEquirectLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/createEquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HtmlVideoElement`, `XrEquirectLayer`, `XrMediaBinding`, `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_equirect_layer_with_init(
        this: &XrMediaBinding,
        video: &HtmlVideoElement,
        init: &XrMediaEquirectLayerInit,
    ) -> XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "HtmlVideoElement", feature = "XrQuadLayer",))]
    #[wasm_bindgen(method, js_class = "XRMediaBinding", js_name = "createQuadLayer")]
    #[doc = "The `createQuadLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/createQuadLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HtmlVideoElement`, `XrMediaBinding`, `XrQuadLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_quad_layer(this: &XrMediaBinding, video: &HtmlVideoElement) -> XrQuadLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "HtmlVideoElement",
        feature = "XrMediaQuadLayerInit",
        feature = "XrQuadLayer",
    ))]
    #[wasm_bindgen(method, js_class = "XRMediaBinding", js_name = "createQuadLayer")]
    #[doc = "The `createQuadLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRMediaBinding/createQuadLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HtmlVideoElement`, `XrMediaBinding`, `XrMediaQuadLayerInit`, `XrQuadLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_quad_layer_with_init(
        this: &XrMediaBinding,
        video: &HtmlVideoElement,
        init: &XrMediaQuadLayerInit,
    ) -> XrQuadLayer;
}
