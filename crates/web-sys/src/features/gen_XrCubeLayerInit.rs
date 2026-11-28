#![allow(unused_imports)]
#![allow(clippy::all)]
use super::*;
use wasm_bindgen::prelude::*;
#[cfg(web_sys_unstable_apis)]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "XRCubeLayerInit")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `XrCubeLayerInit` dictionary."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type XrCubeLayerInit;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `clearOnAccess` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "clearOnAccess")]
    pub fn get_clear_on_access(this: &XrCubeLayerInit) -> Option<bool>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `clearOnAccess` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "clearOnAccess")]
    pub fn set_clear_on_access(this: &XrCubeLayerInit, val: bool);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `colorFormat` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "colorFormat")]
    pub fn get_color_format(this: &XrCubeLayerInit) -> Option<u32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `colorFormat` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "colorFormat")]
    pub fn set_color_format(this: &XrCubeLayerInit, val: u32);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `depthFormat` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "depthFormat")]
    pub fn get_depth_format(this: &XrCubeLayerInit) -> Option<u32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `depthFormat` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "depthFormat")]
    pub fn set_depth_format(this: &XrCubeLayerInit, val: Option<u32>);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `isStatic` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "isStatic")]
    pub fn get_is_static(this: &XrCubeLayerInit) -> Option<bool>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `isStatic` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "isStatic")]
    pub fn set_is_static(this: &XrCubeLayerInit, val: bool);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerLayout")]
    #[doc = "Get the `layout` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrLayerLayout`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "layout")]
    pub fn get_layout(this: &XrCubeLayerInit) -> Option<XrLayerLayout>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrLayerLayout")]
    #[doc = "Change the `layout` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrLayerLayout`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "layout")]
    pub fn set_layout(this: &XrCubeLayerInit, val: XrLayerLayout);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `mipLevels` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "mipLevels")]
    pub fn get_mip_levels(this: &XrCubeLayerInit) -> Option<u32>;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `mipLevels` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "mipLevels")]
    pub fn set_mip_levels(this: &XrCubeLayerInit, val: u32);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[doc = "Get the `space` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "space")]
    pub fn get_space(this: &XrCubeLayerInit) -> XrSpace;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrSpace")]
    #[doc = "Change the `space` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "space")]
    pub fn set_space(this: &XrCubeLayerInit, val: &XrSpace);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrTextureType")]
    #[doc = "Get the `textureType` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrTextureType`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "textureType")]
    pub fn get_texture_type(this: &XrCubeLayerInit) -> Option<XrTextureType>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "XrTextureType")]
    #[doc = "Change the `textureType` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrTextureType`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "textureType")]
    pub fn set_texture_type(this: &XrCubeLayerInit, val: XrTextureType);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `viewPixelHeight` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "viewPixelHeight")]
    pub fn get_view_pixel_height(this: &XrCubeLayerInit) -> u32;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `viewPixelHeight` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "viewPixelHeight")]
    pub fn set_view_pixel_height(this: &XrCubeLayerInit, val: u32);
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Get the `viewPixelWidth` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "viewPixelWidth")]
    pub fn get_view_pixel_width(this: &XrCubeLayerInit) -> u32;
    #[cfg(web_sys_unstable_apis)]
    #[doc = "Change the `viewPixelWidth` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "viewPixelWidth")]
    pub fn set_view_pixel_width(this: &XrCubeLayerInit, val: u32);
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "DomPointReadOnly")]
    #[doc = "Get the `orientation` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `DomPointReadOnly`, `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "orientation")]
    pub fn get_orientation(this: &XrCubeLayerInit) -> Option<DomPointReadOnly>;
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "DomPointReadOnly")]
    #[doc = "Change the `orientation` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `DomPointReadOnly`, `XrCubeLayerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "orientation")]
    pub fn set_orientation(this: &XrCubeLayerInit, val: Option<&DomPointReadOnly>);
}
#[cfg(web_sys_unstable_apis)]
impl XrCubeLayerInit {
    #[cfg(feature = "XrSpace")]
    #[doc = "Construct a new `XrCubeLayerInit`."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `XrCubeLayerInit`, `XrSpace`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new(space: &XrSpace, view_pixel_height: u32, view_pixel_width: u32) -> Self {
        #[allow(unused_mut)]
        let mut ret: Self = ::wasm_bindgen::JsCast::unchecked_into(::js_sys::Object::new());
        ret.set_space(space);
        ret.set_view_pixel_height(view_pixel_height);
        ret.set_view_pixel_width(view_pixel_width);
        ret
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_clear_on_access()` instead."]
    pub fn clear_on_access(&mut self, val: bool) -> &mut Self {
        self.set_clear_on_access(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_color_format()` instead."]
    pub fn color_format(&mut self, val: u32) -> &mut Self {
        self.set_color_format(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_depth_format()` instead."]
    pub fn depth_format(&mut self, val: Option<u32>) -> &mut Self {
        self.set_depth_format(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_is_static()` instead."]
    pub fn is_static(&mut self, val: bool) -> &mut Self {
        self.set_is_static(val);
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
    #[deprecated = "Use `set_mip_levels()` instead."]
    pub fn mip_levels(&mut self, val: u32) -> &mut Self {
        self.set_mip_levels(val);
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
    #[cfg(feature = "XrTextureType")]
    #[deprecated = "Use `set_texture_type()` instead."]
    pub fn texture_type(&mut self, val: XrTextureType) -> &mut Self {
        self.set_texture_type(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_view_pixel_height()` instead."]
    pub fn view_pixel_height(&mut self, val: u32) -> &mut Self {
        self.set_view_pixel_height(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[deprecated = "Use `set_view_pixel_width()` instead."]
    pub fn view_pixel_width(&mut self, val: u32) -> &mut Self {
        self.set_view_pixel_width(val);
        self
    }
    #[cfg(web_sys_unstable_apis)]
    #[cfg(feature = "DomPointReadOnly")]
    #[deprecated = "Use `set_orientation()` instead."]
    pub fn orientation(&mut self, val: Option<&DomPointReadOnly>) -> &mut Self {
        self.set_orientation(val);
        self
    }
}
