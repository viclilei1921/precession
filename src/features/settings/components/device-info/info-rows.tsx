import styles from './index.module.css';
import type { InfoRow } from './types';

/** 一组只读字段。缺值时由调用方先换成占位文案。 */
export function InfoRows({ rows }: { rows: InfoRow[] }) {
  return (
    <dl className={styles.rows}>
      {rows.map((row) => (
        <div key={row.label} className={styles.row}>
          <dt className={styles.label}>{row.label}</dt>
          <dd className={styles.value}>{row.value}</dd>
        </div>
      ))}
    </dl>
  );
}
