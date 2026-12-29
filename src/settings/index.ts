import { useSyncExternalStore } from 'react';
import { logError } from '../bridge/log';
import type { Setting } from '../bridge/setting';
import { loadSettings as loadSettingRows, saveSetting } from '../bridge/setting';
import { setWindowBackgroundColor } from '../bridge/window';

/** 浅色窗口底，对应 `--background` / `#F6F9FC`。 */
const LIGHT_WINDOW_BACKGROUND: [number, number, number, number] = [246, 249, 252, 255];
/** 深色窗口底，对应深色 `--background` / `#0A2540`。 */
const DARK_WINDOW_BACKGROUND: [number, number, number, number] = [10, 37, 64, 255];

/** 界面支持的语言。 */
export const SUPPORTED_LANGUAGES = ['zh-CN', 'en-US'] as const;

/** 界面支持的语言。 */
export type Language = (typeof SUPPORTED_LANGUAGES)[number];

/** 用户语言偏好。`system` 表示跟随系统语言。 */
export type LanguagePreference = Language | 'system';

/** 用户可选的语言偏好，含 `system`。 */
export const LANGUAGE_PREFERENCES = ['system', ...SUPPORTED_LANGUAGES] as const;

/** 界面支持的主题。 */
export const THEME_PREFERENCES = ['system', 'light', 'dark'] as const;

/** 主题偏好。`system` 表示跟随系统浅色或深色。 */
export type ThemePreference = (typeof THEME_PREFERENCES)[number];

/** 当前全部偏好。每次变化都换成新对象，供 `useSyncExternalStore` 比较。 */
export type Settings = {
  language: LanguagePreference;
  theme: ThemePreference;
};

/** 语言偏好 */
const KEY_LANGUAGE = 'language';
/** 主题偏好 */
const KEY_THEME = 'theme';

/** 系统主题 */
const systemTheme = window.matchMedia('(prefers-color-scheme: dark)');
/** 监听器 */
const listeners = new Set<() => void>();
/** 设置 */
let settings: Settings = { language: 'system', theme: 'system' };
/** 打开设置文件 */
let opening: Promise<void> | undefined;

/**
 * 在首屏渲染前调用。从明文库读一次语言和主题。
 * 库里没有、某个值不认识，或整份读不出来时用默认值，不挡住启动。
 */
export function setupSettings() {
  opening ??= loadSettings();
  return opening;
}

/** 订阅偏好变化。返回取消订阅的函数。 */
export function subscribeSettings(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** 当前全部偏好。 */
export function getSettings() {
  return settings;
}

/** 在组件里读偏好，变化时重新渲染。 */
export function useSettings() {
  return useSyncExternalStore(subscribeSettings, getSettings);
}

/** 已保存的语言偏好。还没读过文件时是 `system`。 */
export function getLanguagePreference() {
  return settings.language;
}

/**
 * 把语言偏好原样写入。不切换正在显示的语言。
 * @param next 用户偏好。`system` 会原样保存
 */
export async function writeLanguagePreference(next: LanguagePreference) {
  if (!isLanguagePreference(next)) {
    return;
  }

  await saveSetting(KEY_LANGUAGE, next);
  update({ language: next });
}

/** 当前主题偏好。 */
export function getTheme() {
  return settings.theme;
}

/**
 * 记下主题并立刻反映到页面。
 * @param next 主题偏好
 */
export async function setTheme(next: ThemePreference) {
  if (!isThemePreference(next)) {
    return;
  }

  await saveSetting(KEY_THEME, next);
  update({ theme: next });
  applyTheme();
}

/** 加载设置。 */
async function loadSettings() {
  try {
    const rows = await loadSettingRows([KEY_LANGUAGE, KEY_THEME]);
    update({
      language: parseLanguage(settingValue(rows, KEY_LANGUAGE)),
      theme: parseTheme(settingValue(rows, KEY_THEME))
    });
  } catch (caught) {
    logError(caught);
  }

  applyTheme();
  systemTheme.addEventListener('change', () => {
    if (settings.theme === 'system') {
      applyTheme();
    }
  });
}

function update(patch: Partial<Settings>) {
  settings = { ...settings, ...patch };
  for (const listener of listeners) {
    listener();
  }
}

/** 从读取结果里取出一个键。没有该键时返回 `undefined`。 */
function settingValue(rows: Setting[], key: string) {
  return rows.find((row) => row.key === key)?.value;
}

/** 解析语言偏好。 */
function parseLanguage(value: unknown): LanguagePreference {
  return isLanguagePreference(value) ? value : 'system';
}

/** 解析主题偏好。 */
function parseTheme(value: unknown): ThemePreference {
  return isThemePreference(value) ? value : 'system';
}

/** 判断是否为语言偏好。 */
function isLanguagePreference(value: unknown): value is LanguagePreference {
  return LANGUAGE_PREFERENCES.some((item) => item === value);
}

/** 判断是否为主题偏好。 */
function isThemePreference(value: unknown): value is ThemePreference {
  return THEME_PREFERENCES.some((item) => item === value);
}

/** 深色时给 `<html>` 加上 `dark`。浅色时去掉。`system` 看系统设置。窗口底色一起改，避免标题栏一带露色。 */
function applyTheme() {
  const dark = settings.theme === 'dark' || (settings.theme === 'system' && systemTheme.matches);
  document.documentElement.classList.toggle('dark', dark);
  void setWindowBackgroundColor(dark ? DARK_WINDOW_BACKGROUND : LIGHT_WINDOW_BACKGROUND).catch((caught: unknown) => {
    logError(caught, 'window');
  });
}
