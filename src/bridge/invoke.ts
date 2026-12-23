import type { InvokeArgs } from '@tauri-apps/api/core';
import { invoke } from '@tauri-apps/api/core';
import { toAppError } from './error';
import { logError } from './log';

/**
 * 调用 Rust 命令。所有命令都走这里，失败时一律抛 `AppError`。
 * 认不出的失败（命令没注册、panic、参数不对）在这里记一次日志；
 * 认得的错误码 Rust 已经在命令边界记过，这里不重复记。
 * @param command 命令名
 * @param args 参数，键用小驼峰
 */
export async function call<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (caught) {
    const error = toAppError(caught);
    if (error.is('unknown')) {
      logError(caught, command);
    }
    throw error;
  }
}
