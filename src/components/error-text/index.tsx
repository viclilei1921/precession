import clsx from 'clsx';
import { useTranslation } from 'react-i18next';
import { toAppError } from '@/bridge';
import styles from './index.module.css';

export type ErrorTextProps = {
  /** 任意拒绝值或抛出的值。空值时不渲染 */
  error: unknown;
  className?: string;
};

/** 把错误按当前语言显示成一句话。语言切换后跟着变。 */
export function ErrorText({ error, className }: ErrorTextProps) {
  const { t } = useTranslation('errors');

  if (error === null || error === undefined) {
    return null;
  }

  return (
    <p role="alert" className={clsx(styles.error, className)}>
      {t(toAppError(error).key)}
    </p>
  );
}
