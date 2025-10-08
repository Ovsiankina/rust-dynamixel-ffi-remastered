use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // ================================
    // 1. Generate bindings
    // ================================
    println!(
        "cargo:rerun-if-changed=cpp-sys/DynamixelSDK/c/include/dynamixel_sdk/protocol2_packet_handler.h"
    );
    println!(
        "cargo:rerun-if-changed=cpp-sys/DynamixelSDK/c/include/dynamixel_sdk/group_sync_write.h"
    );
    println!(
        "cargo:rerun-if-changed=cpp-sys/DynamixelSDK/c/include/dynamixel_sdk/group_sync_read.h"
    );

    let bindings = bindgen::Builder::default()
        .header("cpp-sys/DynamixelSDK/c/include/dynamixel_sdk/protocol2_packet_handler.h")
        .header("cpp-sys/DynamixelSDK/c/include/dynamixel_sdk/group_sync_write.h")
        .header("cpp-sys/DynamixelSDK/c/include/dynamixel_sdk/group_sync_read.h")
        .clang_arg("-Icpp-sys/DynamixelSDK/c/include")
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");

    // ================================
    // 2. Build DynamixelSDK C library (statically) via cc crate
    //    This avoids external make and works reliably in build scripts.
    // ================================
    let sdk_root = PathBuf::from("cpp-sys/DynamixelSDK/c");
    let inc_dir = sdk_root.join("include");
    let src_dir = sdk_root.join("src").join("dynamixel_sdk");

    let mut build = cc::Build::new();
    build.include(inc_dir.join("dynamixel_sdk"));
    build.define("LINUX", None).define("_GNU_SOURCE", None);
    build.flag_if_supported("-fPIC");
    // Core C SDK sources
    let sources = [
        "group_bulk_read.c",
        "group_bulk_write.c",
        "group_sync_read.c",
        "group_sync_write.c",
        "packet_handler.c",
        "port_handler.c",
        "protocol1_packet_handler.c",
        "protocol2_packet_handler.c",
        "port_handler_linux.c",
    ];
    for f in sources {
        build.file(src_dir.join(f));
    }
    build.compile("dxl_x64_c");

    // Also link required system libraries used by SDK
    println!("cargo:rustc-link-lib=rt");

    // ================================
    // 3. Rerun if any C source changes
    // ================================
    let sdk_src = "cpp-sys/DynamixelSDK/c/src/dynamixel_sdk";
    println!("cargo:rerun-if-changed={}", sdk_src);

    // todo: check value of the latency_timer, if above 1, run these commands on build

    // WARN: hard coded for USB0

    // `echo 1 | sudo tee /sys/bus/usb-serial/devices/ttyUSB0/latency_timer
    // cat /sys/bus/usb-serial/devices/ttyUSB0/latency_timer`
}
