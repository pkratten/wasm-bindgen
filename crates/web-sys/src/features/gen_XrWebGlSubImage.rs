#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "XrSubImage",
        extends = "::js_sys::Object",
        js_name = "XRWebGLSubImage",
        typescript_type = "XRWebGLSubImage"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrWebGlSubImage` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrWebGlSubImage;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "WebGlTexture")]
    #[wasm_bindgen(method, getter, js_class = "XRWebGLSubImage", js_name = "colorTexture")]
    #[doc = "Getter for the `colorTexture` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/colorTexture)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebGlTexture`, `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn color_texture(this: &XrWebGlSubImage) -> WebGlTexture;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "WebGlTexture")]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLSubImage",
        js_name = "depthStencilTexture"
    )]
    #[doc = "Getter for the `depthStencilTexture` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/depthStencilTexture)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebGlTexture`, `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn depth_stencil_texture(this: &XrWebGlSubImage) -> Option<WebGlTexture>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "WebGlTexture")]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLSubImage",
        js_name = "motionVectorTexture"
    )]
    #[doc = "Getter for the `motionVectorTexture` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/motionVectorTexture)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebGlTexture`, `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn motion_vector_texture(this: &XrWebGlSubImage) -> Option<WebGlTexture>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, getter, js_class = "XRWebGLSubImage", js_name = "imageIndex")]
    #[doc = "Getter for the `imageIndex` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/imageIndex)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn image_index(this: &XrWebGlSubImage) -> Option<u32>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLSubImage",
        js_name = "colorTextureWidth"
    )]
    #[doc = "Getter for the `colorTextureWidth` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/colorTextureWidth)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn color_texture_width(this: &XrWebGlSubImage) -> u32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLSubImage",
        js_name = "colorTextureHeight"
    )]
    #[doc = "Getter for the `colorTextureHeight` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/colorTextureHeight)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn color_texture_height(this: &XrWebGlSubImage) -> u32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLSubImage",
        js_name = "depthStencilTextureWidth"
    )]
    #[doc = "Getter for the `depthStencilTextureWidth` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/depthStencilTextureWidth)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn depth_stencil_texture_width(this: &XrWebGlSubImage) -> Option<u32>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLSubImage",
        js_name = "depthStencilTextureHeight"
    )]
    #[doc = "Getter for the `depthStencilTextureHeight` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLSubImage/depthStencilTextureHeight)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn depth_stencil_texture_height(this: &XrWebGlSubImage) -> Option<u32>;
}
