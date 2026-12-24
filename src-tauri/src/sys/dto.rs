use serde::Serialize;

/// 操作系统名称、版本、架构、主机名、内核和运行时间。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsInfo {
  /// 平台名，和前端 `device.os.platforms` 的键一致
  pub(super) platform: String,
  /// 系统名，如 Windows、Ubuntu
  pub(super) name: Option<String>,
  /// 系统版本
  pub(super) version: String,
  /// CPU 架构
  pub(super) arch: String,
  /// 主机名
  pub(super) hostname: Option<String>,
  /// 内核版本
  pub(super) kernel: Option<String>,
  /// 运行秒数
  pub(super) uptime: Option<u64>,
  /// 开机时间，UNIX 秒
  pub(super) boot_time: Option<u64>,
}

/// CPU 型号、厂商、核心数和频率。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuInfo {
  /// 型号
  pub(super) brand: String,
  /// 厂商
  pub(super) vendor: String,
  /// 逻辑核心数
  pub(super) cores: usize,
  /// 物理核心数
  pub(super) physical_cores: Option<usize>,
  /// 频率，MHz
  pub(super) frequency: u64,
}

/// 物理内存和交换空间，单位是字节。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryInfo {
  /// 总量
  pub(super) total: u64,
  /// 已用量
  pub(super) used: u64,
  /// 空闲
  pub(super) free: u64,
  /// 可用
  pub(super) available: u64,
  /// 交换空间总量
  pub(super) swap_total: u64,
  /// 交换空间已用
  pub(super) swap_used: u64,
  /// 交换空间空闲
  pub(super) swap_free: u64,
}

/// 一块磁盘的名称、挂载点、文件系统、容量和类型。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
  /// 磁盘名
  pub(super) name: String,
  /// 挂载点
  pub(super) mount_point: String,
  /// 文件系统
  pub(super) file_system: String,
  /// 总容量
  pub(super) total_space: u64,
  /// 可用容量
  pub(super) available_space: u64,
  /// 磁盘类型
  pub(super) kind: String,
}

/// 一块网卡的接口、地址、状态、速率和累计流量。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInfo {
  /// 接口名
  pub(super) name: String,
  /// MAC 地址
  pub(super) mac: String,
  /// IP 地址，带前缀
  pub(super) ips: Vec<String>,
  /// 接口状态
  pub(super) state: String,
  /// 发送链路速率，比特每秒
  pub(super) transmit_speed: Option<u64>,
  /// 接收链路速率，比特每秒
  pub(super) receive_speed: Option<u64>,
  /// 累计接收字节
  pub(super) received: u64,
  /// 累计发送字节
  pub(super) transmitted: u64,
  /// 累计接收包数
  pub(super) packets_received: u64,
  /// 累计发送包数
  pub(super) packets_transmitted: u64,
  /// 累计接收错误
  pub(super) errors_received: u64,
  /// 累计发送错误
  pub(super) errors_transmitted: u64,
}

/// 一块 GPU 的厂商、型号和显存。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
  /// 厂商
  pub(super) vendor: Option<String>,
  /// 型号
  pub(super) model: Option<String>,
  /// 显存总量，字节
  pub(super) total_memory: Option<u64>,
  /// 已用显存，字节
  pub(super) used_memory: Option<u64>,
}

/// 一个温度传感器。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemperatureInfo {
  /// 传感器名
  pub(super) label: String,
  /// 当前温度，摄氏度
  pub(super) temperature: Option<f32>,
  /// 最高温度，摄氏度
  pub(super) max: Option<f32>,
  /// 临界温度，摄氏度
  pub(super) critical: Option<f32>,
}

/// 整机厂商、名称、系列和版本。不含序列号。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductInfo {
  /// 厂商
  pub(super) vendor: Option<String>,
  /// 产品名
  pub(super) name: Option<String>,
  /// 系列
  pub(super) family: Option<String>,
  /// 版本
  pub(super) version: Option<String>,
}
