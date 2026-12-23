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
 * @param context 出错的位置，例如命令名。写在行首
 */
export function logError(value: unknown, context?: string) {
  const text = describe(value);
  void error(context ? `[${context}] ${text}` : text).catch(() => {
    // 不在 Tauri 里（例如直接用浏览器打开开发地址）时插件不可用，只留在控制台。
    console.error(value);
  });
}

function describe(value: unknown) {
  if (typeof value === 'string') {
    return value;
  }

  if (value instanceof Error) {
    return value.stack ?? value.message;
  }

  try {
    const text = JSON.stringify(value);
    if (typeof text === 'string') {
      return text;
    }
  } catch {
    // 循环引用等无法序列化的值，落到下面的 String。
  }

  return String(value);
}
