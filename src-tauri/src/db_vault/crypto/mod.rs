//! 数据库用到的密钥接口。盐、派生和封装留在子模块里。

mod constants;
mod dek;
mod dto;
mod error;

pub use dek::{create_dek, decrypt_dek};
pub use error::CryptoError;
