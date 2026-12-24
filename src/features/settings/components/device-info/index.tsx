import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { CpuPanel } from './cpu-panel';
import { GpuPanel } from './gpu-panel';
import styles from './index.module.css';
import { MemoryPanel } from './memory-panel';
import { NetworkPanel } from './network-panel';
import { OsPanel } from './os-panel';
import { ProductPanel } from './product-panel';
import { StoragePanel } from './storage-panel';
import { TemperaturePanel } from './temperature-panel';
import type { Translate } from './types';

const DEVICE_TABS = ['os', 'product', 'cpu', 'memory', 'gpu', 'temperature', 'network', 'storage'] as const;

type DeviceTab = (typeof DEVICE_TABS)[number];

/** 设置页里的本机设备信息。用标签页分别展示系统、整机、处理器、内存、显卡、温度、网络和存储。 */
export function DeviceInfo() {
  const { t } = useTranslation('settings');
  const [tab, setTab] = useState<DeviceTab>('os');

  return (
    <div className={styles.block}>
      <h2 className={styles.title}>{t('device.title')}</h2>
      <div className={styles.tabs} role="tablist" aria-label={t('device.title')}>
        {DEVICE_TABS.map((id) => (
          <button
            key={id}
            type="button"
            role="tab"
            id={`device-tab-${id}`}
            aria-selected={tab === id}
            aria-controls={`device-panel-${id}`}
            className={styles.tab}
            onClick={() => setTab(id)}
          >
            {tabLabel(id, t)}
          </button>
        ))}
      </div>
      <div role="tabpanel" id={`device-panel-${tab}`} aria-labelledby={`device-tab-${tab}`}>
        <DeviceTabPanel tab={tab} />
      </div>
    </div>
  );
}

function DeviceTabPanel({ tab }: { tab: DeviceTab }) {
  switch (tab) {
    case 'os':
      return <OsPanel />;
    case 'product':
      return <ProductPanel />;
    case 'cpu':
      return <CpuPanel />;
    case 'memory':
      return <MemoryPanel />;
    case 'gpu':
      return <GpuPanel />;
    case 'temperature':
      return <TemperaturePanel />;
    case 'network':
      return <NetworkPanel />;
    case 'storage':
      return <StoragePanel />;
  }
}

function tabLabel(tab: DeviceTab, t: Translate) {
  switch (tab) {
    case 'os':
      return t('device.os.title');
    case 'product':
      return t('device.product.title');
    case 'cpu':
      return t('device.cpu.title');
    case 'memory':
      return t('device.memory.title');
    case 'gpu':
      return t('device.gpu.title');
    case 'temperature':
      return t('device.temperature.title');
    case 'network':
      return t('device.network.title');
    case 'storage':
      return t('device.storage.title');
  }
}
