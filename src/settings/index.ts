import { readSetting, writeSetting } from '../bridge/settings';

/** 界面支持的语言。 */
export const SUPPORTED_LANGUAGES = ['zh-CN', 'en-US'] as const;

/** 界面支持的语言。 */
export type Language = (typeof SUPPORTED_LANGUAGES)[number];

/** 用户语言偏好。`system` 表示跟随系统语言。 */
export type LanguagePreference = Language | 'system';

/** 界面支持的主题。 */
export const THEME_PREFERENCES = ['system', 'light', 'dark'] as const;

/** 主题偏好。`system` 表示跟随系统浅色或深色。 */
export type ThemePreference = (typeof THEME_PREFERENCES)[number];

const KEY_LANGUAGE = 'language';
const KEY_THEME = 'theme';

const systemTheme = window.matchMedia('(prefers-color-scheme: dark)');

let language: LanguagePreference = 'system';
let theme: ThemePreference = 'system';
let opening: Promise<void> | undefined;

/**
 * 在首屏渲染前调用。读一次 `data/settings.json`。
 * 文件没有、某个值不认识，或整份读不出来时用默认值，不挡住启动。
 */
export function setupSettings() {
  opening ??= loadSettings();
  return opening;
}

/** 已保存的语言偏好。还没读过文件时是 `system`。 */
export function getLanguagePreference() {
  return language;
}

/**
 * 把语言偏好原样写入。不切换正在显示的语言。
 * @param next 用户偏好。`system` 会原样保存
 */
export async function writeLanguagePreference(next: LanguagePreference) {
  if (!isLanguagePreference(next)) {
    return;
  }

  await writeSetting(KEY_LANGUAGE, next);
  language = next;
}

/** 当前主题偏好。 */
export function getTheme() {
  return theme;
}

/**
 * 记下主题并立刻反映到页面。
 * @param next 主题偏好
 */
export async function setTheme(next: ThemePreference) {
  if (!isThemePreference(next)) {
    return;
  }

  await writeSetting(KEY_THEME, next);
  theme = next;
  applyTheme();
}

/** 加载设置。 */
async function loadSettings() {
  try {
    const [storedLanguage, storedTheme] = await Promise.all([readSetting(KEY_LANGUAGE), readSetting(KEY_THEME)]);
    language = parseLanguage(storedLanguage);
    theme = parseTheme(storedTheme);
  } catch (error) {
    console.error(error);
  }

  applyTheme();
  systemTheme.addEventListener('change', () => {
    if (theme === 'system') {
      applyTheme();
    }
  });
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
  return value === 'system' || SUPPORTED_LANGUAGES.some((item) => item === value);
}

/** 判断是否为主题偏好。 */
function isThemePreference(value: unknown): value is ThemePreference {
  return THEME_PREFERENCES.some((item) => item === value);
}

/** 深色时给 `<html>` 加上 `dark`。浅色时去掉。`system` 看系统设置。 */
function applyTheme() {
  const dark = theme === 'dark' || (theme === 'system' && systemTheme.matches);
  document.documentElement.classList.toggle('dark', dark);
}
