import { attachConsole, debug, error, info, warn } from '@tauri-apps/plugin-log';

export { debug, error, info, warn };

/**
 * 开发构建里把 Rust 日志接到界面控制台。
 * 失败只留在浏览器控制台，不挡住启动。
 */
export async function setupLog() {
  if (!import.meta.env.DEV) {
    return;
  }

  try {
    await attachConsole();
  } catch (caught) {
    console.error(caught);
  }
}

/**
 * 把认不出的错误收成一行，记为 `error`。
 * @param value `invoke` 的拒绝值或其它失败
 */
export function logError(value: unknown) {
  if (typeof value === 'string') {
    void error(value);
    return;
  }

  if (value instanceof Error) {
    void error(value.message);
    return;
  }

  try {
    const text = JSON.stringify(value);
    if (typeof text === 'string') {
      void error(text);
      return;
    }
  } catch {
    // 循环引用等无法序列化的值，落到下面的 String。
  }

  void error(String(value));
}
