/* -*- Mode: IDL; tab-width: 2; indent-tabs-mode: nil; c-basic-offset: 2 -*- */
/*
 * WebXR Gamepads Module
 * W3C Working Draft, 7 July 2025
 * The origin of this IDL file is:
 * https://www.w3.org/TR/2025/WD-webxr-gamepads-module-1-20250707/
 */

partial interface XRInputSource {
  [SameObject] readonly attribute Gamepad? gamepad;
};
