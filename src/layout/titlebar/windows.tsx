import { CopyIcon, MinusIcon, SquareIcon, XIcon } from '@phosphor-icons/react';
import clsx from 'clsx';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  closeWindow,
  isWindowMaximized,
  logError,
  minimizeWindow,
  onWindowResized,
  toggleMaximizeWindow
} from '@/bridge';
import styles from './windows.module.css';

/** Windows 标题栏。空白处可拖动窗口，右侧是自绘的窗口按钮。 */
export default function WindowsTitlebar() {
  const { t } = useTranslation();
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    const sync = () => {
      isWindowMaximized()
        .then(setMaximized)
        .catch((caught: unknown) => {
          logError(caught, 'window');
        });
    };

    sync();
    onWindowResized(sync)
      .then((stop) => {
        unlisten = stop;
      })
      .catch((caught: unknown) => {
        logError(caught, 'window');
      });

    return () => {
      unlisten?.();
    };
  }, []);

  return (
    <header className={styles.titlebar} data-tauri-drag-region>
      <div className={styles.title} data-tauri-drag-region>
        {t('appName')}
      </div>
      <div className={styles.controls}>
        <button
          type="button"
          className={styles.control}
          title={t('window.minimize')}
          aria-label={t('window.minimize')}
          onClick={() => {
            minimizeWindow().catch((caught: unknown) => {
              logError(caught, 'window');
            });
          }}
        >
          <MinusIcon size={14} />
        </button>
        <button
          type="button"
          className={styles.control}
          title={maximized ? t('window.restore') : t('window.maximize')}
          aria-label={maximized ? t('window.restore') : t('window.maximize')}
          onClick={() => {
            toggleMaximizeWindow().catch((caught: unknown) => {
              logError(caught, 'window');
            });
          }}
        >
          {maximized ? <CopyIcon size={14} /> : <SquareIcon size={14} />}
        </button>
        <button
          type="button"
          className={clsx(styles.control, styles.close)}
          title={t('window.close')}
          aria-label={t('window.close')}
          onClick={() => {
            closeWindow().catch((caught: unknown) => {
              logError(caught, 'window');
            });
          }}
        >
          <XIcon size={14} />
        </button>
      </div>
    </header>
  );
}
