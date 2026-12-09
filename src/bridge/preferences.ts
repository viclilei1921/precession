import { isTauri } from '@tauri-apps/api/core';

import { invokeCommand } from './invoke';

/**
 * 应用偏好的持久化层。
 *
 * Tauri 里写入明文库 `open.sqlite`，浏览器调试时退回 localStorage。
 * 启动时先 `preloadPreferences` 把值读进内存，之后用同步的 `readPreference` 读取，
 * 避免 React 首屏因异步 IO 闪一下中文。
 */

/** 旧版本用的 localStorage 前缀，首次启动时迁移到明文库 */
const LEGACY_PREFIX = 'precession-';

export type PreferenceKey = 'language' | 'appearance' | 'reading';

const cache = new Map<string, unknown>();

function legacyKey(key: string): string {
  if (key === 'reading') {
    return 'precession-reading-settings';
  }
  return `${LEGACY_PREFIX}${key}`;
}

function readLegacy(key: string): unknown {
  try {
    const raw = localStorage.getItem(legacyKey(key));
    if (raw == null) {
      return undefined;
    }
    try {
      return JSON.parse(raw) as unknown;
    } catch {
      return raw;
    }
  } catch {
    return undefined;
  }
}

function writeLegacy(key: string, value: unknown): void {
  try {
    localStorage.setItem(legacyKey(key), typeof value === 'string' ? value : JSON.stringify(value));
  } catch {
    /* 浏览器隐私模式下忽略 */
  }
}

/** 启动时预读偏好。必须在渲染 React 之前 await。 */
export async function preloadPreferences(keys: PreferenceKey[]): Promise<void> {
  if (!isTauri()) {
    for (const key of keys) {
      const value = readLegacy(key);
      if (value !== undefined) {
        cache.set(key, value);
      }
    }
    return;
  }

  try {
    const stored = await invokeCommand<Record<string, unknown>>('preference_load', { keys });
    for (const key of keys) {
      const value = stored[key];
      if (value !== undefined && value !== null) {
        cache.set(key, value);
        continue;
      }
      const legacy = readLegacy(key);
      if (legacy !== undefined) {
        cache.set(key, legacy);
        await invokeCommand('preference_save', { key, value: legacy });
      }
    }
  } catch (error) {
    console.warn('[preferences] failed to load store, falling back to localStorage', error);
    for (const key of keys) {
      const value = readLegacy(key);
      if (value !== undefined) {
        cache.set(key, value);
      }
    }
  }
}

/** 同步读取已预载的偏好。未预载时退回旧 localStorage。 */
export function readPreference<T>(key: PreferenceKey): T | null {
  if (cache.has(key)) {
    return cache.get(key) as T;
  }
  const legacy = readLegacy(key);
  return legacy === undefined ? null : (legacy as T);
}

/** 写入偏好。明文库里异步落盘，浏览器里写 localStorage。 */
export async function writePreference(key: PreferenceKey, value: unknown): Promise<void> {
  cache.set(key, value);
  if (!isTauri()) {
    writeLegacy(key, value);
    return;
  }
  try {
    await invokeCommand('preference_save', { key, value });
  } catch (error) {
    console.warn('[preferences] failed to persist preference, falling back to localStorage', error);
    writeLegacy(key, value);
  }
}
