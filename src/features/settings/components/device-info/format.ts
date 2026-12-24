/** 缺值时换成占位文案。 */
export function textOrEmpty(value: string | null | undefined, empty: string) {
  if (value === undefined || value === null || value === '') {
    return empty;
  }

  return value;
}

/** 把字节数收成一位小数的 KB / MB / GB / TB。 */
export function formatBytes(bytes: number | null | undefined, empty: string) {
  if (bytes === undefined || bytes === null) {
    return empty;
  }

  const units = ['B', 'KB', 'MB', 'GB', 'TB'] as const;
  let size = bytes;
  let unit = 0;

  while (size >= 1024 && unit < units.length - 1) {
    size /= 1024;
    unit += 1;
  }

  const digits = unit === 0 ? 0 : 1;
  return `${size.toFixed(digits)} ${units[unit]}`;
}

export function formatCount(value: number) {
  return String(value);
}
