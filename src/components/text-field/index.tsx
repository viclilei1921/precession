import clsx from 'clsx';
import type { InputHTMLAttributes, ReactNode } from 'react';
import styles from './index.module.css';

export type TextFieldProps = InputHTMLAttributes<HTMLInputElement> & {
  label: ReactNode;
  /** 输入框右侧的附加内容，例如显示密码的按钮 */
  suffix?: ReactNode;
};

export function TextField({ label, suffix, className, ...rest }: TextFieldProps) {
  return (
    <label className={clsx(styles.field, className)}>
      <span className={styles.label}>{label}</span>
      <span className={styles.control}>
        <input className={styles.input} {...rest} />
        {suffix}
      </span>
    </label>
  );
}
