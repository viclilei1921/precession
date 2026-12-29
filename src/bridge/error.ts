/**
 * Rust 错误码到 `errors` 语言包键的对照。码是协议，已经发出的不再改。
 * 码是四位 `MMSS`：模块号从 10 起，后两位是模块内序号。
 * `10` 公共，`11` 数据库，`12` 系统，`13` 计划，`14` 手记，`15` 成长，`16` 书库，`17` 设置。新模块往后追加。
 *
 * @remarks
 * 前端只根据数字码查语言包，不使用 Rust 的错误句子。
 */
const ERROR_KEYS = {
  // 公共
  1001: 'common.locked',
  1002: 'common.internal',
  // 数据库
  1101: 'db.passwordEmpty',
  1102: 'db.passwordTooShort',
  1103: 'db.passwordMismatch',
  1104: 'db.wrongPassword',
  1120: 'db.alreadyExists',
  1121: 'db.alreadyUnlocked',
  1130: 'db.notFound',
  1140: 'db.corrupt',
  1141: 'db.io',
  // 系统
  1201: 'sys.read',
  // 计划
  1301: 'plan.titleEmpty',
  1302: 'plan.stepTitleEmpty',
  1303: 'plan.nameEmpty',
  1304: 'plan.commentEmpty',
  1305: 'plan.statusInvalid',
  1306: 'plan.extraInvalid',
  1307: 'plan.repeatInvalid',
  1308: 'plan.parentInvalid',
  1320: 'plan.nameTaken',
  1321: 'plan.groupProtected',
  1330: 'plan.notFound',
  1331: 'plan.groupNotFound',
  1332: 'plan.commentNotFound',
  1333: 'plan.referencedMissing',
  // 手记
  1401: 'journal.titleEmpty',
  1402: 'journal.kindInvalid',
  1403: 'journal.extraInvalid',
  1404: 'journal.linkInvalid',
  1420: 'journal.linkTaken',
  1430: 'journal.notFound',
  1431: 'journal.linkNotFound',
  1432: 'journal.referencedMissing',
  // 成长
  1501: 'growth.titleEmpty',
  1502: 'growth.kindInvalid',
  1503: 'growth.extraInvalid',
  1504: 'growth.measureInvalid',
  1530: 'growth.notFound',
  1531: 'growth.measureNotFound',
  1532: 'growth.referencedMissing',
  // 书库
  1601: 'library.titleEmpty',
  1602: 'library.statusInvalid',
  1603: 'library.progressInvalid',
  1604: 'library.kindInvalid',
  1605: 'library.extraInvalid',
  1606: 'library.fieldInvalid',
  1630: 'library.notFound',
  1631: 'library.noteNotFound',
  // 设置
  1701: 'setting.keyEmpty',
  1702: 'setting.valueInvalid'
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

  /** 判断是不是某种错误，例如 `error.is('common.locked')`。 */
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
