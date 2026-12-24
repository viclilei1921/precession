import { useTranslation } from 'react-i18next';
import styles from './macos.module.css';

/** macOS 标题栏。左侧留给系统红绿灯，空白处可拖动窗口。 */
export default function MacosTitlebar() {
  const { t } = useTranslation();

  return (
    <header className={styles.titlebar} data-tauri-drag-region>
      <div className={styles.traffic} data-tauri-drag-region />
      <div className={styles.title} data-tauri-drag-region>
        {t('appName')}
      </div>
    </header>
  );
}
