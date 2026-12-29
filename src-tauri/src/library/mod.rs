//! 书库模块。日常书籍经 `OpenState::with_conn` 读写明文库，不走档案密码。
//! 私密书籍经 `DbState::with_conn` 读写加密库，未解锁时返回未解锁。

pub mod commands;
pub mod dto;
pub mod error;

mod constants;
mod repository;
mod service;
