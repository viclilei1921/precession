use tauri::async_runtime::spawn_blocking;

use super::dto::{CpuInfo, DiskInfo, GpuInfo, MemoryInfo, NetworkInfo, OsInfo, ProductInfo, TemperatureInfo};
use super::error::SysError;
use super::info::{
  read_cpu, read_disks, read_gpus, read_memory, read_networks, read_os, read_product, read_temperatures,
};

/// 阻塞任务失败时记下原因，对外只返回读取失败。
fn sys_task<T>(joined: Result<T, impl std::fmt::Display>) -> Result<T, SysError> {
  joined.map_err(|err| SysError::read("sys task", err))
}

/// 返回操作系统平台。
#[tauri::command]
pub fn sys_platform() -> String {
  std::env::consts::OS.to_string()
}

/// 读取操作系统信息。
#[tauri::command]
pub async fn sys_os() -> Result<OsInfo, SysError> {
  sys_task(spawn_blocking(read_os).await)
}

/// 读取 CPU 信息。
#[tauri::command]
pub async fn sys_cpu() -> Result<CpuInfo, SysError> {
  sys_task(spawn_blocking(read_cpu).await)?
}

/// 读取内存信息。
#[tauri::command]
pub async fn sys_memory() -> Result<MemoryInfo, SysError> {
  sys_task(spawn_blocking(read_memory).await)?
}

/// 读取磁盘列表。
#[tauri::command]
pub async fn sys_disks() -> Result<Vec<DiskInfo>, SysError> {
  sys_task(spawn_blocking(read_disks).await)
}

/// 读取网卡列表。
#[tauri::command]
pub async fn sys_networks() -> Result<Vec<NetworkInfo>, SysError> {
  sys_task(spawn_blocking(read_networks).await)
}

/// 读取 GPU 列表。
#[tauri::command]
pub async fn sys_gpus() -> Result<Vec<GpuInfo>, SysError> {
  sys_task(spawn_blocking(read_gpus).await)
}

/// 读取温度传感器。
#[tauri::command]
pub async fn sys_temperatures() -> Result<Vec<TemperatureInfo>, SysError> {
  sys_task(spawn_blocking(read_temperatures).await)
}

/// 读取整机产品信息。
#[tauri::command]
pub async fn sys_product() -> Result<ProductInfo, SysError> {
  sys_task(spawn_blocking(read_product).await)
}
