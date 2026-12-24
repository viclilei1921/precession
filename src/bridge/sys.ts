import { call } from './invoke';

/** 设置页用到的系统名。和语言包 `device.os.platforms` 的键一致。 */
export type Platform =
  'linux' | 'macos' | 'ios' | 'freebsd' | 'dragonfly' | 'netbsd' | 'openbsd' | 'solaris' | 'android' | 'windows';

/** 操作系统名称、版本、架构、主机名、内核和运行时间。 */
export type OsInfo = {
  platform: string;
  name: string | null;
  version: string;
  shortVersion: string;
  arch: string;
  hostname: string | null;
  kernel: string | null;
  uptime: number | null;
  bootTime: number | null;
};

/** CPU 型号、厂商、核心数和频率。 */
export type CpuInfo = {
  brand: string;
  vendor: string;
  cores: number;
  physicalCores: number | null;
  frequency: number;
};

/** 物理内存和交换空间，单位是字节。 */
export type MemoryInfo = {
  total: number;
  used: number;
  free: number;
  available: number;
  swapTotal: number;
  swapUsed: number;
  swapFree: number;
};

/** 一块磁盘的名称、挂载点、文件系统、容量和类型。 */
export type DiskInfo = {
  name: string;
  mountPoint: string;
  fileSystem: string;
  totalSpace: number;
  availableSpace: number;
  kind: string;
};

/** 一块网卡的接口、地址、状态、速率和累计流量。 */
export type NetworkInfo = {
  name: string;
  mac: string;
  ips: string[];
  state: string;
  transmitSpeed: number | null;
  receiveSpeed: number | null;
  received: number;
  transmitted: number;
  packetsReceived: number;
  packetsTransmitted: number;
  errorsReceived: number;
  errorsTransmitted: number;
};

/** 一块 GPU 的厂商、型号和显存。 */
export type GpuInfo = {
  vendor: string | null;
  model: string | null;
  totalMemory: number | null;
  usedMemory: number | null;
};

/** 一个温度传感器。 */
export type TemperatureInfo = {
  label: string;
  temperature: number | null;
  max: number | null;
  critical: number | null;
};

/** 整机厂商、名称、系列和版本。 */
export type ProductInfo = {
  vendor: string | null;
  name: string | null;
  family: string | null;
  version: string | null;
};

/** 启动时读到的平台。标题栏首屏就要用，所以先记住。 */
let platform = '';

/** 返回操作系统平台。 */
export function getSysPlatform() {
  return call<string>('sys_platform');
}

/** 在首屏渲染前调用。读一次操作系统平台。 */
export async function setupSysPlatform() {
  platform = await getSysPlatform();
}

/** 当前操作系统平台。要在 `setupSysPlatform()` 之后调用。 */
export function currentSysPlatform() {
  return platform;
}

/** 读取操作系统信息。 */
export function getSysOs() {
  return call<OsInfo>('sys_os');
}

/** 读取 CPU 信息。 */
export function getSysCpu() {
  return call<CpuInfo>('sys_cpu');
}

/** 读取内存信息。 */
export function getSysMemory() {
  return call<MemoryInfo>('sys_memory');
}

/** 读取磁盘列表。 */
export function getSysDisks() {
  return call<DiskInfo[]>('sys_disks');
}

/** 读取网卡列表。 */
export function getSysNetworks() {
  return call<NetworkInfo[]>('sys_networks');
}

/** 读取 GPU 列表。 */
export function getSysGpus() {
  return call<GpuInfo[]>('sys_gpus');
}

/** 读取温度传感器。 */
export function getSysTemperatures() {
  return call<TemperatureInfo[]>('sys_temperatures');
}

/** 读取整机产品信息。 */
export function getSysProduct() {
  return call<ProductInfo>('sys_product');
}
