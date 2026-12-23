import { call } from './invoke';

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
export function InvokeDbStatus() {
  return call<DbStatus>('db_status');
}

/**
 * 创建数据库。成功后 Rust 已留下解锁会话。
 * @param password 密码
 * @param passwordConfirm 密码确认
 */
export function InvokeDbCreate(password: string, passwordConfirm: string) {
  return call<void>('db_create', { password, passwordConfirm });
}

/**
 * 解锁数据库
 * @param password 密码
 */
export function InvokeDbUnlock(password: string) {
  return call<void>('db_unlock', { password });
}

/** 锁定数据库 */
export function InvokeDbLock() {
  return call<void>('db_lock');
}
