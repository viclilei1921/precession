//! macOS 窗口放大时让页面跟着走。
//!
//! 双击标题栏、点绿色按钮、窗口菜单里的 Zoom，最后都会进 `-[NSWindow zoom:]`。
//! 它用阻塞的 `setFrame:display:animate:` 改尺寸：主线程停在 AppKit 的私有 run loop 里，
//! WebKit 要等动画结束才能把新布局交回来。窗口已经变大，页面还停在旧尺寸，就会看到内容被拉扯或裁切。
//!
//! 窗口的 animator 在普通 run loop 里做同样的尺寸变化，页面每一步都能重新布局。
//! 这里给 tao 的窗口类补上 `setFrame:display:animate:`：带动画的改动交给 animator，时长仍由 AppKit 决定。
//! 全屏和拖边缘缩放仍走原来的路径。

use objc2::ffi;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{ClassType, msg_send, sel};
use objc2_app_kit::{NSAnimationContext, NSWindow, NSWindowStyleMask};
use objc2_foundation::NSRect;
use objc2_quartz_core::{CAMediaTimingFunction, kCAMediaTimingFunctionEaseInEaseOut};

type SetFrame = extern "C-unwind" fn(&NSWindow, Sel, NSRect, Bool, Bool);

/// 给 tao 的 `TaoWindow` 装上动画版尺寸变化。要在主窗口创建之后调用，这时窗口类已经注册。
pub(super) fn install() {
  let Some(class) = AnyClass::get(c"TaoWindow") else {
    log::warn!("找不到 TaoWindow，窗口放大仍用系统动画");
    return;
  };

  if class.superclass() != Some(NSWindow::class()) {
    log::warn!("TaoWindow 不是 NSWindow 子类，窗口放大仍用系统动画");
    return;
  }

  let selector = sel!(setFrame:display:animate:);
  let Some(native) = NSWindow::class().instance_method(selector) else {
    log::warn!("找不到 NSWindow 的 setFrame:display:animate:，窗口放大仍用系统动画");
    return;
  };

  // SAFETY: `set_frame` 的签名与 NSWindow 该方法一致，沿用它的类型编码。给已注册的类加方法是线程安全的。
  let added = unsafe {
    let types = ffi::method_getTypeEncoding(std::ptr::from_ref(native));
    let imp = std::mem::transmute::<SetFrame, Imp>(set_frame);
    ffi::class_addMethod(std::ptr::from_ref(class).cast_mut(), selector, imp, types)
  };

  if !added.as_bool() {
    log::warn!("TaoWindow 已有自己的 setFrame:display:animate:，窗口放大仍用系统动画");
  }
}

/// 带动画的尺寸变化交给 animator。全屏和拖边缘缩放仍由 AppKit 自己推进。
extern "C-unwind" fn set_frame(window: &NSWindow, _: Sel, frame: NSRect, display: Bool, animate: Bool) {
  let full_screen = window.styleMask().contains(NSWindowStyleMask::FullScreen);
  if animate.as_bool() && !full_screen && !window.inLiveResize() {
    animate_to(window, frame, display.as_bool());
    return;
  }

  // SAFETY: NSWindow 用这组参数实现了该方法。
  unsafe {
    let _: () = msg_send![
      super(window, NSWindow::class()),
      setFrame: frame,
      display: display,
      animate: animate
    ];
  }
}

/// 按 AppKit 给出的时长，通过 animator 把窗口移到 `frame`。
fn animate_to(window: &NSWindow, frame: NSRect, display: bool) {
  // SAFETY: 名称是 Core Animation 预置的缓动函数。
  let ease = unsafe { CAMediaTimingFunction::functionWithName(kCAMediaTimingFunctionEaseInEaseOut) };
  // SAFETY: animator 是代理对象，能响应窗口自己的方法。
  let animator: Retained<AnyObject> = unsafe { msg_send![window, animator] };

  NSAnimationContext::beginGrouping();
  let context = NSAnimationContext::currentContext();
  context.setDuration(window.animationResizeTime(frame));
  context.setTimingFunction(Some(&ease));
  // SAFETY: animator 接受与 NSWindow 相同的 setFrame:display:。
  unsafe {
    let _: () = msg_send![&*animator, setFrame: frame, display: display];
  }
  NSAnimationContext::endGrouping();
}
