#include <jni.h>
#include <stdint.h>
#include "leaklens.h"

/* Thin JNI trampoline forwarding straight to crates/leaklens-ffi (zero app logic). */

static jstring take_and_free(JNIEnv *env, char *rust_str) {
    if (rust_str == NULL) {
        return (*env)->NewStringUTF(env, "");
    }
    jstring out = (*env)->NewStringUTF(env, rust_str);
    leaklens_free_string(rust_str);
    return out;
}

JNIEXPORT jstring JNICALL
Java_com_leaklens_app_MainActivity_nativeVersion(JNIEnv *env, jobject thiz) {
    (void)thiz;
    return take_and_free(env, leaklens_version());
}

JNIEXPORT jstring JNICALL
Java_com_leaklens_app_MainActivity_nativeRenderRoute(
    JNIEnv *env,
    jobject thiz,
    jstring route_id,
    jstring theme,
    jint score,
    jint finding_count,
    jstring build_hash,
    jint sbom_count,
    jboolean iris_active,
    jstring css_href
) {
    (void)thiz;
    const char *c_route = route_id ? (*env)->GetStringUTFChars(env, route_id, NULL) : NULL;
    const char *c_theme = theme ? (*env)->GetStringUTFChars(env, theme, NULL) : NULL;
    const char *c_hash = build_hash ? (*env)->GetStringUTFChars(env, build_hash, NULL) : NULL;
    const char *c_css = css_href ? (*env)->GetStringUTFChars(env, css_href, NULL) : NULL;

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

    if (c_route) (*env)->ReleaseStringUTFChars(env, route_id, c_route);
    if (c_theme) (*env)->ReleaseStringUTFChars(env, theme, c_theme);
    if (c_hash) (*env)->ReleaseStringUTFChars(env, build_hash, c_hash);
    if (c_css) (*env)->ReleaseStringUTFChars(env, css_href, c_css);
    return take_and_free(env, html);
}

JNIEXPORT jstring JNICALL
Java_com_leaklens_app_MainActivity_nativeScanText(JNIEnv *env, jobject thiz, jstring input) {
    (void)thiz;
    const char *c_in = input ? (*env)->GetStringUTFChars(env, input, NULL) : NULL;
    char *json = leaklens_scan_text(c_in);
    if (c_in) (*env)->ReleaseStringUTFChars(env, input, c_in);
    return take_and_free(env, json);
}

JNIEXPORT jstring JNICALL
Java_com_leaklens_app_MainActivity_nativeRedactText(JNIEnv *env, jobject thiz, jstring input) {
    (void)thiz;
    const char *c_in = input ? (*env)->GetStringUTFChars(env, input, NULL) : NULL;
    char *redacted = leaklens_redact_text(c_in);
    if (c_in) (*env)->ReleaseStringUTFChars(env, input, c_in);
    return take_and_free(env, redacted);
}
