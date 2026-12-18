import type common from './locales/zh-CN/common.json';
import type db from './locales/zh-CN/db.json';
import type errors from './locales/zh-CN/errors.json';

declare module 'i18next' {
  interface CustomTypeOptions {
    defaultNS: 'common';
    resources: {
      common: typeof common;
      db: typeof db;
      errors: typeof errors;
    };
  }
}
