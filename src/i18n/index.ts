import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import type { Language, LanguagePreference } from '../settings';
import { getLanguagePreference, SUPPORTED_LANGUAGES, writeLanguagePreference } from '../settings';
import enUSCommon from './locales/en-US/common.json';
import enUSDb from './locales/en-US/db.json';
import enUSErrors from './locales/en-US/errors.json';
import zhCNCommon from './locales/zh-CN/common.json';
import zhCNDb from './locales/zh-CN/db.json';
import zhCNErrors from './locales/zh-CN/errors.json';

const DEFAULT_LANGUAGE: Language = 'zh-CN';

/** 命名空间 */
const NAMESPACES = ['common', 'db', 'errors'] as const;

const zhCN = {
  common: zhCNCommon,
  db: zhCNDb,
  errors: zhCNErrors
};

const enUS = {
  common: enUSCommon,
  db: enUSDb,
  errors: enUSErrors
} satisfies typeof zhCN;

const resources = {
  'zh-CN': zhCN,
  'en-US': enUS
};

/** 解析语言偏好。如果偏好是 `system`，则根据系统语言确定语言。 */
function resolveLanguage(next: LanguagePreference): Language {
  if (next === 'system') {
    const tags = navigator.languages.length > 0 ? navigator.languages : [navigator.language];
    for (const tag of tags) {
      const lower = tag.toLowerCase();
      if (lower.startsWith('zh')) {
        return 'zh-CN';
      }
      if (lower.startsWith('en')) {
        return 'en-US';
      }
    }

    return DEFAULT_LANGUAGE;
  }

  if (isLanguage(next)) {
    return next;
  }

  return DEFAULT_LANGUAGE;
}

function isLanguage(value: string): value is Language {
  return SUPPORTED_LANGUAGES.some((language) => language === value);
}

/**
 * 在首屏渲染前调用，且要在 `setupSettings()` 之后。资源打进包里，不发网络请求。
 * 没有保存过偏好时跟随系统；系统语言不受支持时用简体中文。
 */
export function setupI18n() {
  if (i18n.isInitialized) {
    return Promise.resolve();
  }

  const language = resolveLanguage(getLanguagePreference());

  document.documentElement.lang = language;

  return i18n.use(initReactI18next).init({
    resources,
    lng: language,
    fallbackLng: DEFAULT_LANGUAGE,
    supportedLngs: [...SUPPORTED_LANGUAGES],
    defaultNS: 'common',
    ns: [...NAMESPACES],
    interpolation: { escapeValue: false },
    initAsync: false,
    react: { useSuspense: false }
  });
}

/** 记下偏好并切换语言。`system` 会按当前系统语言重新解析。 */
export async function setLanguage(next: LanguagePreference) {
  await writeLanguagePreference(next);
  await i18n.changeLanguage(resolveLanguage(getLanguagePreference()));
}

/** 当前生效语言。还没初始化时按已读到的偏好解析。 */
export function getLanguage(): Language {
  if (isLanguage(i18n.language)) {
    return i18n.language;
  }

  return resolveLanguage(getLanguagePreference());
}

export { getLanguagePreference };

i18n.on('languageChanged', (language) => {
  if (isLanguage(language)) {
    document.documentElement.lang = language;
  }
});

export default i18n;
