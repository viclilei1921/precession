import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { MemoryInfo } from '@/bridge';
import { memoryInfoQuery } from '../../queries';
import { formatBytes } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

export function MemoryPanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(memoryInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={memoryRows(query.data, t, empty)} /> : null}
    </>
  );
}

function memoryRows(memory: MemoryInfo, t: Translate, empty: string): InfoRow[] {
  return [
    { label: t('device.memory.total'), value: formatBytes(memory.total, empty) },
    { label: t('device.memory.used'), value: formatBytes(memory.used, empty) },
    { label: t('device.memory.free'), value: formatBytes(memory.free, empty) },
    { label: t('device.memory.available'), value: formatBytes(memory.available, empty) },
    { label: t('device.memory.swapTotal'), value: formatBytes(memory.swapTotal, empty) },
    { label: t('device.memory.swapUsed'), value: formatBytes(memory.swapUsed, empty) },
    { label: t('device.memory.swapFree'), value: formatBytes(memory.swapFree, empty) }
  ];
}
