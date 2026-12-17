import { invoke } from '@tauri-apps/api/core';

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
 * 当前语言的错误文案，键与 Rust `DbError::code` 一致。
 * 接入多语言时按这个码去语言包取句子，换掉这张表。
 */
export const dbErrorText = {
  1001: '密码不正确',
  1002: '两次输入的密码不一致',
  1003: '密码不能为空',
  1004: '密码至少 8 位',
  1005: '数据库已存在',
  1006: '数据库不存在',
  1007: '数据库损坏',
  1008: '数据库未解锁',
  1009: '无法访问数据目录',
  1010: '操作失败',
  1011: '数据库已解锁'
} as const;

/** 数据库错误码 */
export type DbErrorCode = keyof typeof dbErrorText;

/** 无法识别的码，以及命令没注册、panic 时，都显示这句。 */
const INTERNAL_CODE = 1010 satisfies DbErrorCode;

/**
 * 把 `invoke` 的拒绝值转成当前语言的句子。
 * 数据库错误是 `{ code: number }`；命令没注册或 panic 时仍可能是字符串或 `Error`。
 * @param error `invoke` 拒绝的值
 * @returns 给界面显示的句子
 */
export function dbErrorMessage(error: unknown) {
  if (typeof error === 'object' && error !== null && 'code' in error && typeof error.code === 'number') {
    if (isDbErrorCode(error.code)) {
      return dbErrorText[error.code];
    }
    return dbErrorText[INTERNAL_CODE];
  }
  if (typeof error === 'string' && error.length > 0) {
    return error;
  }
  if (error instanceof Error && error.message.length > 0) {
    return error.message;
  }
  return dbErrorText[INTERNAL_CODE];
}

function isDbErrorCode(code: number): code is DbErrorCode {
  return Object.hasOwn(dbErrorText, code);
}
