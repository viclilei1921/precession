import { invoke } from '@tauri-apps/api/core';
import i18n from '../i18n';
import { logError } from './log';

/**
 * 数据库状态
 * - exists: 数据库是否存在
 * - unlocked: 数据库是否解锁
 */
export type DbStatus = {
  /** 数据库是否存在 */
  exists: boolean;
  /** 数据库是否解锁 */
  unlocked: boolean;
};

/**
 * 获取数据库状态
 * @returns 数据库状态
 */
export async function InvokeDbStatus() {
  return await invoke<DbStatus>('db_status');
}

/**
 * 创建数据库
 * @param password 密码
 * @param passwordConfirm 密码确认
 * @returns
 */
export async function InvokeDbCreate(password: string, passwordConfirm: string) {
  return await invoke<void>('db_create', { password, passwordConfirm });
}

/**
 * 解锁数据库
 * @param password 密码
 * @returns
 */
export async function InvokeDbUnlock(password: string) {
  return await invoke<void>('db_unlock', { password });
}

/**
 * 锁定数据库
 * @returns
 */
export async function InvokeDbLock() {
  return await invoke<void>('db_lock');
}

/**
 * 与 Rust `DbError::code` 一致的错误码。已经发出的码不再改。
 * 句子在语言包 `errors` 里，不跟码放在一起。
 */
export const DB_ERROR_CODE = {
  1001: 'db.wrongPassword',
  1002: 'db.passwordMismatch',
  1003: 'db.passwordEmpty',
  1004: 'db.passwordTooShort',
  1005: 'db.alreadyExists',
  1006: 'db.notFound',
  1007: 'db.corrupt',
  1008: 'db.locked',
  1009: 'db.io',
  1010: 'db.internal',
  1011: 'db.alreadyUnlocked'
} as const;

/** 数据库错误码 */
export type DbErrorCode = keyof typeof DB_ERROR_CODE;

/**
 * 把 `invoke` 的拒绝值转成当前语言的错误信息。
 * @param error `invoke` 拒绝的值
 * @returns 错误信息
 */
export function dbErrorMessage(error: unknown) {
  return i18n.t(dbErrorKey(error), { ns: 'errors' });
}

/**
 * 把 `invoke` 的拒绝值转成错误码。
 * @param error 错误
 * @returns 错误码
 */
function dbErrorKey(error: unknown) {
  if (typeof error === 'object' && error !== null && 'code' in error && typeof error.code === 'number') {
    if (isDbErrorCode(error.code)) {
      return DB_ERROR_CODE[error.code];
    }
  }

  logError(error);
  return DB_ERROR_CODE[1010];
}

/**
 * 判断是否为数据库错误码
 * @param code 错误码
 * @returns 是否为数据库错误码
 */
function isDbErrorCode(code: number): code is DbErrorCode {
  return Object.hasOwn(DB_ERROR_CODE, code);
}
