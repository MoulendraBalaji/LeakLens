cmake_minimum_required(VERSION 3.22.1)
project(leaklens_jni C)

set(LEAKLENS_FFI_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../../../../../crates/leaklens-ffi")
set(PREBUILT_SO "${CMAKE_CURRENT_SOURCE_DIR}/../jniLibs/${ANDROID_ABI}/libleaklens_ffi.so")

add_library(leaklens_ffi SHARED IMPORTED)
set_target_properties(leaklens_ffi PROPERTIES IMPORTED_LOCATION "${PREBUILT_SO}")

add_library(leaklens_jni SHARED leaklens_jni.c)
target_include_directories(leaklens_jni PRIVATE "${LEAKLENS_FFI_ROOT}/include")
target_link_libraries(leaklens_jni PRIVATE leaklens_ffi)
