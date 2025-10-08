cmake_minimum_required(VERSION 3.10)
project(cpp-sys CXX)

set(CMAKE_CXX_STANDARD 17)

add_library(fib STATIC fib.cpp)
target_include_directories(fib PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})

install(TARGETS fib DESTINATION lib)
install(FILES fib.hpp DESTINATION include)
