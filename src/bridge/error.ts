/**
 * Rust 错误码到 `errors` 语言包键的对照。码是协议，已经发出的不再改。
 * 每个 Rust 模块占一个千位段：1xxx 数据库，2xxx 系统，3xxx 计划。新模块往后追加。
 *
 * @remarks
 * 前端只根据数字码查语言包，不使用 Rust 的错误句子。
 */
const ERROR_KEYS = {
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
  1011: 'db.alreadyUnlocked',
  2001: 'sys.read',
  3001: 'plan.titleEmpty',
  3002: 'plan.stepTitleEmpty',
  3003: 'plan.statusInvalid',
  3004: 'plan.nameEmpty',
  3005: 'plan.nameTaken',
  3006: 'plan.groupProtected',
  3007: 'plan.parentInvalid',
  3008: 'plan.repeatInvalid',
  3009: 'plan.commentEmpty',
  3010: 'plan.notFound',
  3011: 'plan.referencedMissing',
  3012: 'plan.locked',
  3013: 'plan.extraInvalid',
  3014: 'plan.internal'
} as const;

/** 认得的错误，加上兜底的 `unknown`。也是 `errors` 语言包里的键。 */
export type ErrorKey = (typeof ERROR_KEYS)[keyof typeof ERROR_KEYS] | 'unknown';

/**
 * 前端唯一的错误类型。`bridge` 之上拿到的拒绝值都是它。
 * 只带键不带句子：句子在显示时按当时的语言取。
 */
export class AppError extends Error {
  /** Rust 给的数字码。命令没注册、panic 等情况没有码 */
  readonly code: number | undefined;
  readonly key: ErrorKey;

  constructor(key: ErrorKey, code: number | undefined, cause: unknown) {
    super(key, { cause });
    this.name = 'AppError';
    this.key = key;
    this.code = code;
  }

  /** 判断是不是某种错误，例如 `error.is('db.locked')`。 */
  is(key: ErrorKey) {
    return this.key === key;
  }
}

/** 任意拒绝值转成 `AppError`。已经是的原样返回。 */
export function toAppError(value: unknown): AppError {
  if (value instanceof AppError) {
    return value;
  }

  const code = readCode(value);
  if (code !== undefined && isKnownCode(code)) {
    return new AppError(ERROR_KEYS[code], code, value);
  }

  return new AppError('unknown', code, value);
}

/** 判断任意值是不是某种错误。不是 `AppError` 的一律为假。 */
export function isAppError(value: unknown, key: ErrorKey) {
  return value instanceof AppError && value.is(key);
}

function readCode(value: unknown) {
  if (typeof value === 'object' && value !== null && 'code' in value && typeof value.code === 'number') {
    return value.code;
  }

  return undefined;
}

function isKnownCode(code: number): code is keyof typeof ERROR_KEYS {
  return Object.hasOwn(ERROR_KEYS, code);
}
