#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "XRMediaEquirectLayerInit")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrMediaEquirectLayerInit` dictionary."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrMediaEquirectLayerInit;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `invertStereo` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "invertStereo")]
    pub fn get_invert_stereo(this: &XrMediaEquirectLayerInit) -> Option<bool>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `invertStereo` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "invertStereo")]
    pub fn set_invert_stereo(this: &XrMediaEquirectLayerInit, val: bool);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerLayout")]
    #[doc = "Get the `layout` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrLayerLayout`, `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "layout")]
    pub fn get_layout(this: &XrMediaEquirectLayerInit) -> Option<XrLayerLayout>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerLayout")]
    #[doc = "Change the `layout` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrLayerLayout`, `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "layout")]
    pub fn set_layout(this: &XrMediaEquirectLayerInit, val: XrLayerLayout);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[doc = "Get the `space` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "space")]
    pub fn get_space(this: &XrMediaEquirectLayerInit) -> XrSpace;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[doc = "Change the `space` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "space")]
    pub fn set_space(this: &XrMediaEquirectLayerInit, val: &XrSpace);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `centralHorizontalAngle` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "centralHorizontalAngle")]
    pub fn get_central_horizontal_angle(this: &XrMediaEquirectLayerInit) -> Option<f32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `centralHorizontalAngle` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "centralHorizontalAngle")]
    pub fn set_central_horizontal_angle(this: &XrMediaEquirectLayerInit, val: f32);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `lowerVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "lowerVerticalAngle")]
    pub fn get_lower_vertical_angle(this: &XrMediaEquirectLayerInit) -> Option<f32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `lowerVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "lowerVerticalAngle")]
    pub fn set_lower_vertical_angle(this: &XrMediaEquirectLayerInit, val: f32);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `radius` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "radius")]
    pub fn get_radius(this: &XrMediaEquirectLayerInit) -> Option<f32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `radius` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "radius")]
    pub fn set_radius(this: &XrMediaEquirectLayerInit, val: f32);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrRigidTransform")]
    #[doc = "Get the `transform` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`, `XrRigidTransform`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "transform")]
    pub fn get_transform(this: &XrMediaEquirectLayerInit) -> Option<XrRigidTransform>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrRigidTransform")]
    #[doc = "Change the `transform` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`, `XrRigidTransform`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "transform")]
    pub fn set_transform(this: &XrMediaEquirectLayerInit, val: Option<&XrRigidTransform>);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `upperVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "upperVerticalAngle")]
    pub fn get_upper_vertical_angle(this: &XrMediaEquirectLayerInit) -> Option<f32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `upperVerticalAngle` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "upperVerticalAngle")]
    pub fn set_upper_vertical_angle(this: &XrMediaEquirectLayerInit, val: f32);
}
#[cfg(web_sys_unstable_apis)]
impl XrMediaEquirectLayerInit {
    #[cfg(feature = "XrSpace")]
    #[doc = "Construct a new `XrMediaEquirectLayerInit`."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrMediaEquirectLayerInit`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new(space: &XrSpace) -> Self {
        #[allow(unused_mut)]
        let mut ret: Self = ::wasm_bindgen::JsCast::unchecked_into(::js_sys::Object::new());
        ret.set_space(space);
        ret
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_invert_stereo()` instead."]
    pub fn invert_stereo(&mut self, val: bool) -> &mut Self {
        self.set_invert_stereo(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerLayout")]
    #[deprecated = "Use `set_layout()` instead."]
    pub fn layout(&mut self, val: XrLayerLayout) -> &mut Self {
        self.set_layout(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[deprecated = "Use `set_space()` instead."]
    pub fn space(&mut self, val: &XrSpace) -> &mut Self {
        self.set_space(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_central_horizontal_angle()` instead."]
    pub fn central_horizontal_angle(&mut self, val: f32) -> &mut Self {
        self.set_central_horizontal_angle(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_lower_vertical_angle()` instead."]
    pub fn lower_vertical_angle(&mut self, val: f32) -> &mut Self {
        self.set_lower_vertical_angle(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_radius()` instead."]
    pub fn radius(&mut self, val: f32) -> &mut Self {
        self.set_radius(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrRigidTransform")]
    #[deprecated = "Use `set_transform()` instead."]
    pub fn transform(&mut self, val: Option<&XrRigidTransform>) -> &mut Self {
        self.set_transform(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_upper_vertical_angle()` instead."]
    pub fn upper_vertical_angle(&mut self, val: f32) -> &mut Self {
        self.set_upper_vertical_angle(val);
        self
    }
}
