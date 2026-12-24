use tauri::async_runtime::spawn_blocking;

use super::dto::{CpuInfo, DiskInfo, GpuInfo, MemoryInfo, NetworkInfo, OsInfo, ProductInfo, TemperatureInfo};
use super::error::SysError;
use super::info::{
  read_cpu, read_disks, read_gpus, read_memory, read_networks, read_os, read_product, read_temperatures,
};

/// 返回操作系统平台。
#[tauri::command]
pub fn sys_platform() -> String {
  std::env::consts::OS.to_string()
}

/// 读取操作系统信息。
#[tauri::command]
pub async fn sys_os() -> Result<OsInfo, SysError> {
  spawn_blocking(read_os).await.map_err(|err| {
    log::error!("{err}");
    SysError::Read
  })
}

/// 读取 CPU 信息。
#[tauri::command]
pub async fn sys_cpu() -> Result<CpuInfo, SysError> {
  let result = spawn_blocking(read_cpu).await.map_err(|_| SysError::Read).flatten();
  if let Err(err) = &result {
    log::error!("{err}");
  }
  result
}

/// 读取内存信息。
#[tauri::command]
pub async fn sys_memory() -> Result<MemoryInfo, SysError> {
  let result = spawn_blocking(read_memory).await.map_err(|_| SysError::Read).flatten();
  if let Err(err) = &result {
    log::error!("{err}");
  }
  result
}

/// 读取磁盘列表。
#[tauri::command]
pub async fn sys_disks() -> Result<Vec<DiskInfo>, SysError> {
  spawn_blocking(read_disks).await.map_err(|err| {
    log::error!("{err}");
    SysError::Read
  })
}

/// 读取网卡列表。
#[tauri::command]
pub async fn sys_networks() -> Result<Vec<NetworkInfo>, SysError> {
  spawn_blocking(read_networks).await.map_err(|err| {
    log::error!("{err}");
    SysError::Read
  })
}

/// 读取 GPU 列表。
#[tauri::command]
pub async fn sys_gpus() -> Result<Vec<GpuInfo>, SysError> {
  spawn_blocking(read_gpus).await.map_err(|err| {
    log::error!("{err}");
    SysError::Read
  })
}

/// 读取温度传感器。
#[tauri::command]
pub async fn sys_temperatures() -> Result<Vec<TemperatureInfo>, SysError> {
  spawn_blocking(read_temperatures).await.map_err(|err| {
    log::error!("{err}");
    SysError::Read
  })
}

/// 读取整机产品信息。
#[tauri::command]
pub async fn sys_product() -> Result<ProductInfo, SysError> {
  spawn_blocking(read_product).await.map_err(|err| {
    log::error!("{err}");
    SysError::Read
  })
}
