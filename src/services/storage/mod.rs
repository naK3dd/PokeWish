use serde::{Deserialize, Serialize};

use crate::domain::types::{Binder, StagedCard};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceSnapshot {
    pub binders: Vec<Binder>,
    pub active_binder_id: Option<String>,
    pub staging_tray: Vec<StagedCard>,
    pub updated_at: String,
}

/// Cross-platform async timer backed by Tokio on native targets and gloo-timers on WASM.
pub async fn sleep_ms(ms: u32) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        tokio::time::sleep(std::time::Duration::from_millis(u64::from(ms))).await;
    }

    #[cfg(target_arch = "wasm32")]
    {
        gloo_timers::future::TimeoutFuture::new(ms).await;
    }
}

/// Loads the persisted workspace from IndexedDB (`pokewish` v1, store `workspace`,
/// key `primary-workspace`) with automatic `localStorage` fallback and legacy migration.
pub async fn load_workspace() -> Option<WorkspaceSnapshot> {
    let mut eval = dioxus::document::eval(
        r#"
        const DB_NAME = 'pokewish';
        const LEGACY_DB_NAME = 'tcg-binder-studio';
        const DB_VERSION = 1;
        const STORE_NAME = 'workspace';
        const WORKSPACE_KEY = 'primary-workspace';
        const LS_KEY = 'pokewish::primary-workspace';
        const LEGACY_LS_KEY = 'tcg-binder-studio::primary-workspace';

        const readIdb = (dbName) => new Promise((resolve) => {
            try {
                if (typeof indexedDB === 'undefined') return resolve(null);
                const req = indexedDB.open(dbName, DB_VERSION);
                req.onupgradeneeded = () => {
                    const db = req.result;
                    if (!db.objectStoreNames.contains(STORE_NAME)) {
                        db.createObjectStore(STORE_NAME);
                    }
                };
                req.onsuccess = () => {
                    try {
                        const db = req.result;
                        if (!db.objectStoreNames.contains(STORE_NAME)) {
                            db.close();
                            return resolve(null);
                        }
                        const tx = db.transaction(STORE_NAME, 'readonly');
                        const getReq = tx.objectStore(STORE_NAME).get(WORKSPACE_KEY);
                        let value = null;
                        getReq.onsuccess = () => {
                            value = getReq.result ?? null;
                        };
                        tx.oncomplete = () => {
                            db.close();
                            if (value == null) return resolve(null);
                            resolve(typeof value === 'string' ? value : JSON.stringify(value));
                        };
                        tx.onerror = () => { db.close(); resolve(null); };
                        tx.onabort = () => { db.close(); resolve(null); };
                    } catch (_) {
                        resolve(null);
                    }
                };
                req.onerror = () => resolve(null);
                req.onblocked = () => resolve(null);
            } catch (_) {
                resolve(null);
            }
        });

        let raw = await readIdb(DB_NAME);
        if (!raw) {
            try { raw = window.localStorage.getItem(LS_KEY); } catch (_) { raw = null; }
        }
        if (!raw) {
            raw = await readIdb(LEGACY_DB_NAME);
        }
        if (!raw) {
            try { raw = window.localStorage.getItem(LEGACY_LS_KEY); } catch (_) { raw = null; }
        }

        dioxus.send(raw ?? null);
        "#,
    );

    let raw = eval.recv::<Option<String>>().await.ok().flatten()?;
    serde_json::from_str::<WorkspaceSnapshot>(&raw).ok()
}

/// Persists the workspace snapshot to IndexedDB and mirrors to `localStorage` as fallback.
pub async fn save_workspace(snapshot: &WorkspaceSnapshot) {
    let Ok(json_str) = serde_json::to_string(snapshot) else {
        return;
    };

    let mut eval = dioxus::document::eval(
        r#"
        const DB_NAME = 'pokewish';
        const DB_VERSION = 1;
        const STORE_NAME = 'workspace';
        const WORKSPACE_KEY = 'primary-workspace';
        const LS_KEY = 'pokewish::primary-workspace';

        const raw = await dioxus.recv();
        if (typeof raw !== 'string') {
            dioxus.send(false);
            return;
        }

        try {
            window.localStorage.setItem(LS_KEY, raw);
        } catch (_) {
            try {
                window.localStorage.removeItem(LS_KEY);
            } catch (_) {}
        }

        try {
            await new Promise((resolve) => {
                if (typeof indexedDB === 'undefined') return resolve();
                const req = indexedDB.open(DB_NAME, DB_VERSION);
                req.onupgradeneeded = () => {
                    const db = req.result;
                    if (!db.objectStoreNames.contains(STORE_NAME)) {
                        db.createObjectStore(STORE_NAME);
                    }
                };
                req.onsuccess = () => {
                    try {
                        const db = req.result;
                        const tx = db.transaction(STORE_NAME, 'readwrite');
                        tx.objectStore(STORE_NAME).put(raw, WORKSPACE_KEY);
                        tx.oncomplete = () => {
                            db.close();
                            resolve();
                        };
                        tx.onerror = () => {
                            db.close();
                            resolve();
                        };
                        tx.onabort = () => {
                            db.close();
                            resolve();
                        };
                    } catch (_) {
                        resolve();
                    }
                };
                req.onerror = () => resolve();
                req.onblocked = () => resolve();
            });
        } catch (_) {}

        dioxus.send(true);
        "#,
    );

    if eval.send(json_str).is_ok() {
        let _ = eval.recv::<bool>().await;
    }
}

/// Removes persisted workspace data from both IndexedDB and `localStorage`.
pub async fn clear_workspace() {
    let mut eval = dioxus::document::eval(
        r#"
        const DB_NAME = 'pokewish';
        const DB_VERSION = 1;
        const STORE_NAME = 'workspace';
        const WORKSPACE_KEY = 'primary-workspace';
        const LS_KEY = 'pokewish::primary-workspace';

        try {
            window.localStorage.removeItem(LS_KEY);
        } catch (_) {}

        try {
            await new Promise((resolve) => {
                if (typeof indexedDB === 'undefined') return resolve();
                const req = indexedDB.open(DB_NAME, DB_VERSION);
                req.onupgradeneeded = () => {
                    const db = req.result;
                    if (!db.objectStoreNames.contains(STORE_NAME)) {
                        db.createObjectStore(STORE_NAME);
                    }
                };
                req.onsuccess = () => {
                    try {
                        const db = req.result;
                        if (!db.objectStoreNames.contains(STORE_NAME)) {
                            db.close();
                            return resolve();
                        }
                        const tx = db.transaction(STORE_NAME, 'readwrite');
                        tx.objectStore(STORE_NAME).delete(WORKSPACE_KEY);
                        tx.oncomplete = () => {
                            db.close();
                            resolve();
                        };
                        tx.onerror = () => {
                            db.close();
                            resolve();
                        };
                        tx.onabort = () => {
                            db.close();
                            resolve();
                        };
                    } catch (_) {
                        resolve();
                    }
                };
                req.onerror = () => resolve();
                req.onblocked = () => resolve();
            });
        } catch (_) {}

        dioxus.send(true);
        "#,
    );

    let _ = eval.recv::<bool>().await;
}

/// Copies text to the system clipboard using the async Clipboard API with an `execCommand('copy')` fallback.
pub async fn copy_to_clipboard(text: &str) -> bool {
    let mut eval = dioxus::document::eval(
        r#"
        const txt = await dioxus.recv();
        let ok = false;

        try {
            if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
                await navigator.clipboard.writeText(txt);
                ok = true;
            }
        } catch (_) {
            ok = false;
        }

        if (!ok) {
            try {
                const ta = document.createElement('textarea');
                ta.value = txt;
                ta.setAttribute('readonly', '');
                ta.style.position = 'fixed';
                ta.style.top = '-9999px';
                ta.style.left = '-9999px';
                ta.style.opacity = '0';
                document.body.appendChild(ta);
                ta.focus();
                ta.select();
                ok = document.execCommand('copy');
                document.body.removeChild(ta);
            } catch (_) {
                ok = false;
            }
        }

        dioxus.send(ok);
        "#,
    );

    if eval.send(text).is_err() {
        return false;
    }

    eval.recv::<bool>().await.unwrap_or(false)
}

/// Triggers a client-side file download from a text payload via Blob + temporary `<a download>`.
pub fn download_text_file(filename: &str, content: &str, mime_type: &str) {
    let eval = dioxus::document::eval(
        r#"
        const payload = await dioxus.recv();
        try {
            const blob = new Blob([payload.content], {
                type: payload.mimeType || 'text/plain;charset=utf-8',
            });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = payload.filename || 'export.txt';
            a.style.display = 'none';
            document.body.appendChild(a);
            a.click();
            setTimeout(() => {
                try {
                    document.body.removeChild(a);
                } catch (_) {}
                URL.revokeObjectURL(url);
            }, 100);
        } catch (_) {}
        "#,
    );

    let _ = eval.send(serde_json::json!({
        "filename": filename,
        "content": content,
        "mimeType": mime_type,
    }));
}

/// Opens an external HTTP(S) URL in the user's OS default web browser (desktop)
/// or a new browser tab (Web/WASM).
pub fn open_external_url(url: &str) {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return;
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = webbrowser::open(trimmed);
    }

    #[cfg(target_arch = "wasm32")]
    {
        let eval = dioxus::document::eval(
            r#"
            const url = await dioxus.recv();
            if (typeof url === 'string' && url.length > 0) {
                window.open(url, '_blank', 'noopener,noreferrer');
            }
            "#,
        );
        let _ = eval.send(trimmed);
    }
}

/// Installs an idempotent, zero-re-render, RAF-throttled delegated pointer listener on `document`
/// driving CSS custom properties (`--rx`, `--ry`, `--px`, `--py`, `--holo-opacity`) on any element
/// matching `[data-holo-tilt]`.
pub fn install_holo_tilt_bridge(enabled: bool) {
    let eval = dioxus::document::eval(
        r#"
        const enabled = await dioxus.recv();
        window.__tcgHoloTiltEnabled = Boolean(enabled);

        if (!window.__tcgHoloTiltEnabled && typeof window.__tcgHoloTiltResetAll === 'function') {
            window.__tcgHoloTiltResetAll();
        }

        if (window.__tcgHoloTiltInstalled) {
            return;
        }
        window.__tcgHoloTiltInstalled = true;

        const rafMap = new WeakMap();
        let activeEl = null;

        const resetCard = (el) => {
            if (!el) return;
            const prevRaf = rafMap.get(el);
            if (prevRaf != null) {
                cancelAnimationFrame(prevRaf);
                rafMap.delete(el);
            }
            el.classList.remove('holo-interacting', 'holo-active');
            el.style.setProperty('--rx', '0deg');
            el.style.setProperty('--ry', '0deg');
            el.style.setProperty('--px', '50%');
            el.style.setProperty('--py', '50%');
            el.style.setProperty('--holo-opacity', '0');
        };

        window.__tcgHoloTiltResetAll = () => {
            if (activeEl) {
                resetCard(activeEl);
                activeEl = null;
            }
            document.querySelectorAll('[data-holo-tilt].holo-active').forEach((el) => {
                resetCard(el);
            });
        };

        document.addEventListener(
            'pointermove',
            (event) => {
                if (!window.__tcgHoloTiltEnabled) {
                    if (activeEl) {
                        resetCard(activeEl);
                        activeEl = null;
                    }
                    return;
                }

                const target =
                    event.target instanceof Element
                        ? event.target.closest('[data-holo-tilt]')
                        : null;

                if (activeEl && activeEl !== target) {
                    resetCard(activeEl);
                    activeEl = null;
                }

                if (!target) return;
                const attrVal = target.getAttribute('data-holo-tilt');
                if (attrVal === 'false' || attrVal === 'disabled') return;

                activeEl = target;

                const rect = target.getBoundingClientRect();
                if (rect.width === 0 || rect.height === 0) return;

                const rawMax = parseFloat(target.getAttribute('data-max-tilt'));
                const maxTilt = Number.isFinite(rawMax) && rawMax > 0 ? rawMax : 12;

                const xRatio = (event.clientX - rect.left) / rect.width;
                const yRatio = (event.clientY - rect.top) / rect.height;
                const clampedX = Math.max(0, Math.min(1, xRatio));
                const clampedY = Math.max(0, Math.min(1, yRatio));

                const ry = (clampedX - 0.5) * 2 * maxTilt;
                const rx = (0.5 - clampedY) * 2 * maxTilt;

                const prevRaf = rafMap.get(target);
                if (prevRaf != null) {
                    cancelAnimationFrame(prevRaf);
                }

                const rafId = requestAnimationFrame(() => {
                    rafMap.delete(target);
                    if (!window.__tcgHoloTiltEnabled || activeEl !== target) return;
                    target.classList.add('holo-interacting', 'holo-active');
                    target.style.setProperty('--rx', `${rx.toFixed(2)}deg`);
                    target.style.setProperty('--ry', `${ry.toFixed(2)}deg`);
                    target.style.setProperty('--px', `${(clampedX * 100).toFixed(1)}%`);
                    target.style.setProperty('--py', `${(clampedY * 100).toFixed(1)}%`);
                    target.style.setProperty('--holo-opacity', '0.72');
                });
                rafMap.set(target, rafId);
            },
            { passive: true }
        );

        document.addEventListener(
            'pointerleave',
            (event) => {
                if (event.target instanceof Element && event.target.matches('[data-holo-tilt]')) {
                    resetCard(event.target);
                    if (activeEl === event.target) {
                        activeEl = null;
                    }
                } else if (
                    event.target === document ||
                    event.target === document.documentElement
                ) {
                    if (activeEl) {
                        resetCard(activeEl);
                        activeEl = null;
                    }
                }
            },
            true
        );

        document.addEventListener(
            'pointerout',
            (event) => {
                const fromCard =
                    event.target instanceof Element
                        ? event.target.closest('[data-holo-tilt]')
                        : null;
                if (!fromCard) return;
                const toCard =
                    event.relatedTarget instanceof Element
                        ? event.relatedTarget.closest('[data-holo-tilt]')
                        : null;
                if (fromCard !== toCard) {
                    resetCard(fromCard);
                    if (activeEl === fromCard) {
                        activeEl = null;
                    }
                }
            },
            { passive: true }
        );

        document.addEventListener(
            'pointercancel',
            () => {
                if (activeEl) {
                    resetCard(activeEl);
                    activeEl = null;
                }
            },
            { passive: true }
        );

        window.addEventListener('blur', () => {
            if (activeEl) {
                resetCard(activeEl);
                activeEl = null;
            }
        });
        "#,
    );

    let _ = eval.send(enabled);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_snapshot_serializes_with_camel_case_keys() {
        let snapshot = WorkspaceSnapshot {
            binders: Vec::new(),
            active_binder_id: Some("binder-1".to_string()),
            staging_tray: Vec::new(),
            updated_at: "2026-01-01T00:00:00.000Z".to_string(),
        };

        let value = serde_json::to_value(&snapshot).expect("serialize snapshot");
        assert_eq!(value["activeBinderId"], "binder-1");
        assert_eq!(value["stagingTray"], serde_json::json!([]));
        assert_eq!(value["updatedAt"], "2026-01-01T00:00:00.000Z");

        let round_tripped: WorkspaceSnapshot =
            serde_json::from_value(value).expect("deserialize snapshot");
        assert_eq!(round_tripped, snapshot);
    }
}
