#![warn(clippy::cast_lossless)]

pub mod actuators;
use actuators::MxActuator;
pub mod rs_port;
use rs_port::RsPort;

pub mod dxl;
pub mod error;
pub use error::{Error, Result};
pub mod sdk_ffi;
pub mod utils;

fn main() -> Result<()> {
    let rs_port = RsPort {
        dev: "/dev/ttyUSB0".to_string(),
        baud: 1_000_000,
        // port should be here but chicken/egg problem
    };

    let port = rs_port.open_port()?;
    println!("Opened port {} (port num {})", rs_port.dev, port);

    let act_id2 = MxActuator {
        id: 2,
        count_per_rev: 4096,
        port_num: port,
        model_num: 1, // get value at addr 0 with sdk
    };
    // WARN: would be a good idea to check if the id matches the model before
    // setting the table
    // ```
    // let model = ffi::read2ByteTxRx(self.port_num, PROTOCOL_VERSION, id, 0) as u16;
    // // address 0 is the model number
    // if let Err(e) = check_comm_result(self.port_num) {
    //     return Err(format!("probe read model failed: {}", e));
    // }
    // ```

    let (position, res) = act_id2.read_current_position();
    act_id2.enable_torque()?;

    let traj = |t: f64| {
        let [a, w, phi, n, l, o] = controller::sin_param();

        // actual math thingy
        let trajectory = a * (w * t + (n / l) + phi).sin() + o;

        trajectory as i32
    };

    controller::main_loop(act_id2, traj);

    Ok(())
}

mod controller {
    use std::time::Instant;

    use crate::{
        actuators::MxActuator,
        sdk_ffi::{actuator, public_actuator_api::Trajectory},
    };

    pub fn sin_param() -> [f64; 6] {
        let [a, w, phi, n, l, o] = [1, 1, 1, 0, 1, 0];

        [a, w, phi, n, l, o].map(f64::from)
    }

    pub fn main_loop<F: Fn(f64) -> i32>(actuator: MxActuator, traj: F) {
        let t0 = Instant::now();

        let basic_sin_fn = sin_param();

        let traj = Trajectory::new(actuator, traj);

        loop {
            let t = t0.elapsed().as_secs_f64();
        }
    }
}
