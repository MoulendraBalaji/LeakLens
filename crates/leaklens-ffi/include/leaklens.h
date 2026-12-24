#ifndef LEAKLENS_FFI_H
#define LEAKLENS_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/** Returns heap-allocated JSON metadata (version, Gate G1 status, OCR backend). Free with leaklens_free_string. */
char *leaklens_version(void);

/**
 * Renders a strict-CSP HTML document for a SQUINT route.
 * Any NULL pointer falls back safely to defaults (`measure`, `daylight`, `beta-mobile`).
 * Free with leaklens_free_string.
 */
char *leaklens_render_route(
    const char *route_id,
    const char *theme,
    uint8_t score,
    uintptr_t finding_count,
    const char *build_hash,
    uintptr_t sbom_count,
    uint8_t iris_active,
    const char *css_href
);

/**
 * Scans UTF-8 text in memory and returns masked JSON summary (never raw secret text).
 * Free with leaklens_free_string.
 */
char *leaklens_scan_text(const char *input);

/**
 * Redacts detected secrets in memory and returns redacted UTF-8 text.
 * Free with leaklens_free_string.
 */
char *leaklens_redact_text(const char *input);

/**
 * Renders a dynamic strict-CSP SQUINT screen (used by mobile shells for real scan
 * triage cards, sealed text preview, live OS permissions, runbooks, vault, and settings).
 * Free with leaklens_free_string.
 */
char *leaklens_render_panel(
    const char *pillar,
    const char *theme,
    const char *nav_label,
    const char *badge,
    const char *headline,
    const char *body_text,
    const char *actions_pipe,
    const char *css_href
);

/**
 * Runs embedded paddle-rten OCR + core secret scan on an in-memory RGB8 buffer.
 * Frames are never persisted; returns masked JSON with score, counts, boxes, and latency.
 * Free with leaklens_free_string.
 */
char *leaklens_scan_rgb(uint32_t width, uint32_t height, const uint8_t *rgb_ptr, uintptr_t rgb_len);

/**
 * Burns opaque ink bars onto a copy of an RGB8 buffer, runs primary OCR re-scan,
 * optional platform-native second-opinion OCR count (pass -1 when disabled),
 * and secondary pixel residual check, then returns a metadata-free PNG (base64)
 * plus a best-effort RedactionProof and content-free RedactionReceipt JSON.
 * `rects_csv` is semicolon-separated `x,y,w,h` pixel rectangles (may be empty to auto-use detected boxes).
 * Free with leaklens_free_string.
 */
char *leaklens_seal_rgb(
    uint32_t width,
    uint32_t height,
    const uint8_t *rgb_ptr,
    uintptr_t rgb_len,
    const char *rects_csv,
    int32_t second_opinion_findings,
    const char *second_opinion_provider,
    const char *build_hash,
    const char *timestamp_utc
);

/**
 * Formats a shareable counts-only Device Check plain-text report.
 * Free with leaklens_free_string.
 */
char *leaklens_export_device_check_text(
    float preview_fps_p50,
    float preview_fps_p95,
    float jank_over_20ms_pct,
    float ocr_p50_ms,
    float ocr_p95_ms,
    uint8_t thermal_collapse,
    const char *device_model,
    const char *os_version,
    const char *abi,
    const char *build_hash
);

/** Frees a UTF-8 C string returned by any leaklens_* function. Safe to call with NULL. */
void leaklens_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* LEAKLENS_FFI_H */
