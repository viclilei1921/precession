//! 读取本机系统、CPU、内存、磁盘、网络、GPU、温度和整机信息。
//!
//! 命令层把每次读取放到阻塞线程上。磁盘、网络、GPU 或温度读失败时记日志，对应列表留空。

use sysinfo::{Components, CpuRefreshKind, DiskKind, Disks, Gpus, Networks, Product, System};

use super::dto::{CpuInfo, DiskInfo, GpuInfo, MemoryInfo, NetworkInfo, OsInfo, ProductInfo, TemperatureInfo};
use super::error::SysError;

/// 读取操作系统名称、版本、架构、主机名、内核和运行时间。
pub(super) fn read_os() -> OsInfo {
  OsInfo {
    platform: std::env::consts::OS.to_string(),
    name: System::name().ok(),
    version: System::os_version().unwrap_or_default(),
    arch: System::cpu_arch(),
    hostname: System::host_name().ok(),
    kernel: System::kernel_version().ok(),
    uptime: System::uptime().ok(),
    boot_time: System::boot_time().ok(),
  }
}

/// 读取 CPU 型号、厂商、核心数和频率。
pub(super) fn read_cpu() -> Result<CpuInfo, SysError> {
  // 因为 sysinfo 是阻塞线程，所以需要初始化 sysinfo
  let mut system = System::new().map_err(|err| {
    log::error!("初始化 sysinfo 失败: {err}");
    SysError::Read
  })?;

  system.refresh_cpu_list(CpuRefreshKind::nothing().with_frequency());

  let first = system.cpus().first();
  Ok(CpuInfo {
    brand: first.map(|cpu| cpu.brand().trim().to_string()).unwrap_or_default(),
    vendor: first.map(|cpu| cpu.vendor_id().trim().to_string()).unwrap_or_default(),
    cores: system.cpus().len(),
    physical_cores: System::physical_core_count().ok(),
    frequency: system.cpus().iter().map(|cpu| cpu.frequency()).max().unwrap_or(0),
  })
}

/// 读取物理内存和交换空间，单位是字节。
pub(super) fn read_memory() -> Result<MemoryInfo, SysError> {
  // 因为 sysinfo 是阻塞线程，所以需要初始化 sysinfo
  let mut system = System::new().map_err(|err| {
    log::error!("初始化 sysinfo 失败: {err}");
    SysError::Read
  })?;
  system.refresh_memory();

  Ok(MemoryInfo {
    total: system.total_memory(),
    used: system.used_memory(),
    free: system.free_memory(),
    available: system.available_memory(),
    swap_total: system.total_swap(),
    swap_used: system.used_swap(),
    swap_free: system.free_swap(),
  })
}

/// 读取磁盘列表。读失败时记日志并返回空列表。
pub(super) fn read_disks() -> Vec<DiskInfo> {
  match Disks::new_with_refreshed_list() {
    Ok(disks) => disks
      .iter()
      .map(|disk| DiskInfo {
        name: disk.name().to_string_lossy().into_owned(),
        mount_point: disk.mount_point().to_string_lossy().into_owned(),
        file_system: disk.file_system().to_string_lossy().into_owned(),
        total_space: disk.total_space(),
        available_space: disk.available_space(),
        kind: match disk.kind() {
          DiskKind::HDD => "HDD".to_string(),
          DiskKind::SSD => "SSD".to_string(),
          DiskKind::Unknown(_) => "Unknown".to_string(),
        },
      })
      .collect(),
    Err(err) => {
      log::error!("读取磁盘失败: {err}");
      Vec::new()
    }
  }
}

/// 读取网卡列表。没有有效 MAC 的接口会跳过。读失败时记日志并返回空列表。
///
/// 流量、包数和错误数用开机以来的累计值，一次读取就能拿到。
pub(super) fn read_networks() -> Vec<NetworkInfo> {
  match Networks::new_with_refreshed_list() {
    Ok(networks) => networks
      .iter()
      .filter(|(_, data)| !data.mac_address().is_unspecified())
      .map(|(name, data)| NetworkInfo {
        name: name.to_string_lossy().into_owned(),
        mac: data.mac_address().to_string(),
        ips: data.ip_networks().iter().map(ToString::to_string).collect(),
        state: data.operational_state().to_string(),
        transmit_speed: data.transmit_link_speed(),
        receive_speed: data.receive_link_speed(),
        received: data.total_received(),
        transmitted: data.total_transmitted(),
        packets_received: data.total_packets_received(),
        packets_transmitted: data.total_packets_transmitted(),
        errors_received: data.total_errors_on_received(),
        errors_transmitted: data.total_errors_on_transmitted(),
      })
      .collect(),
    Err(err) => {
      log::error!("读取网络失败: {err}");
      Vec::new()
    }
  }
}

/// 读取 GPU 列表。读失败时记日志并返回空列表。
pub(super) fn read_gpus() -> Vec<GpuInfo> {
  match Gpus::new_with_refreshed_list() {
    Ok(gpus) => gpus
      .iter()
      .map(|gpu| GpuInfo {
        vendor: gpu.vendor().map(str::to_string),
        model: gpu.model().map(str::to_string),
        total_memory: gpu.total_memory(),
        used_memory: gpu.used_memory(),
      })
      .collect(),
    Err(err) => {
      log::error!("读取 GPU 失败: {err}");
      Vec::new()
    }
  }
}

/// 读取温度传感器。读失败或当前系统不提供时记日志并返回空列表。
pub(super) fn read_temperatures() -> Vec<TemperatureInfo> {
  match Components::new_with_refreshed_list() {
    Ok(components) => components
      .iter()
      .filter(|component| component.temperature().is_some())
      .map(|component| TemperatureInfo {
        label: component.label().to_string(),
        temperature: component.temperature(),
        max: component.max(),
        critical: component.critical(),
      })
      .collect(),
    Err(err) => {
      log::error!("读取温度失败: {err}");
      Vec::new()
    }
  }
}

/// 读取整机厂商、名称、系列和版本。读不到的字段留空。
pub(super) fn read_product() -> ProductInfo {
  ProductInfo {
    vendor: Product::vendor_name().ok(),
    name: Product::name().ok(),
    family: Product::family().ok(),
    version: Product::version().ok(),
  }
}
