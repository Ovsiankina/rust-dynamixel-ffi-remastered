#include "../include/KMR_dxl.hpp"
#include <cmath>
#include <memory>
#include <string>
#include <unistd.h> // for sleep, usleep
#include <vector>

using namespace KMR::dxl;

extern "C" {

std::unique_ptr<MotorHandler> new_motor_handler(const std::vector<int> &ids,
                                                const std::string &port,
                                                int baudrate) {
  return std::make_unique<MotorHandler>(ids, port.c_str(), baudrate);
}

void motor_handler_disable_motors(MotorHandler *handler) {
  handler->disableMotors();
}

void motor_handler_enable_motors(MotorHandler *handler) {
  handler->enableMotors();
}

void motor_handler_set_control_modes(MotorHandler *handler, ControlMode mode) {
  handler->setControlModes(mode);
}

void motor_handler_set_positions(MotorHandler *handler,
                                 const std::vector<float> &positions) {
  handler->setPositions(positions);
}

void motor_handler_set_min_positions(MotorHandler *handler,
                                     const std::vector<float> &positions) {
  handler->setMinPosition(positions);
}

void motor_handler_set_max_positions(MotorHandler *handler,
                                     const std::vector<float> &positions) {
  handler->setMaxPosition(positions);
}

} // extern "C"
