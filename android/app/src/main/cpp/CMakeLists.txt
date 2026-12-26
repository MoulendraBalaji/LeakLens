cmake_minimum_required(VERSION 3.22.1)
project(leaklens_jni C)

set(LEAKLENS_FFI_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../../../../../crates/leaklens-ffi")
set(PREBUILT_A "${CMAKE_CURRENT_SOURCE_DIR}/../rustLibs/${ANDROID_ABI}/libleaklens_ffi.a")

add_library(leaklens_ffi STATIC IMPORTED)
set_target_properties(leaklens_ffi PROPERTIES IMPORTED_LOCATION "${PREBUILT_A}")

add_library(leaklens_jni SHARED leaklens_jni.c)
target_include_directories(leaklens_jni PRIVATE "${LEAKLENS_FFI_ROOT}/include")
target_link_options(leaklens_jni PRIVATE "-Wl,-z,max-page-size=16384" "-Wl,--gc-sections" "-Wl,--strip-all" "-Wl,-soname,libleaklens_jni.so")
target_link_libraries(leaklens_jni PRIVATE leaklens_ffi dl m log)
