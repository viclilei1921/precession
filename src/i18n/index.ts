import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';
import type { Language, LanguagePreference } from '../settings';
import { getLanguagePreference, SUPPORTED_LANGUAGES, writeLanguagePreference } from '../settings';
import enUSCommon from './locales/en-US/common.json';
import enUSErrors from './locales/en-US/errors.json';
import enUSGrowth from './locales/en-US/growth.json';
import enUSHome from './locales/en-US/home.json';
import enUSJournal from './locales/en-US/journal.json';
import enUSLibrary from './locales/en-US/library.json';
import enUSPlan from './locales/en-US/plan.json';
import enUSSession from './locales/en-US/session.json';
import enUSSettings from './locales/en-US/settings.json';
import zhCNCommon from './locales/zh-CN/common.json';
import zhCNErrors from './locales/zh-CN/errors.json';
import zhCNGrowth from './locales/zh-CN/growth.json';
import zhCNHome from './locales/zh-CN/home.json';
import zhCNJournal from './locales/zh-CN/journal.json';
import zhCNLibrary from './locales/zh-CN/library.json';
import zhCNPlan from './locales/zh-CN/plan.json';
import zhCNSession from './locales/zh-CN/session.json';
import zhCNSettings from './locales/zh-CN/settings.json';

const DEFAULT_LANGUAGE: Language = 'zh-CN';

const zhCN = {
  common: zhCNCommon,
  errors: zhCNErrors,
  session: zhCNSession,
  home: zhCNHome,
  plan: zhCNPlan,
  journal: zhCNJournal,
  growth: zhCNGrowth,
  library: zhCNLibrary,
  settings: zhCNSettings
};

const enUS = {
  common: enUSCommon,
  errors: enUSErrors,
  session: enUSSession,
  home: enUSHome,
  plan: enUSPlan,
  journal: enUSJournal,
  growth: enUSGrowth,
  library: enUSLibrary,
  settings: enUSSettings
} satisfies typeof zhCN;

/** 命名空间，取自中文资源对象的键 */
const NAMESPACES = Object.keys(zhCN);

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
    ns: NAMESPACES,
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
