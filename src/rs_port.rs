use std::ffi::CString;

use crate::{sdk_ffi::port, utils};

pub struct RsPort {
    pub dev: String,
    pub baud: i32,
}

impl RsPort {
    fn port_handler(dev: CString) -> i32 {
        port::port_handler(dev)
    }

    fn baudrate(port: i32, baud: i32) -> u8 {
        port::baudrate(port, baud)
    }

    fn close_port(port: i32) {
        port::close_port(port)
    }

    pub fn open_port(&self) -> Result<i32, Box<dyn std::error::Error>> {
        let dev: CString = utils::to_cstring(self.dev.to_string())?;
        let baud: i32 = self.baud.to_owned();

        let port: i32 = Self::port_handler(dev);
        match port == 0 {
            true => {
                Self::close_port(port);
                return Err("Failed to open port".into());
            }
            false => port,
        };

        if Self::baudrate(port, baud) == 0 {
            return Err("Failed to set baudrate".into());
        }

        Ok(port)
    }
}
