pub struct MxCtrlTable {
    pub addr_torque_enable: u16,    // MX Torque Enable
    pub addr_goal_position: u16,    // MX Goal Position (4 bytes)
    pub addr_present_position: u16, // MX Present Position (4 bytes)
    pub position_byte_length: u8,
}

impl MxCtrlTable {
    pub fn actuator_table(_id: u8) -> Self {
        // simulate checking
        // let model = ffi::read2ByteTxRx(self.port_num, PROTOCOL_VERSION, id, 0) as u16;
        // // address 0 is the model number
        // if let Err(e) = check_comm_result(self.port_num) {
        //     return Err(format!("probe read model failed: {}", e));
        // }

        MxCtrlTable {
            addr_torque_enable: 64,
            addr_goal_position: 116,
            addr_present_position: 132,
            position_byte_length: 4,
        }
    }
}
