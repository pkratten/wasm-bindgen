#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(
        extends = "XrCompositionLayer",
        extends = "XrLayer",
        extends = "EventTarget",
        extends = "::js_sys::Object",
        js_name = "XREquirectLayer",
        typescript_type = "XREquirectLayer"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrEquirectLayer` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrEquirectLayer;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[wasm_bindgen(method, getter, js_class = "XREquirectLayer", js_name = "space")]
    #[doc = "Getter for the `space` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/space)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn space(this: &XrEquirectLayer) -> XrSpace;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[wasm_bindgen(method, setter, js_class = "XREquirectLayer", js_name = "space")]
    #[doc = "Setter for the `space` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/space)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_space(this: &XrEquirectLayer, value: &XrSpace);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrRigidTransform")]
    #[wasm_bindgen(method, getter, js_class = "XREquirectLayer", js_name = "transform")]
    #[doc = "Getter for the `transform` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/transform)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrRigidTransform`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn transform(this: &XrEquirectLayer) -> XrRigidTransform;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrRigidTransform")]
    #[wasm_bindgen(method, setter, js_class = "XREquirectLayer", js_name = "transform")]
    #[doc = "Setter for the `transform` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/transform)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`, `XrRigidTransform`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_transform(this: &XrEquirectLayer, value: &XrRigidTransform);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, getter, js_class = "XREquirectLayer", js_name = "radius")]
    #[doc = "Getter for the `radius` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/radius)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn radius(this: &XrEquirectLayer) -> f32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, setter, js_class = "XREquirectLayer", js_name = "radius")]
    #[doc = "Setter for the `radius` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/radius)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_radius(this: &XrEquirectLayer, value: f32);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XREquirectLayer",
        js_name = "centralHorizontalAngle"
    )]
    #[doc = "Getter for the `centralHorizontalAngle` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/centralHorizontalAngle)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn central_horizontal_angle(this: &XrEquirectLayer) -> f32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        setter,
        js_class = "XREquirectLayer",
        js_name = "centralHorizontalAngle"
    )]
    #[doc = "Setter for the `centralHorizontalAngle` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/centralHorizontalAngle)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_central_horizontal_angle(this: &XrEquirectLayer, value: f32);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XREquirectLayer",
        js_name = "upperVerticalAngle"
    )]
    #[doc = "Getter for the `upperVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/upperVerticalAngle)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn upper_vertical_angle(this: &XrEquirectLayer) -> f32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        setter,
        js_class = "XREquirectLayer",
        js_name = "upperVerticalAngle"
    )]
    #[doc = "Setter for the `upperVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/upperVerticalAngle)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_upper_vertical_angle(this: &XrEquirectLayer, value: f32);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        getter,
        js_class = "XREquirectLayer",
        js_name = "lowerVerticalAngle"
    )]
    #[doc = "Getter for the `lowerVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/lowerVerticalAngle)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn lower_vertical_angle(this: &XrEquirectLayer) -> f32;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(
        method,
        setter,
        js_class = "XREquirectLayer",
        js_name = "lowerVerticalAngle"
    )]
    #[doc = "Setter for the `lowerVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/lowerVerticalAngle)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_lower_vertical_angle(this: &XrEquirectLayer, value: f32);
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, getter, js_class = "XREquirectLayer", js_name = "onredraw")]
    #[doc = "Getter for the `onredraw` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/onredraw)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn onredraw(this: &XrEquirectLayer) -> Option<::js_sys::Function>;
    #[cfg(web_sys_unstable_apis)]
    #[wasm_bindgen(method, setter, js_class = "XREquirectLayer", js_name = "onredraw")]
    #[doc = "Setter for the `onredraw` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/XREquirectLayer/onredraw)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrEquirectLayer`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_onredraw(this: &XrEquirectLayer, value: Option<&::js_sys::Function>);
}
