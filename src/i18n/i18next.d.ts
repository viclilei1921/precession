import type common from './locales/zh-CN/common.json';
import type errors from './locales/zh-CN/errors.json';
import type growth from './locales/zh-CN/growth.json';
import type home from './locales/zh-CN/home.json';
import type journal from './locales/zh-CN/journal.json';
import type library from './locales/zh-CN/library.json';
import type plan from './locales/zh-CN/plan.json';
import type session from './locales/zh-CN/session.json';
import type settings from './locales/zh-CN/settings.json';

declare module 'i18next' {
  interface CustomTypeOptions {
    defaultNS: 'common';
    resources: {
      common: typeof common;
      errors: typeof errors;
      session: typeof session;
      home: typeof home;
      plan: typeof plan;
      journal: typeof journal;
      growth: typeof growth;
      library: typeof library;
      settings: typeof settings;
    };
  }
}
