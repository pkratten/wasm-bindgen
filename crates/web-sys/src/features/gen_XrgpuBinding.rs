#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "::js_sys::Object",
        js_name = "XRGPUBinding",
        typescript_type = "XRGPUBinding"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrgpuBinding` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrgpuBinding;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XRGPUBinding",
        js_name = "nativeProjectionScaleFactor"
    )]
    #[doc = "Getter for the `nativeProjectionScaleFactor` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/nativeProjectionScaleFactor)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn native_projection_scale_factor(this: &XrgpuBinding) -> f64;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, getter, js_class = "XRGPUBinding", js_name = "usesDepthValues")]
    #[doc = "Getter for the `usesDepthValues` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/usesDepthValues)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn uses_depth_values(this: &XrgpuBinding) -> bool;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "GpuDevice", feature = "XrSession",))]
    #[wasm_bindgen(catch, constructor, js_class = "XRGPUBinding")]
    #[doc = "The `new XrgpuBinding(..)` constructor, creating a new instance of `XrgpuBinding`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/XRGPUBinding)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `GpuDevice`, `XrSession`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new(session: &XrSession, device: &GpuDevice) -> Result<XrgpuBinding, JsValue>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrCubeLayer")]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createCubeLayer")]
    #[doc = "The `createCubeLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createCubeLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayer`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cube_layer(this: &XrgpuBinding) -> XrCubeLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrCubeLayer", feature = "XrgpuCubeLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createCubeLayer")]
    #[doc = "The `createCubeLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createCubeLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayer`, `XrgpuBinding`, `XrgpuCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cube_layer_with_init(
        this: &XrgpuBinding,
        init: &XrgpuCubeLayerInit,
    ) -> XrCubeLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrCylinderLayer")]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createCylinderLayer")]
    #[doc = "The `createCylinderLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createCylinderLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCylinderLayer`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cylinder_layer(this: &XrgpuBinding) -> XrCylinderLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrCylinderLayer", feature = "XrgpuCylinderLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createCylinderLayer")]
    #[doc = "The `createCylinderLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createCylinderLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCylinderLayer`, `XrgpuBinding`, `XrgpuCylinderLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_cylinder_layer_with_init(
        this: &XrgpuBinding,
        init: &XrgpuCylinderLayerInit,
    ) -> XrCylinderLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrEquirectLayer")]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createEquirectLayer")]
    #[doc = "The `createEquirectLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createEquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_equirect_layer(this: &XrgpuBinding) -> XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrEquirectLayer", feature = "XrgpuEquirectLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createEquirectLayer")]
    #[doc = "The `createEquirectLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createEquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrgpuBinding`, `XrgpuEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_equirect_layer_with_init(
        this: &XrgpuBinding,
        init: &XrgpuEquirectLayerInit,
    ) -> XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrProjectionLayer")]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createProjectionLayer")]
    #[doc = "The `createProjectionLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createProjectionLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrProjectionLayer`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_projection_layer(this: &XrgpuBinding) -> XrProjectionLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrProjectionLayer", feature = "XrgpuProjectionLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createProjectionLayer")]
    #[doc = "The `createProjectionLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createProjectionLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrProjectionLayer`, `XrgpuBinding`, `XrgpuProjectionLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_projection_layer_with_init(
        this: &XrgpuBinding,
        init: &XrgpuProjectionLayerInit,
    ) -> XrProjectionLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrQuadLayer")]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createQuadLayer")]
    #[doc = "The `createQuadLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createQuadLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrQuadLayer`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_quad_layer(this: &XrgpuBinding) -> XrQuadLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(feature = "XrQuadLayer", feature = "XrgpuQuadLayerInit",))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "createQuadLayer")]
    #[doc = "The `createQuadLayer()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/createQuadLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrQuadLayer`, `XrgpuBinding`, `XrgpuQuadLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn create_quad_layer_with_init(
        this: &XrgpuBinding,
        init: &XrgpuQuadLayerInit,
    ) -> XrQuadLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "GpuTextureFormat")]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "getPreferredColorFormat")]
    #[doc = "The `getPreferredColorFormat()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/getPreferredColorFormat)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `GpuTextureFormat`, `XrgpuBinding`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_preferred_color_format(this: &XrgpuBinding) -> GpuTextureFormat;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "XrCompositionLayer",
        feature = "XrFrame",
        feature = "XrgpuSubImage",
    ))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "getSubImage")]
    #[doc = "The `getSubImage()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/getSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrFrame`, `XrgpuBinding`, `XrgpuSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_sub_image(
        this: &XrgpuBinding,
        layer: &XrCompositionLayer,
        frame: &XrFrame,
    ) -> XrgpuSubImage;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "XrCompositionLayer",
        feature = "XrEye",
        feature = "XrFrame",
        feature = "XrgpuSubImage",
    ))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "getSubImage")]
    #[doc = "The `getSubImage()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/getSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCompositionLayer`, `XrEye`, `XrFrame`, `XrgpuBinding`, `XrgpuSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_sub_image_with_eye(
        this: &XrgpuBinding,
        layer: &XrCompositionLayer,
        frame: &XrFrame,
        eye: XrEye,
    ) -> XrgpuSubImage;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(all(
        feature = "XrProjectionLayer",
        feature = "XrView",
        feature = "XrgpuSubImage",
    ))]
    #[wasm_bindgen(method, js_class = "XRGPUBinding", js_name = "getViewSubImage")]
    #[doc = "The `getViewSubImage()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XRGPUBinding/getViewSubImage)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrProjectionLayer`, `XrView`, `XrgpuBinding`, `XrgpuSubImage`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn get_view_sub_image(
        this: &XrgpuBinding,
        layer: &XrProjectionLayer,
        view: &XrView,
    ) -> XrgpuSubImage;
}
