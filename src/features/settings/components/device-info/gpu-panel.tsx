import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { GpuInfo } from '@/bridge';
import { gpuInfoQuery } from '../../queries';
import { formatBytes, textOrEmpty } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

export function GpuPanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(gpuInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={gpuRows(query.data, t, empty)} /> : null}
    </>
  );
}

function gpuRows(gpus: GpuInfo[], t: Translate, empty: string): InfoRow[] {
  const rows = gpus.flatMap((gpu, index) => {
    const prefix = textOrEmpty(gpu.model, `${t('device.gpu.adapter')} ${index + 1}`);

    return [
      { label: `${prefix} ${t('device.gpu.vendor')}`, value: textOrEmpty(gpu.vendor, empty) },
      { label: `${prefix} ${t('device.gpu.model')}`, value: textOrEmpty(gpu.model, empty) },
      { label: `${prefix} ${t('device.gpu.totalMemory')}`, value: formatBytes(gpu.totalMemory, empty) },
      { label: `${prefix} ${t('device.gpu.usedMemory')}`, value: formatBytes(gpu.usedMemory, empty) }
    ];
  });

  if (rows.length === 0) {
    return [
      { label: t('device.gpu.vendor'), value: empty },
      { label: t('device.gpu.model'), value: empty },
      { label: t('device.gpu.totalMemory'), value: empty },
      { label: t('device.gpu.usedMemory'), value: empty }
    ];
  }

  return rows;
}
