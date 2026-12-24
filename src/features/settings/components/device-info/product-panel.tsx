import { useQuery } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import type { ProductInfo } from '@/bridge';
import { productInfoQuery } from '../../queries';
import { textOrEmpty } from './format';
import { InfoRows } from './info-rows';
import { QueryStatus } from './query-status';
import type { InfoRow, Translate } from './types';

export function ProductPanel() {
  const { t } = useTranslation('settings');
  const query = useQuery(productInfoQuery);
  const empty = t('device.empty');

  return (
    <>
      <QueryStatus pending={query.isPending} error={query.error} />
      {query.data ? <InfoRows rows={productRows(query.data, t, empty)} /> : null}
    </>
  );
}

function productRows(product: ProductInfo, t: Translate, empty: string): InfoRow[] {
  return [
    { label: t('device.product.vendor'), value: textOrEmpty(product.vendor, empty) },
    { label: t('device.product.name'), value: textOrEmpty(product.name, empty) },
    { label: t('device.product.family'), value: textOrEmpty(product.family, empty) },
    { label: t('device.product.version'), value: textOrEmpty(product.version, empty) }
  ];
}
