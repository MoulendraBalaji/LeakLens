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

/** Frees a UTF-8 C string returned by any leaklens_* function. Safe to call with NULL. */
void leaklens_free_string(char *ptr);

#ifdef __cplusplus
}
#endif

#endif /* LEAKLENS_FFI_H */
