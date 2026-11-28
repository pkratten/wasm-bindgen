#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "::js_sys::Object",
        js_name = "XRWebGLBinding",
        typescript_type = "XRWebGLBinding"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrWebGlBinding` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrWebGlBinding;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLBinding",
        js_name = "nativeProjectionScaleFactor"
    )]
    #[doc = "Getter for the `nativeProjectionScaleFactor` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/nativeProjectionScaleFactor)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn native_projection_scale_factor(this: &XrWebGlBinding) -> f64;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRWebGLBinding",
        js_name = "usesDepthValues"
    )]
    #[doc = "Getter for the `usesDepthValues` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/usesDepthValues)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn uses_depth_values(this: &XrWebGlBinding) -> bool;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "WebGlRenderingContext", feature = "XrSession",))]
    #[wasm_bindgen(catch, constructor, js_class = "XRWebGLBinding")]
    #[doc = "The `new XrWebGlBinding(..)` constructor, creating a new instance of `XrWebGlBinding`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/XRWebGLBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebGlRenderingContext`, `XrSession`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new_with_web_gl_rendering_context(
        session: &XrSession,
        context: &WebGlRenderingContext,
    ) -> Result<XrWebGlBinding, JsValue>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "WebGl2RenderingContext", feature = "XrSession",))]
    #[wasm_bindgen(catch, constructor, js_class = "XRWebGLBinding")]
    #[doc = "The `new XrWebGlBinding(..)` constructor, creating a new instance of `XrWebGlBinding`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/XRWebGLBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `WebGl2RenderingContext`, `XrSession`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new_with_web_gl2_rendering_context(
        session: &XrSession,
        context: &WebGl2RenderingContext,
    ) -> Result<XrWebGlBinding, JsValue>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrCubeLayer")]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createCubeLayer")]
    #[doc = "The `createCubeLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createCubeLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayer`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cube_layer(this: &XrWebGlBinding) -> XrCubeLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrCubeLayer", feature = "XrCubeLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createCubeLayer")]
    #[doc = "The `createCubeLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createCubeLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayer`, `XrCubeLayerInit`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cube_layer_with_init(
        this: &XrWebGlBinding,
        init: &XrCubeLayerInit,
    ) -> XrCubeLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrCylinderLayer")]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createCylinderLayer")]
    #[doc = "The `createCylinderLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createCylinderLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCylinderLayer`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cylinder_layer(this: &XrWebGlBinding) -> XrCylinderLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrCylinderLayer", feature = "XrCylinderLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createCylinderLayer")]
    #[doc = "The `createCylinderLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createCylinderLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCylinderLayer`, `XrCylinderLayerInit`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cylinder_layer_with_init(
        this: &XrWebGlBinding,
        init: &XrCylinderLayerInit,
    ) -> XrCylinderLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrEquirectLayer")]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createEquirectLayer")]
    #[doc = "The `createEquirectLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createEquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_equirect_layer(this: &XrWebGlBinding) -> XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrEquirectLayer", feature = "XrEquirectLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createEquirectLayer")]
    #[doc = "The `createEquirectLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createEquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrEquirectLayerInit`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_equirect_layer_with_init(
        this: &XrWebGlBinding,
        init: &XrEquirectLayerInit,
    ) -> XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrProjectionLayer")]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createProjectionLayer")]
    #[doc = "The `createProjectionLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createProjectionLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrProjectionLayer`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_projection_layer(this: &XrWebGlBinding) -> XrProjectionLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrProjectionLayer", feature = "XrProjectionLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createProjectionLayer")]
    #[doc = "The `createProjectionLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createProjectionLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrProjectionLayer`, `XrProjectionLayerInit`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_projection_layer_with_init(
        this: &XrWebGlBinding,
        init: &XrProjectionLayerInit,
    ) -> XrProjectionLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrQuadLayer")]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createQuadLayer")]
    #[doc = "The `createQuadLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createQuadLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrQuadLayer`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_quad_layer(this: &XrWebGlBinding) -> XrQuadLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrQuadLayer", feature = "XrQuadLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "createQuadLayer")]
    #[doc = "The `createQuadLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/createQuadLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrQuadLayer`, `XrQuadLayerInit`, `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_quad_layer_with_init(
        this: &XrWebGlBinding,
        init: &XrQuadLayerInit,
    ) -> XrQuadLayer;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "foveateBoundTexture")]
    #[doc = "The `foveateBoundTexture()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/foveateBoundTexture)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrWebGlBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn foveate_bound_texture(this: &XrWebGlBinding, target: u32, fixed_foveation: f32);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "XrCompositionLayer",
        feature = "XrFrame",
        feature = "XrWebGlSubImage",
    ))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "getSubImage")]
    #[doc = "The `getSubImage()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/getSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrFrame`, `XrWebGlBinding`, `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_sub_image(
        this: &XrWebGlBinding,
        layer: &XrCompositionLayer,
        frame: &XrFrame,
    ) -> XrWebGlSubImage;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "XrCompositionLayer",
        feature = "XrEye",
        feature = "XrFrame",
        feature = "XrWebGlSubImage",
    ))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "getSubImage")]
    #[doc = "The `getSubImage()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/getSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrEye`, `XrFrame`, `XrWebGlBinding`, `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_sub_image_with_eye(
        this: &XrWebGlBinding,
        layer: &XrCompositionLayer,
        frame: &XrFrame,
        eye: XrEye,
    ) -> XrWebGlSubImage;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "XrProjectionLayer",
        feature = "XrView",
        feature = "XrWebGlSubImage",
    ))]
    #[wasm_bindgen(method, js_class = "XRWebGLBinding", js_name = "getViewSubImage")]
    #[doc = "The `getViewSubImage()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRWebGLBinding/getViewSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrProjectionLayer`, `XrView`, `XrWebGlBinding`, `XrWebGlSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_view_sub_image(
        this: &XrWebGlBinding,
        layer: &XrProjectionLayer,
        view: &XrView,
    ) -> XrWebGlSubImage;
}
