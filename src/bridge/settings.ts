import { LazyStore } from '@tauri-apps/plugin-store';

/** 相对应用数据目录。文件是 `app_data_dir/data/settings.json`，和 `data/db/` 同级。 */
const SETTINGS_FILE = 'data/settings.json';

const store = new LazyStore(SETTINGS_FILE);

let opening: Promise<void> | undefined;

/**
 * 打开偏好文件。重复调用共用同一次加载。
 * 文件还不存在时，插件只在内存里建一份，第一次写入才落盘。
 */
function openSettings() {
  if (!opening) {
    opening = store.init().catch((error: unknown) => {
      opening = undefined;
      throw error;
    });
  }

  return opening;
}

/**
 * 读取一个键。没有该键时返回 `undefined`。
 * @param key 键
 */
export async function readSetting<T>(key: string) {
  await openSettings();
  return store.get<T>(key);
}

/**
 * 写入一个键，并立刻写到磁盘。
 * @param key 键
 * @param value 可序列化成 JSON 的值
 */
export async function writeSetting(key: string, value: unknown) {
  await openSettings();
  await store.set(key, value);
  await store.save();
}
