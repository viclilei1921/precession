import { queryOptions } from '@tanstack/react-query';
import {
  getSysCpu,
  getSysDisks,
  getSysGpus,
  getSysMemory,
  getSysNetworks,
  getSysOs,
  getSysProduct,
  getSysTemperatures
} from '@/bridge';

/** 本机设备信息。打开对应标签时读一次，不跟加密库解锁状态走。 */
export const osInfoQuery = queryOptions({
  queryKey: ['device-info', 'os'],
  queryFn: getSysOs
});

export const productInfoQuery = queryOptions({
  queryKey: ['device-info', 'product'],
  queryFn: getSysProduct
});

export const cpuInfoQuery = queryOptions({
  queryKey: ['device-info', 'cpu'],
  queryFn: getSysCpu
});

export const memoryInfoQuery = queryOptions({
  queryKey: ['device-info', 'memory'],
  queryFn: getSysMemory
});

export const gpuInfoQuery = queryOptions({
  queryKey: ['device-info', 'gpu'],
  queryFn: getSysGpus
});

export const temperatureInfoQuery = queryOptions({
  queryKey: ['device-info', 'temperature'],
  queryFn: getSysTemperatures
});

export const networkInfoQuery = queryOptions({
  queryKey: ['device-info', 'network'],
  queryFn: getSysNetworks
});

export const diskInfoQuery = queryOptions({
  queryKey: ['device-info', 'disk'],
  queryFn: getSysDisks
});
