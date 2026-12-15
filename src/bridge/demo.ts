import { invoke } from '@tauri-apps/api/core';

export async function InvokeGreet(name: string) {
  return await invoke<string>('greet', { name });
}
