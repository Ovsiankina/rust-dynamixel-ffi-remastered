// include the huge bindgen file generated earlier
// (make sure src/bindings.rs exists)
// include!("bindings.rs");

mod ffi {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}

pub mod port {
    use crate::sdk_ffi::ffi;
    use std::ffi::CString;

    #[inline]
    pub fn port_handler(dev: CString) -> i32 {
        unsafe { ffi::portHandler(dev.as_ptr()) }
    }

    #[inline]
    pub fn baudrate(port: i32, baud: i32) -> u8 {
        unsafe { ffi::setBaudRate(port, baud) }
    }

    #[inline]
    pub fn close_port(port: i32) {
        unsafe { ffi::closePort(port) }
    }
}

pub mod actuator {
    use crate::Result;
    use crate::sdk_ffi::ffi;

    #[inline]
    pub fn read_result(port_num: i32, protocol: i32) -> Result<i32> {
        let res;
        let err;

        unsafe {
            res = ffi::getLastTxRxResult(port_num, protocol);
            if res == ffi::COMM_SUCCESS.try_into().unwrap() {
                return Ok(res);
            }

            err = ffi::getLastRxPacketError(port_num, protocol);
            if err != 0 {
                Err("Failed to get last packet error from actuator".into())
            } else {
                Err("Failed to get last result from actuator".into())
            }
        }
    }

    #[inline]
    fn toggle_torque(port_num: i32, protocol: i32, id: u8, addr: u16, state: u8) -> Result<i32> {
        unsafe {
            ffi::write1ByteTxRx(
                port_num, protocol, id, addr, state, // torque_enable
            );
        }
        read_result(port_num, protocol)
    }

    #[inline]
    pub fn enable_torque(port_num: i32, protocol: i32, id: u8, addr: u16) -> Result<i32> {
        let on: u8 = 1;
        toggle_torque(port_num, protocol, id, addr, on)
    }

    #[inline]
    pub fn disable_torque(port_num: i32, protocol: i32, id: u8, addr: u16) -> Result<i32> {
        let off: u8 = 1;
        toggle_torque(port_num, protocol, id, addr, off)
    }

    #[inline]
    pub fn read_current_position(
        port_num: i32,
        protocol: i32,
        id: u8,
        addr: u16,
    ) -> (Option<u32>, Result<i32>) {
        let position: u32;
        // if table.position_byte_length == 4 {
        unsafe { position = ffi::read4ByteTxRx(port_num, protocol, id, addr) }
        // }

        let res = read_result(port_num, protocol);
        match res {
            Ok(res) => (Some(position), Ok(res)),
            Err(res) => (None, Err(res)),
        }
    }

    #[inline]
    pub fn write_goal(port_num: i32, protocol: i32, id: u8, addr: u16) -> Result<i32> {
        unsafe { ffi::read4ByteTxRx(port_num, protocol, id, addr) };
        read_result(port_num, protocol)
    }
}

pub mod public_actuator_api {
    use crate::{
        actuators::{self, MxActuator},
        sdk_ffi::actuator,
    };

    pub struct Trajectory<F>
    where
        F: Fn(f64) -> i32,
    {
        pub actuator: MxActuator,
        pub trajectory: F,
    }

    impl<F> Trajectory<F>
    where
        F: Fn(f64) -> i32,
    {
        pub fn new(actuator: MxActuator, trajectory: F) -> Self {
            Self {
                actuator,
                trajectory,
            }
        }
    }

    #[inline]
    pub fn grouped_goal_position<F: Fn(f64)>(traj: &[(u8, F)]) {
        todo!()
    }
}
