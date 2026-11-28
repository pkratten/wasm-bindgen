#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "XrLayer",
        extends = "EventTarget",
        extends = "::js_sys::Object",
        js_name = "XRCompositionLayer",
        typescript_type = "XRCompositionLayer"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrCompositionLayer` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrCompositionLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerLayout")]
    #[wasm_bindgen(method, getter, js_class = "XRCompositionLayer", js_name = "layout")]
    #[doc = "Getter for the `layout` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/layout)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrLayerLayout`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn layout(this: &XrCompositionLayer) -> XrLayerLayout;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRCompositionLayer",
        js_name = "blendTextureSourceAlpha"
    )]
    #[doc = "Getter for the `blendTextureSourceAlpha` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/blendTextureSourceAlpha)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn blend_texture_source_alpha(this: &XrCompositionLayer) -> bool;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        setter,
        js_class = "XRCompositionLayer",
        js_name = "blendTextureSourceAlpha"
    )]
    #[doc = "Setter for the `blendTextureSourceAlpha` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/blendTextureSourceAlpha)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_blend_texture_source_alpha(this: &XrCompositionLayer, value: bool);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRCompositionLayer",
        js_name = "forceMonoPresentation"
    )]
    #[doc = "Getter for the `forceMonoPresentation` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/forceMonoPresentation)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn force_mono_presentation(this: &XrCompositionLayer) -> bool;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        setter,
        js_class = "XRCompositionLayer",
        js_name = "forceMonoPresentation"
    )]
    #[doc = "Setter for the `forceMonoPresentation` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/forceMonoPresentation)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_force_mono_presentation(this: &XrCompositionLayer, value: bool);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, getter, js_class = "XRCompositionLayer", js_name = "opacity")]
    #[doc = "Getter for the `opacity` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/opacity)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn opacity(this: &XrCompositionLayer) -> f32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, setter, js_class = "XRCompositionLayer", js_name = "opacity")]
    #[doc = "Setter for the `opacity` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/opacity)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_opacity(this: &XrCompositionLayer, value: f32);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, getter, js_class = "XRCompositionLayer", js_name = "mipLevels")]
    #[doc = "Getter for the `mipLevels` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/mipLevels)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn mip_levels(this: &XrCompositionLayer) -> u32;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerQuality")]
    #[wasm_bindgen(method, getter, js_class = "XRCompositionLayer", js_name = "quality")]
    #[doc = "Getter for the `quality` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/quality)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrLayerQuality`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn quality(this: &XrCompositionLayer) -> XrLayerQuality;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerQuality")]
    #[wasm_bindgen(method, setter, js_class = "XRCompositionLayer", js_name = "quality")]
    #[doc = "Setter for the `quality` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/quality)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrLayerQuality`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_quality(this: &XrCompositionLayer, value: XrLayerQuality);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRCompositionLayer",
        js_name = "needsRedraw"
    )]
    #[doc = "Getter for the `needsRedraw` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/needsRedraw)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn needs_redraw(this: &XrCompositionLayer) -> bool;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, js_class = "XRCompositionLayer")]
    #[doc = "The `destroy()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRCompositionLayer/destroy)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn destroy(this: &XrCompositionLayer);
}
