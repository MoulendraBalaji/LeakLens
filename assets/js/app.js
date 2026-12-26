/* LeakLens — Stage 13 Audited Local UI Runtime (ADR-0015 Path B, <= 400 lines).
 * Zero network APIs. Zero eval/Function. Zero remote URLs. Zero secret storage.
 * Served exclusively from https://leaklens.local/js/app.js under strict CSP.
 */
(function () {
  "use strict";
  const B = window.LeakLensNative || null;
  const HOLES = [
    ["look", "1", "LOOK", "Look: scan text in editor", 15],
    ["paste", "2", "PASTE", "Paste: read clipboard into editor", 45],
    ["camera", "3", "CAM", "Camera: scan with live camera", 75],
    ["gallery", "4", "PHOTO", "Gallery: import photo from gallery", 105],
    ["file", "5", "FILE", "File: scan a local text file", 135],
    ["diff", "6", "DIFF", "Diff: scan a git diff", 165],
    ["seal", "7", "SEAL", "Seal: redact secrets and export", 195],
    ["vault", "8", "VAULT", "Vault: register secret fingerprints", 225],
    ["prove", "9", "PROVE", "Prove: offline check and Device Check", 255],
    ["settings", "0", "SET", "Settings: theme, motion, and privacy", 285],
  ];
  const SAMPLE = ["tok", "en=", "AKIA", "IOSFODNN7EXAMPLE\n", "ghp_", "1234567890abcdefghijklmnopqrstuvwx12"].join("");
  const S = {
    route: "measure", pillar: "measure", themePref: "system",
    theme: document.body.dataset.theme || "daylight",
    reducedMotion: document.body.dataset.reducedMotion === "true",
    localSound: false, piiPack: false, maskedHistory: false, secondOpinionOcr: false,
    actionsAsList: false, dialEdge: "right", hasCamera: true, vaultEntries: "",
    editorText: "", lastScan: { score: 0, band: "clear", findings: [], rects: [] },
    triageItems: [], triageIndex: 0, dialOpen: false, lastFocus: null, deviceCheckRan: false,
    proveInfo: { airplaneOn: false, permissions: [], sbomCount: 177, gateG1: "DEFERRED - unmeasured on device" },
    scanTimer: null, toastTimer: null, holdTimer: null,
  };
  const h = (tag, attrs, kids) => {
    const n = document.createElement(tag);
    if (attrs) for (const [k, v] of Object.entries(attrs)) {
      if (k === "class") n.className = v;
      else if (k === "text") n.textContent = v;
      else if (k.startsWith("on") && typeof v === "function") n.addEventListener(k.slice(2), v);
      else if (v != null) n.setAttribute(k, String(v));
    }
    if (kids) for (const c of kids) if (c) n.appendChild(typeof c === "string" ? document.createTextNode(c) : c);
    return n;
  };
  const clr = (n) => { while (n && n.firstChild) n.removeChild(n.firstChild); };
  const hap = (k) => B && B.haptic && B.haptic(k || "tick");
  const syncBody = () => {
    Object.assign(document.body.dataset, { theme: S.theme, pillar: S.pillar, route: S.route, reducedMotion: String(S.reducedMotion) });
    document.documentElement.style.colorScheme = S.theme === "night" ? "dark" : "light";
    B && B.setPillar && B.setPillar(S.pillar);
  };
  const toast = (msg, undoText, onUndo) => {
    const r = document.getElementById("toast-root"); clr(r);
    if (S.toastTimer) clearTimeout(S.toastTimer);
    r.appendChild(h("div", { class: "toast-bar", role: "status" }, [
      h("span", { class: "mono toast-msg", text: msg }),
      undoText && onUndo ? h("button", { type: "button", class: "btn-chip", "data-action": "undo", text: undoText, onclick: () => { onUndo(); clr(r); } }) : null,
    ]));
    S.toastTimer = setTimeout(() => clr(r), 5000);
  };
  const sheet = (title, body, cta, onCta) => {
    const r = document.getElementById("sheet-root"); clr(r);
    const close = () => clr(r);
    const scrim = h("div", { class: "sheet-scrim", onclick: (e) => { if (e.target === scrim) close(); } }, [
      h("div", { class: "sheet", role: "dialog", "aria-modal": "true", "aria-label": title }, [
        h("h2", { class: "sheet-title", text: title }),
        h("pre", { class: "detail-pre", text: body }),
        h("div", { class: "pill-row" }, [
          cta && onCta ? h("button", { type: "button", class: "btn-primary", text: cta, onclick: () => { onCta(); close(); } }) : null,
          h("button", { type: "button", class: "btn-secondary", "data-action": "sheet-close", text: "Close", onclick: close }),
        ]),
      ]),
    ]);
    r.appendChild(scrim);
  };
  const vaultSheet = () => {
    const r = document.getElementById("sheet-root"); clr(r);
    const close = () => clr(r);
    const lbl = h("input", { class: "vault-input", type: "text", autocomplete: "off", autocorrect: "off", spellcheck: "false", placeholder: "Label (e.g. staging-key)", "aria-label": "Fingerprint label" });
    const sec = h("input", { class: "vault-input", type: "password", autocomplete: "off", autocorrect: "off", spellcheck: "false", placeholder: "Secret (>= 8 chars, never saved)", "aria-label": "Secret to fingerprint" });
    const save = () => {
      const val = sec.value; sec.value = "";
      if (val.length < 8) return toast("Minimum 8 characters.");
      if (B && B.registerVault) {
        try {
          const out = JSON.parse(B.registerVault(lbl.value || "entry", val));
          if (out.error) return toast(out.error);
          S.vaultEntries = out.entries || S.vaultEntries;
        } catch (_) { return toast("Could not register."); }
      } else { S.vaultEntries = (lbl.value || "entry") + ":preview-hash\n" + S.vaultEntries; }
      hap("thud"); close(); render(); toast("Fingerprint saved.");
    };
    const scrim = h("div", { class: "sheet-scrim", onclick: (e) => { if (e.target === scrim) close(); } }, [
      h("div", { class: "sheet", role: "dialog", "aria-modal": "true", "aria-label": "Register fingerprint" }, [
        h("h2", { class: "sheet-title", text: "Register fingerprint" }),
        h("p", { class: "mono muted-note", text: "SHA-256 hash only. Raw secret is discarded immediately." }),
        lbl, sec,
        h("div", { class: "pill-row" }, [
          h("button", { type: "button", class: "btn-primary", "data-action": "vault-save", text: "Save hash", onclick: save }),
          h("button", { type: "button", class: "btn-secondary", "data-action": "sheet-close", text: "Cancel", onclick: close }),
        ]),
      ]),
    ]);
    r.appendChild(scrim); lbl.focus();
  };
  const zigEdge = () => {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("class", "receipt-zig"); svg.setAttribute("viewBox", "0 0 120 12"); svg.setAttribute("preserveAspectRatio", "none"); svg.setAttribute("aria-hidden", "true");
    const poly = document.createElementNS("http://www.w3.org/2000/svg", "polygon");
    poly.setAttribute("points", "0,0 120,0 114,12 108,0 102,12 96,0 90,12 84,0 78,12 72,0 66,12 60,0 54,12 48,0 42,12 36,0 30,12 24,0 18,12 12,0 6,12 0,0");
    poly.setAttribute("fill", "var(--bone)"); poly.setAttribute("stroke", "var(--ink)"); poly.setAttribute("stroke-width", "1.5");
    svg.appendChild(poly); return svg;
  };
  const go = (route, pillar) => {
    const changed = pillar && pillar !== S.pillar;
    const iris = document.getElementById("iris-layer");
    S.route = route; S.pillar = pillar || S.pillar;
    if (changed && !S.reducedMotion && iris) {
      iris.classList.remove("is-active"); void iris.offsetWidth; iris.classList.add("is-active");
      setTimeout(() => { syncBody(); render(); }, 180);
      setTimeout(() => iris.classList.remove("is-active"), 450);
    } else { syncBody(); render(); }
  };
  const eye = (st, small) => h("div", { class: small ? "squint-eye eye-compact" : "squint-eye", "data-state": st, role: "img", "aria-label": "Squint " + st }, [
    h("div", { class: "eye-pupil-bar", "aria-hidden": "true" }),
    h("div", { class: "eye-lid-top", "aria-hidden": "true" }),
    h("div", { class: "eye-lid-bottom", "aria-hidden": "true" }),
  ]);
  const top = (l, b) => h("header", { class: "topbar" }, [h("span", { class: "brand-mark", text: "LEAKLENS / " + l }), h("span", { class: "status-badge", text: b })]);
  const ticks = () => h("div", { class: "tick-scale", "aria-hidden": "true" }, Array.from({ length: 13 }, (_, i) => h("span", { class: i % 4 === 0 ? "tick tick-major" : "tick" })));
  const headlineFor = (sc) => sc === 0 ? "Nothing. Suspiciously clean." : sc < 50 ? "A few things. Fixable." : "Ok that's a lot of keys.";
  const scan = (txt) => {
    let res = { score: 0, band: "clear", findings: [], rects: [] };
    if (B && B.scanText) { try { res = JSON.parse(B.scanText(txt)); } catch (_) {} }
    else if (txt.includes("AKIA") || txt.includes("ghp_")) {
      const i = txt.indexOf("AKIA");
      res = { score: 70, band: "high", findings: i >= 0 ? [{ kind: "aws-access-key-id", severity: "high", start: i, end: i + 20, preview: "•••••• [20 chars]" }] : [], rects: [] };
    }
    S.lastScan = res;
    S.triageItems = (res.findings || []).map((f) => ({ ...f, status: "pending" }));
    S.triageIndex = 0;
    return res;
  };
  const paintMarks = (ov, gt) => {
    clr(ov); clr(gt);
    const txt = S.editorText;
    const n = Math.max(1, txt.split("\n").length);
    for (let i = 1; i <= n; i++) gt.appendChild(h("div", { text: String(i) }));
    const items = (S.lastScan.findings || []).slice().sort((a, b) => a.start - b.start);
    let pos = 0;
    for (const f of items) {
      if (f.start > pos) ov.appendChild(document.createTextNode(txt.slice(pos, f.start)));
      ov.appendChild(h("mark", { class: "sticker-mark", text: txt.slice(f.start, f.end) }));
      pos = f.end;
    }
    if (pos < txt.length) ov.appendChild(document.createTextNode(txt.slice(pos)));
  };
  const editorNode = () => {
    const gt = h("div", { class: "editor-gutter", "aria-hidden": "true" });
    const ov = h("div", { class: "editor-overlay", "aria-hidden": "true" });
    const ta = h("textarea", {
      id: "scan-editor", class: "editor-input", autocomplete: "off", autocorrect: "off", autocapitalize: "off",
      spellcheck: "false", placeholder: "Paste logs, .env, JSON, or a diff. Never saved.", "aria-label": "Secret scan editor",
      oninput: (e) => {
        S.editorText = e.target.value;
        clearTimeout(S.scanTimer);
        S.scanTimer = setTimeout(() => { scan(S.editorText); paintMarks(ov, gt); }, 220);
      },
    });
    ta.value = S.editorText; paintMarks(ov, gt);
    return h("div", { class: "editor-panel" }, [
      h("div", { class: "editor-body" }, [gt, h("div", { class: "editor-stack" }, [ov, ta])]),
      S.editorText ? null : h("div", { class: "empty-row" }, [
        h("span", { class: "mono empty-copy", text: "Empty. Paste on tap only." }),
        h("button", { type: "button", class: "btn-chip", "data-action": "try-sample", text: "Try sample", onclick: () => { S.editorText = SAMPLE; scan(SAMPLE); render(); } }),
      ]),
      h("div", { class: "editor-bar" }, [
        h("button", { type: "button", class: "btn-ghost editor-btn", "data-action": "editor-clear", text: "Clear", onclick: () => { S.editorText = ""; S.lastScan = { score: 0, band: "clear", findings: [] }; S.triageItems = []; render(); } }),
        h("button", { type: "button", class: "btn-secondary editor-btn", "data-action": "paste", text: "Paste", onclick: () => act("paste") }),
        h("button", { type: "button", class: "btn-primary editor-btn", "data-action": "look", text: "LOOK", onclick: () => act("look") }),
      ]),
    ]);
  };
  const decide = (idx, d) => {
    const prev = S.triageItems[idx].status;
    S.triageItems[idx].status = d;
    hap(d === "sealed" ? "thud" : "tick");
    toast("Marked " + d, "UNDO", () => { S.triageItems[idx].status = prev; S.triageIndex = idx; render(); });
    if (idx < S.triageItems.length - 1) { S.triageIndex = idx + 1; render(); } else go("seal", "seal");
  };
  const views = {
    measure: () => {
      const sc = S.lastScan.score || 0;
      return [
        h("section", { class: "read-band" }, [
          top("MEASURE", "G1 DEFERRED"),
          h("h1", { class: "headline-hero scene-word", text: headlineFor(sc) }),
          h("div", { class: "score-block" }, [
            h("div", { class: "score-row" }, [
              h("div", { class: "score-numeral", text: String(sc).padStart(2, "0") }),
              h("span", { class: "mono score-caption", text: sc === 0 ? "EXPOSURE SCORE\nHOLD DIAL FOR ACTIONS" : "EXPOSURE SCORE\n" + (S.lastScan.findings || []).length + " FINDINGS" }),
            ]),
            ticks(),
          ]),
          h("p", { class: "mono muted-note", text: "OCR accuracy not yet validated on real-world photos." }),
        ]),
        h("section", { class: "control-band" }, [editorNode()]),
      ];
    },
    triage: () => {
      const items = S.triageItems;
      if (!items.length) return [
        h("section", { class: "read-band" }, [top("TRIAGE", "BETA"), h("h1", { class: "headline-hero", text: "All clear." }), h("p", { class: "mono muted-note", text: "No pending findings to review." })]),
        h("section", { class: "control-band" }, [h("button", { type: "button", class: "btn-primary btn-wide", "data-action": "look", text: "Back to Measure", onclick: () => go("measure", "measure") })]),
      ];
      const idx = Math.min(S.triageIndex, items.length - 1), it = items[idx];
      const card = h("article", { class: "triage-card", "aria-label": "Finding " + (idx + 1) }, [
        h("span", { class: "mono card-kicker", text: it.kind + " · " + String(it.severity).toUpperCase() }),
        h("p", { class: "card-body", text: "Verify characters before sealing. Span " + it.start + "–" + it.end + "." }),
        h("span", { class: "seal-bar-stamp", "aria-hidden": "true" }),
      ]);
      let sx = 0, sy = 0, on = false;
      card.addEventListener("pointerdown", (e) => { on = true; sx = e.clientX; sy = e.clientY; card.setPointerCapture(e.pointerId); });
      card.addEventListener("pointermove", (e) => { if (on && !S.reducedMotion) card.style.transform = "translate(" + (e.clientX - sx) + "px," + (e.clientY - sy) + "px) rotate(" + ((e.clientX - sx) * 0.06) + "deg)"; });
      card.addEventListener("pointerup", (e) => {
        if (!on) return; on = false; card.style.transform = "";
        const dx = e.clientX - sx, dy = e.clientY - sy;
        if (dx > 80) decide(idx, "sealed"); else if (dx < -80) decide(idx, "allowed");
        else if (dy < -80) sheet("Why flagged", it.kind + " · " + it.preview); else if (dy > 80) decide(idx, "skipped");
      });
      return [
        h("section", { class: "read-band" }, [top("TRIAGE", (idx + 1) + "/" + items.length), h("h1", { class: "headline-hero", text: "One by one." }), h("div", { class: "triage-pips" }, items.map((_, i) => h("span", { class: i <= idx ? "pip pip-done" : "pip" }))), card]),
        h("section", { class: "control-band" }, [h("div", { class: "action-grid" }, [
          h("button", { type: "button", class: "btn-primary", "data-action": "triage-seal", text: "Seal", onclick: () => decide(idx, "sealed") }),
          h("button", { type: "button", class: "btn-secondary", "data-action": "triage-allow", text: "It's fine", onclick: () => decide(idx, "allowed") }),
          h("button", { type: "button", class: "btn-secondary", "data-action": "triage-why", text: "Why flagged", onclick: () => sheet("Why flagged", it.kind + " (" + it.severity + ")\n" + it.preview) }),
          h("button", { type: "button", class: "btn-ghost", "data-action": "triage-skip", text: "Skip", onclick: () => decide(idx, "skipped") }),
        ])]),
      ];
    },
    seal: () => {
      const sealed = S.editorText && B && B.redactText ? B.redactText(S.editorText) : S.editorText;
      return [
        h("section", { class: "read-band" }, [top("SEAL", "BEST-EFFORT"), h("h1", { class: "headline-hero", text: "Sealed. I checked twice." }), h("div", { class: "panel panel-hero" }, [h("pre", { class: "detail-pre", text: sealed ? sealed.slice(0, 400) : "Nothing loaded yet. Hold the dial for Camera, Photo, or File." })])]),
        h("section", { class: "control-band" }, [
          h("button", { type: "button", class: "btn-primary btn-wide", "data-action": "copy-sealed", text: "Copy sealed (60s clear)", onclick: () => { if (B && sealed) B.copySensitive(sealed); toast("Copied sensitive. Clears in 60s."); } }),
          h("div", { class: "pill-row" }, [
            h("button", { type: "button", class: "btn-secondary", "data-action": "receipt", text: "Receipt", onclick: () => go("receipt", "seal") }),
            h("button", { type: "button", class: "btn-ghost", "data-action": "burn", text: "Burn memory", onclick: () => act("burn") }),
          ]),
        ]),
      ];
    },
    receipt: () => [
      h("section", { class: "read-band" }, [top("RECEIPT", "BEST-EFFORT"), h("div", { class: "receipt-wrap" }, [h("article", { class: "receipt" }, [h("p", { class: "receipt-head", text: "REDACTION RECEIPT" }), h("p", { text: "MODE: best-effort" }), h("p", { text: "SCORE: " + String(S.lastScan.score || 0).padStart(2, "0") }), h("p", { text: "FINDINGS: " + (S.lastScan.findings || []).length }), h("p", { class: "receipt-note", text: "Cannot prove absence of text the OCR cannot read." })]), zigEdge()])]),
      h("section", { class: "control-band" }, [h("button", { type: "button", class: "btn-primary btn-wide", "data-action": "share-receipt", text: "Share receipt", onclick: () => { if (B) B.shareText("LeakLens Receipt", "Score: " + (S.lastScan.score || 0) + "\nFindings: " + (S.lastScan.findings || []).length + "\nBest-effort; Gate G1 DEFERRED."); toast("Receipt ready."); } })]),
    ],
    prove: () => [
      h("section", { class: "read-band" }, [top("PROVE", "G1 DEFERRED"), h("h1", { class: "headline-hero", text: S.proveInfo.airplaneOn ? "Airplane mode on." : "Flip airplane mode." }), h("div", { class: "panel prove-panel" }, [h("p", { class: "mono prove-row", text: "GATE G1: " + S.proveInfo.gateG1 }), h("p", { class: "mono prove-row", text: "SBOM CRATES: " + S.proveInfo.sbomCount }), h("p", { class: "mono prove-row", text: "PERMISSIONS: " + ((S.proveInfo.permissions || []).join(", ") || "none") })])]),
      h("section", { class: "control-band" }, [
        h("div", { class: "pill-row" }, [
          h("button", { type: "button", class: "btn-primary", "data-action": "device-check", text: "Run Device Check", onclick: () => { const rep = B && B.runDeviceCheck ? B.runDeviceCheck() : "Device Check requires native app."; S.deviceCheckRan = !!(B && B.runDeviceCheck); sheet("Device Check (counts only)", rep, "Share .txt", () => B && B.shareText("LeakLens Device Check", rep)); } }),
          h("button", { type: "button", class: "btn-secondary", "data-action": "device-check-save", text: "Save .txt", onclick: () => { if (!S.deviceCheckRan) return toast("Run Device Check first."); B && B.saveDeviceCheckReport && B.saveDeviceCheckReport(); toast("Choose save location."); } }),
        ]),
      ]),
    ],
    vault: () => [
      h("section", { class: "read-band" }, [top("VAULT", "SHA-256"), h("h1", { class: "headline-hero", text: "Known secrets." }), h("div", { class: "panel" }, [h("pre", { class: "detail-pre", text: S.vaultEntries || "No fingerprints saved yet." })])]),
      h("section", { class: "control-band" }, [h("button", { type: "button", class: "btn-primary btn-wide", "data-action": "vault-register", text: "Register fingerprint", onclick: vaultSheet })]),
    ],
    settings: () => {
      const tog = (lbl, key) => h("button", {
        type: "button", class: "toggle-btn", role: "switch", "aria-checked": String(!!S[key]), "data-action": "toggle-" + key,
        onclick: () => { S[key] = !S[key]; if (B && B.updatePref) Object.assign(S, JSON.parse(B.updatePref(key, String(S[key])))); syncBody(); render(); renderDial(); },
      }, [h("span", { class: "toggle-label", text: lbl }), h("span", { class: "toggle-track" }, [h("span", { class: "toggle-thumb" })])]);
      const seg = h("div", { class: "seg-row", role: "radiogroup", "aria-label": "Theme" }, ["system", "daylight", "night"].map((m) =>
        h("button", {
          type: "button", class: S.themePref === m ? "seg-btn is-on" : "seg-btn", role: "radio", "aria-checked": String(S.themePref === m), "data-action": "theme-" + m, text: m.toUpperCase(),
          onclick: () => { S.themePref = m; if (B && B.updatePref) S.theme = JSON.parse(B.updatePref("themePref", m)).theme; else S.theme = m === "night" ? "night" : "daylight"; syncBody(); render(); },
        })));
      return [h("section", { class: "read-band" }, [top("SETTINGS", "OFFLINE"), h("h1", { class: "headline-hero", text: "Service panel." }), h("div", { class: "row-list" }, [seg, tog("Reduced motion", "reducedMotion"), tog("Show actions as list", "actionsAsList"), tog("Local sound", "localSound"), tog("PII pack", "piiPack"), tog("Second-opinion OCR", "secondOpinionOcr")])])];
    },
  };
  const render = () => { const r = document.getElementById("app-root"); clr(r); for (const n of (views[S.route] || views.measure)()) r.appendChild(n); };
  const closeDial = () => { S.dialOpen = false; renderDial(); S.lastFocus && S.lastFocus.focus && S.lastFocus.focus(); };
  const renderDial = () => {
    const root = document.getElementById("dial-root"); clr(root);
    const hub = h("button", {
      type: "button", id: "dial-hub", class: "dial-hub dial-" + S.dialEdge,
      "data-action": "dial-toggle", "aria-expanded": String(S.dialOpen), "aria-haspopup": "menu",
      "aria-label": S.dialOpen ? "Close actions dial" : "Hold or tap to open actions dial",
    }, [eye(S.dialOpen ? "curious" : "idle", true)]);
    let hDown = false, hStartX = 0, hDragged = false, hOpenedByHold = false;
    const openNow = () => { S.lastFocus = hub; S.dialOpen = true; hap("thud"); renderDial(); };
    hub.addEventListener("pointerdown", (e) => {
      hDown = true; hDragged = false; hOpenedByHold = false; hStartX = e.clientX;
      hub.classList.add("is-holding"); hub.setPointerCapture(e.pointerId);
      clearTimeout(S.holdTimer);
      S.holdTimer = setTimeout(() => { if (hDown && !hDragged && !S.dialOpen) { hOpenedByHold = true; openNow(); } }, 220);
    });
    hub.addEventListener("pointermove", (e) => {
      if (!hDown) return;
      if (Math.abs(e.clientX - hStartX) > 28) { hDragged = true; clearTimeout(S.holdTimer); hub.classList.remove("is-holding"); }
    });
    hub.addEventListener("pointerup", (e) => {
      if (!hDown) return; hDown = false; clearTimeout(S.holdTimer); hub.classList.remove("is-holding");
      if (hDragged) {
        const edge = e.clientX < window.innerWidth / 2 ? "left" : "right";
        if (edge !== S.dialEdge) { S.dialEdge = edge; B && B.updatePref && B.updatePref("dialEdge", edge); hap("tick"); renderDial(); }
        return;
      }
      if (!hOpenedByHold) { S.lastFocus = hub; S.dialOpen = !S.dialOpen; hap("tick"); renderDial(); }
    });
    hub.addEventListener("pointercancel", () => { hDown = false; clearTimeout(S.holdTimer); hub.classList.remove("is-holding"); });
    hub.addEventListener("click", (e) => { if (e.detail === 0 || !hOpenedByHold) { if (!e.isTrusted) { S.lastFocus = hub; S.dialOpen = !S.dialOpen; renderDial(); } } });
    hub.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); S.lastFocus = hub; S.dialOpen = !S.dialOpen; hap("tick"); renderDial(); } });
    root.appendChild(hub);
    if (!S.dialOpen) return;
    const caption = h("div", { class: "dial-caption mono", text: "TAP OR ROTATE TO STOP" });
    const scrim = h("div", { class: "dial-scrim", onclick: (e) => { if (e.target === scrim) closeDial(); } });
    if (S.actionsAsList || S.reducedMotion) {
      const list = h("div", { class: "dial-list", role: "menu" }, HOLES.map(([id, d, lbl, a11y]) =>
        h("button", { type: "button", class: "list-row", role: "menuitem", "data-action": id, disabled: (id === "camera" && !S.hasCamera) ? "true" : null, text: d + "  " + a11y, "aria-label": a11y, onclick: () => { closeDial(); act(id); } })));
      scrim.appendChild(list); root.appendChild(scrim); list.firstChild && list.firstChild.focus(); return;
    }
    const disc = h("div", { class: "dial-disc", role: "menu", "aria-label": "Rotary dial" }, [
      h("div", { class: "dial-center", "aria-hidden": "true" }, [eye("curious", true)]),
      ...HOLES.map(([id, d, lbl, a11y, deg]) => {
        const rad = (deg * Math.PI) / 180;
        const btn = h("button", {
          type: "button", class: "dial-hole", role: "menuitem", "data-action": id, "aria-label": a11y,
          style: "left:" + (168 + 120 * Math.sin(rad) - 27).toFixed(1) + "px;top:" + (168 - 120 * Math.cos(rad) - 27).toFixed(1) + "px;",
          onclick: () => { closeDial(); act(id); },
        }, [h("span", { class: "hole-d", text: d }), h("span", { class: "hole-l", text: lbl })]);
        let on = false, lastA = 0, rot = 0, moved = false; const need = 315 - deg;
        const ang = (e) => { const r = disc.getBoundingClientRect(); return ((Math.atan2(e.clientX - (r.left + r.width / 2), -(e.clientY - (r.top + r.height / 2))) * 180) / Math.PI + 360) % 360; };
        btn.addEventListener("pointerdown", (e) => { on = true; moved = false; lastA = ang(e); rot = 0; caption.textContent = d + " · " + a11y.toUpperCase(); btn.setPointerCapture(e.pointerId); });
        btn.addEventListener("pointermove", (e) => {
          if (!on) return; const a = ang(e), step = ((a - lastA + 540) % 360) - 180; lastA = a;
          const prev = rot; rot = Math.max(-12, Math.min(need, rot + step)); if (Math.abs(rot) > 4) moved = true;
          if (Math.floor(Math.max(0, prev) / 30) !== Math.floor(Math.max(0, rot) / 30)) hap("tick");
          disc.style.transform = "rotate(" + rot.toFixed(1) + "deg)";
        });
        btn.addEventListener("pointerup", () => { if (!on) return; on = false; disc.style.transform = ""; if (moved && rot >= need * 0.8) { hap("thud"); closeDial(); act(id); } else caption.textContent = "TAP OR ROTATE TO STOP"; });
        btn.addEventListener("pointercancel", () => { on = false; disc.style.transform = ""; caption.textContent = "TAP OR ROTATE TO STOP"; });
        return btn;
      }),
    ]);
    scrim.appendChild(h("div", { class: "dial-wrap" }, [h("div", { class: "dial-stage" }, [disc, h("div", { class: "dial-stop", "aria-hidden": "true" })]), caption]));
    root.appendChild(scrim);
  };
  const act = (id) => {
    hap("tick");
    if (id === "look") { scan(S.editorText); S.triageItems.length ? go("triage", "measure") : (render(), toast("Nothing. Suspiciously clean.")); }
    else if (id === "paste") { const c = B && B.readClipboardExplicit ? B.readClipboardExplicit() : ""; if (!c) return toast("Nothing to look at."); S.editorText = c; scan(c); render(); toast("Pasted on tap."); }
    else if (id === "camera") { if (!S.hasCamera) return toast("No camera hardware detected."); B ? B.openCamera() : toast("Camera requires native app."); }
    else if (id === "gallery") B ? B.openGallery() : toast("Gallery requires native app.");
    else if (id === "file") B ? B.openFilePicker() : toast("File picker requires native app.");
    else if (id === "diff") { go("measure", "measure"); toast("Paste a git diff, then tap LOOK."); }
    else if (id === "seal") go("seal", "seal");
    else if (id === "vault") go("vault", "measure");
    else if (id === "prove") { if (B && B.getProveInfo) try { S.proveInfo = JSON.parse(B.getProveInfo()); } catch (_) {} go("prove", "prove"); }
    else if (id === "settings") go("settings", "measure");
    else if (id === "burn") { S.editorText = ""; S.lastScan = { score: 0, band: "clear", findings: [] }; S.triageItems = []; B && B.burnMemory(); go("measure", "measure"); toast("Memory burned."); }
  };
  window.LeakLens = {
    applyInsets(t, r, b, l, ime) {
      const s = document.documentElement.style;
      [["--safe-top", t], ["--safe-right", r], ["--safe-bottom", b], ["--safe-left", l], ["--ime", ime]].forEach(([k, v]) => s.setProperty(k, v + "px"));
    },
    handleBack() {
      const sr = document.getElementById("sheet-root");
      if (sr && sr.firstChild) { clr(sr); return true; }
      if (S.dialOpen) { closeDial(); return true; }
      if (S.route !== "measure") { go("measure", "measure"); return true; }
      return false;
    },
    onNativeEvent(name, p) {
      if (name === "permissionResult") sheet("Camera access", p.message || "No camera, no eyes. Your call.", p.status === "PermanentlyDenied" ? "Open settings" : null, () => B && B.openAppSettings());
      else if (name === "nativeResult") {
        if (p.status === "Cancelled") return toast("Cancelled.");
        if (p.status === "Failed") return toast(p.reason || "Action failed.");
        if (p.kind === "file" || p.kind === "share") { S.editorText = p.text || ""; S.lastScan = p.scan || S.lastScan; S.triageItems = (S.lastScan.findings || []).map((f) => ({ ...f, status: "pending" })); go(S.triageItems.length ? "triage" : "measure", "measure"); }
        else if (p.kind === "imageOcr") { S.lastScan = p.scan || S.lastScan; S.triageItems = (S.lastScan.findings || []).map((f) => ({ ...f, status: "pending" })); sheet(p.source || "Image OCR", "Score: " + (S.lastScan.score || 0) + "\nFindings: " + (S.lastScan.findings || []).length + "\nIn memory only.", "Seal & Export PNG", () => B && (B.sealActiveImage(), B.saveSealedPng())); }
      }
    },
  };
  if (Array.isArray(window.__LL_INSETS)) window.LeakLens.applyInsets(...window.__LL_INSETS);
  window.addEventListener("keydown", (e) => { if (e.key === "Escape") window.LeakLens.handleBack(); });
  if (B && B.getState) { try { Object.assign(S, JSON.parse(B.getState())); } catch (_) {} }
  syncBody(); render(); renderDial();
  document.fonts && document.fonts.ready && document.fonts.ready.then(() => document.body.setAttribute("data-fonts-ready", "true"));
})();
