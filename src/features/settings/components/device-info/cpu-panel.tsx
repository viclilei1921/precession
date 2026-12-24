import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { CpuInfo } from '@/bridge';
import { cpuInfoQuery } from '../../queries';
import { textOrEmpty } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

export function CpuPanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(cpuInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={cpuRows(query.data, t, empty)} /> : null}
    </>
  );
}

function cpuRows(cpu: CpuInfo, t: Translate, empty: string): InfoRow[] {
  return [
    { label: t('device.cpu.brand'), value: textOrEmpty(cpu.brand, empty) },
    { label: t('device.cpu.vendor'), value: textOrEmpty(cpu.vendor, empty) },
    { label: t('device.cpu.cores'), value: cpu.cores > 0 ? String(cpu.cores) : empty },
    {
      label: t('device.cpu.physicalCores'),
      value: cpu.physicalCores !== null && cpu.physicalCores > 0 ? String(cpu.physicalCores) : empty
    },
    { label: t('device.cpu.frequency'), value: formatFrequency(cpu.frequency, empty) }
  ];
}

function formatFrequency(mhz: number, empty: string) {
  if (mhz <= 0) {
    return empty;
  }

  if (mhz >= 1000) {
    return `${(mhz / 1000).toFixed(2)} GHz`;
  }

  return `${mhz} MHz`;
}
