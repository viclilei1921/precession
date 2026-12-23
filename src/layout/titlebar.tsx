import { CopyIcon, MinusIcon, SquareIcon, XIcon } from '@phosphor-icons/react';
import clsx from 'clsx';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import {
  closeWindow,
  isMacOS,
  isWindowMaximized,
  isWindows,
  logError,
  minimizeWindow,
  onWindowResized,
  toggleMaximizeWindow
} from '@/bridge';
import styles from './titlebar.module.css';

/** 顶部通栏。空白处可拖动窗口；Windows 右侧是自绘的窗口按钮。 */
export default function Titlebar() {
  const { t } = useTranslation();
  const mac = isMacOS();
  const windows = isWindows();
  const [maximized, setMaximized] = useState(false);
  const titlebarRef = useRef<HTMLElement>(null);

  useEffect(() => {
    if (!windows) {
      return;
    }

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
  }, [windows]);

  return (
    <header ref={titlebarRef} className={styles.titlebar} data-tauri-drag-region>
      {mac ? <div className={styles.traffic} data-tauri-drag-region /> : null}
      <div className={styles.title} data-tauri-drag-region>
        {t('appName')}
      </div>
      {windows ? (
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
      ) : null}
    </header>
  );
}
