#include <jni.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "leaklens.h"

/* Thin JNI trampoline forwarding straight to statically-linked crates/leaklens-ffi.
 * Uses raw UTF-8 byte arrays instead of NewStringUTF/GetStringUTFChars so 4-byte
 * Unicode (e.g. emoji in shared text) can never trigger ART Modified-UTF-8 aborts.
 */

static jbyteArray bytes_and_free(JNIEnv *env, char *rust_str) {
    if (rust_str == NULL) {
        return (*env)->NewByteArray(env, 0);
    }
    size_t len = strlen(rust_str);
    jbyteArray out = (*env)->NewByteArray(env, (jsize)len);
    if (out != NULL && len > 0) {
        (*env)->SetByteArrayRegion(env, out, 0, (jsize)len, (const jbyte *)rust_str);
    }
    leaklens_free_string(rust_str);
    return out;
}

static char *dup_jbytes_cstr(JNIEnv *env, jbyteArray arr) {
    if (arr == NULL) {
        return NULL;
    }
    jsize len = (*env)->GetArrayLength(env, arr);
    if (len < 0) {
        return NULL;
    }
    char *buf = (char *)malloc((size_t)len + 1);
    if (buf == NULL) {
        return NULL;
    }
    if (len > 0) {
        (*env)->GetByteArrayRegion(env, arr, 0, len, (jbyte *)buf);
    }
    buf[len] = '\0';
    return buf;
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeVersion(JNIEnv *env, jobject thiz) {
    (void)thiz;
    return bytes_and_free(env, leaklens_version());
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeRenderRoute(
    JNIEnv *env,
    jobject thiz,
    jbyteArray route_id,
    jbyteArray theme,
    jint score,
    jint finding_count,
    jbyteArray build_hash,
    jint sbom_count,
    jboolean iris_active,
    jbyteArray css_href
) {
    (void)thiz;
    char *c_route = dup_jbytes_cstr(env, route_id);
    char *c_theme = dup_jbytes_cstr(env, theme);
    char *c_hash = dup_jbytes_cstr(env, build_hash);
    char *c_css = dup_jbytes_cstr(env, css_href);

    char *html = leaklens_render_route(
        c_route,
        c_theme,
        (uint8_t)(score < 0 ? 0 : (score > 100 ? 100 : score)),
        (uintptr_t)(finding_count < 0 ? 0 : finding_count),
        c_hash,
        (uintptr_t)(sbom_count < 0 ? 0 : sbom_count),
        (uint8_t)(iris_active ? 1 : 0),
        c_css
    );

    free(c_route);
    free(c_theme);
    free(c_hash);
    free(c_css);
    return bytes_and_free(env, html);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeRenderPanel(
    JNIEnv *env,
    jobject thiz,
    jbyteArray pillar,
    jbyteArray theme,
    jbyteArray nav_label,
    jbyteArray badge,
    jbyteArray headline,
    jbyteArray body_text,
    jbyteArray actions_pipe,
    jbyteArray css_href
) {
    (void)thiz;
    char *c_p = dup_jbytes_cstr(env, pillar);
    char *c_t = dup_jbytes_cstr(env, theme);
    char *c_n = dup_jbytes_cstr(env, nav_label);
    char *c_b = dup_jbytes_cstr(env, badge);
    char *c_h = dup_jbytes_cstr(env, headline);
    char *c_body = dup_jbytes_cstr(env, body_text);
    char *c_act = dup_jbytes_cstr(env, actions_pipe);
    char *c_css = dup_jbytes_cstr(env, css_href);

    char *html = leaklens_render_panel(c_p, c_t, c_n, c_b, c_h, c_body, c_act, c_css);

    free(c_p);
    free(c_t);
    free(c_n);
    free(c_b);
    free(c_h);
    free(c_body);
    free(c_act);
    free(c_css);
    return bytes_and_free(env, html);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeScanText(JNIEnv *env, jobject thiz, jbyteArray input) {
    (void)thiz;
    char *c_in = dup_jbytes_cstr(env, input);
    char *json = leaklens_scan_text(c_in);
    free(c_in);
    return bytes_and_free(env, json);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeRedactText(JNIEnv *env, jobject thiz, jbyteArray input) {
    (void)thiz;
    char *c_in = dup_jbytes_cstr(env, input);
    char *redacted = leaklens_redact_text(c_in);
    free(c_in);
    return bytes_and_free(env, redacted);
}

static jbyteArray run_scan_rgb(JNIEnv *env, jint width, jint height, jbyteArray rgb_bytes) {
    if (rgb_bytes == NULL || width <= 0 || height <= 0) {
        return bytes_and_free(env, leaklens_scan_rgb(0, 0, NULL, 0));
    }
    jsize len = (*env)->GetArrayLength(env, rgb_bytes);
    jbyte *ptr = (*env)->GetByteArrayElements(env, rgb_bytes, NULL);
    char *json = leaklens_scan_rgb((uint32_t)width, (uint32_t)height, (const uint8_t *)ptr, (uintptr_t)len);
    if (ptr != NULL) {
        (*env)->ReleaseByteArrayElements(env, rgb_bytes, ptr, JNI_ABORT);
    }
    return bytes_and_free(env, json);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeScanRgb(
    JNIEnv *env,
    jobject thiz,
    jint width,
    jint height,
    jbyteArray rgb_bytes
) {
    (void)thiz;
    return run_scan_rgb(env, width, height, rgb_bytes);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_LiveCameraActivity_nativeScanRgb(
    JNIEnv *env,
    jobject thiz,
    jint width,
    jint height,
    jbyteArray rgb_bytes
) {
    (void)thiz;
    return run_scan_rgb(env, width, height, rgb_bytes);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeSealRgb(
    JNIEnv *env,
    jobject thiz,
    jint width,
    jint height,
    jbyteArray rgb_bytes,
    jbyteArray rects_csv,
    jint second_opinion_findings,
    jbyteArray second_opinion_provider,
    jbyteArray build_hash,
    jbyteArray timestamp_utc
) {
    (void)thiz;
    char *c_rects = dup_jbytes_cstr(env, rects_csv);
    char *c_prov = dup_jbytes_cstr(env, second_opinion_provider);
    char *c_hash = dup_jbytes_cstr(env, build_hash);
    char *c_ts = dup_jbytes_cstr(env, timestamp_utc);
    jsize len = rgb_bytes ? (*env)->GetArrayLength(env, rgb_bytes) : 0;
    jbyte *ptr = rgb_bytes ? (*env)->GetByteArrayElements(env, rgb_bytes, NULL) : NULL;

    char *json = leaklens_seal_rgb(
        width > 0 ? (uint32_t)width : 0,
        height > 0 ? (uint32_t)height : 0,
        (const uint8_t *)ptr,
        (uintptr_t)(len > 0 ? len : 0),
        c_rects,
        (int32_t)second_opinion_findings,
        c_prov,
        c_hash,
        c_ts
    );

    if (ptr != NULL) {
        (*env)->ReleaseByteArrayElements(env, rgb_bytes, ptr, JNI_ABORT);
    }
    free(c_rects);
    free(c_prov);
    free(c_hash);
    free(c_ts);
    return bytes_and_free(env, json);
}

JNIEXPORT jbyteArray JNICALL
Java_com_leaklens_app_MainActivity_nativeExportDeviceCheckText(
    JNIEnv *env,
    jobject thiz,
    jfloat preview_fps_p50,
    jfloat preview_fps_p95,
    jfloat jank_pct,
    jfloat ocr_p50_ms,
    jfloat ocr_p95_ms,
    jboolean thermal_collapse,
    jbyteArray device_model,
    jbyteArray os_version,
    jbyteArray abi,
    jbyteArray build_hash
) {
    (void)thiz;
    char *c_model = dup_jbytes_cstr(env, device_model);
    char *c_os = dup_jbytes_cstr(env, os_version);
    char *c_abi = dup_jbytes_cstr(env, abi);
    char *c_hash = dup_jbytes_cstr(env, build_hash);

    char *report = leaklens_export_device_check_text(
        (float)preview_fps_p50,
        (float)preview_fps_p95,
        (float)jank_pct,
        (float)ocr_p50_ms,
        (float)ocr_p95_ms,
        (uint8_t)(thermal_collapse ? 1 : 0),
        c_model,
        c_os,
        c_abi,
        c_hash
    );

    free(c_model);
    free(c_os);
    free(c_abi);
    free(c_hash);
    return bytes_and_free(env, report);
}
