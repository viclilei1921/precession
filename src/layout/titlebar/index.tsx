import { useTranslation } from 'react-i18next';
import { currentSysPlatform } from '@/bridge';
import styles from './index.module.css';
import MacosTitlebar from './macos';
import WindowsTitlebar from './windows';

/** 按平台选择标题栏。移动端暂不渲染。 */
export default function Titlebar() {
  const { t } = useTranslation();
  const platform = currentSysPlatform();

  if (platform === 'macos') {
    return <MacosTitlebar />;
  }

  if (platform === 'windows') {
    return <WindowsTitlebar />;
  }

  if (platform === 'ios' || platform === 'android') {
    return null;
  }

  return (
    <header className={styles.titlebar} data-tauri-drag-region>
      <div className={styles.title} data-tauri-drag-region>
        {t('appName')}
      </div>
    </header>
  );
}
