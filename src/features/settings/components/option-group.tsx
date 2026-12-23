import { useId } from 'react';
import styles from './option-group.module.css';

export type Option<T extends string> = {
  value: T;
  label: string;
};

type OptionGroupProps<T extends string> = {
  label: string;
  name: string;
  value: T;
  options: readonly Option<T>[];
  onChange: (value: T) => void;
};

/** 一组互斥选项，排成分段按钮。 */
export function OptionGroup<T extends string>({ label, name, value, options, onChange }: OptionGroupProps<T>) {
  const labelId = useId();

  return (
    <div className={styles.group}>
      <span id={labelId}>{label}</span>
      <div className={styles.options} role="radiogroup" aria-labelledby={labelId}>
        {options.map((option) => (
          <label key={option.value} className={styles.option}>
            <input
              type="radio"
              className={styles.radio}
              name={name}
              value={option.value}
              checked={option.value === value}
              onChange={() => onChange(option.value)}
            />
            <span className={styles.text}>{option.label}</span>
          </label>
        ))}
      </div>
    </div>
  );
}
