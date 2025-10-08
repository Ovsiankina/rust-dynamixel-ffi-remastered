use crate::{error::Result, sdk_ffi::public_actuator_api::Trajectory};
use libc::c_int;

use crate::{dxl::MxCtrlTable, sdk_ffi::actuator};

pub struct MxActuator {
    pub id: u8,
    pub count_per_rev: u32,
    pub port_num: c_int,
    pub model_num: u16,
}

impl MxActuator {
    fn table(&self) -> MxCtrlTable {
        MxCtrlTable {
            addr_torque_enable: 64,
            addr_goal_position: 116,
            addr_present_position: 132,
            position_byte_length: 4,
        }
    }

    fn supported_protocol() -> i32 {
        2
    }

    pub fn enable_torque(&self) -> Result<i32> {
        let table = self.table();
        actuator::enable_torque(
            self.port_num,
            Self::supported_protocol(),
            self.id,
            table.addr_torque_enable,
        )
    }

    pub fn read_current_position(&self) -> (Option<u32>, Result<i32>) {
        let table = self.table();
        let (position, res) = actuator::read_current_position(
            self.port_num,
            Self::supported_protocol(),
            self.id,
            table.addr_present_position,
        );

        if position.is_some() {
            return (position, res);
        }
        (None, res)
    }

    #[inline]
    pub fn counts_from_degrees(&self, deg: f64) -> i32 {
        ((deg / 360.0) * f64::from(self.count_per_rev)).round() as i32
    }
}
