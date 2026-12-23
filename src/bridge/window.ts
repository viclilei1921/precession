import { getCurrentWindow } from '@tauri-apps/api/window';

/** 当前窗口。标题栏按钮和主题底色都走这里。 */
function currentWindow() {
  return getCurrentWindow();
}

/** 当前是不是 macOS。用来决定标题栏左侧是否给红绿灯留空。 */
export function isMacOS() {
  return navigator.userAgent.includes('Mac OS');
}

/** 当前是不是 Windows。用来决定是否自绘窗口按钮。 */
export function isWindows() {
  return navigator.userAgent.includes('Windows');
}

/** 最小化当前窗口。 */
export async function minimizeWindow() {
  await currentWindow().minimize();
}

/** 在最大化和还原之间切换。 */
export async function toggleMaximizeWindow() {
  await currentWindow().toggleMaximize();
}

/** 关闭当前窗口。 */
export async function closeWindow() {
  await currentWindow().close();
}

/** 当前窗口是否已最大化。 */
export async function isWindowMaximized() {
  return currentWindow().isMaximized();
}

/**
 * 改窗口底色。macOS 红绿灯一带是透明的，露出来的就是这块颜色。
 * @param color RGBA，通道 0–255
 */
export async function setWindowBackgroundColor(color: [number, number, number, number]) {
  await currentWindow().setBackgroundColor(color);
}

/**
 * 窗口尺寸变化时回调。用来同步最大化按钮的图标。
 * @param listener 尺寸变化后调用
 */
export function onWindowResized(listener: () => void) {
  return currentWindow().onResized(() => {
    listener();
  });
}
