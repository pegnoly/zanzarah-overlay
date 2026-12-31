import { useCallback, useEffect, useState, type FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Navigate, Outlet, Route, Routes } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import WizformDetailsPanel from "@/elements/wizformDetailsPanel.tsx";
import WizformsPanel from "@/elements/wizformsPanel.tsx";

interface OverlayConfig {
  enabled: boolean;
  opacity: number;
  hotkey: string;
}

interface OverlayStatus {
  overlayVisible: boolean;
  settingsOpen: boolean;
  hotkeyRegistered: boolean;
  message: string | null;
}

type OverlayMode = "hud" | "settings";

const STATUS_POLL_MS = 500;

function App() {
  const [mode, setMode] = useState<OverlayMode | null>(null);

  useEffect(() => {
    let active = true;
    let heardMode = false;
    let unlisten: (() => void) | null = null;

    const subscription = listen<OverlayMode>("overlay-mode", (event) => {
      heardMode = true;
      if (active) {
        setMode(event.payload);
      }
    });
    void subscription
      .then((stopListening) => {
        if (active) {
          unlisten = stopListening;
        } else {
          stopListening();
        }
      })
      .catch(() => undefined);

    async function initialize() {
      try {
        const status = await invoke<OverlayStatus>("get_overlay_status");
        if (active && !heardMode) {
          setMode(status.settingsOpen ? "settings" : "hud");
        }
      } catch {
        if (active && !heardMode) {
          setMode("hud");
        }
      }
    }

    void initialize();
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  if (mode === null) {
    return null;
  }
  return mode === "settings" ? <Settings /> : <Hud />;
}

function MainPanel() {
  return <Outlet />;
}

function WizformDetailsPlaceholder() {
  return (
    <p className="text-sm text-white/60">
      Select a wizform to view its details.
    </p>
  );
}

function Hud() {
  return (
    <div className="h-full w-full select-none p-[3vmin]">
      <Routes>
        <Route element={<Navigate replace to="/main" />} path="/" />
        <Route element={<MainPanel />} path="/main">
          <Route element={<Navigate replace to="/main/wizforms" />} index />
          <Route element={<WizformsPanel />} path="wizforms">
            <Route element={<WizformDetailsPlaceholder />} index />
            <Route element={<WizformDetailsPanel />} path=":number" />
          </Route>
        </Route>
        <Route element={<Navigate replace to="/main" />} path="*" />
      </Routes>
    </div>
    // <div className="flex h-full w-full select-none items-start justify-start p-[2vmin]">
    //   <div
    //     className={`inline-flex max-w-96 flex-col gap-2 rounded-lg border px-4 py-3 text-white shadow-lg ${
    //       highlighted
    //         ? "border-emerald-300/80 bg-emerald-950/85"
    //         : "border-white/25 bg-black/75"
    //     }`}
    //   >
    //     <p className="text-[10px] font-semibold tracking-[0.2em] text-white/60">
    //       ZANZARAH OVERLAY
    //     </p>
    //     <p className="text-sm font-medium">HUD test overlay is active</p>
    //     <p className="text-xs text-white/70">
    //       Only this overlay receives clicks right now. Press the overlay hotkey
    //       again to hide it.
    //     </p>
    //     <div className="flex flex-wrap items-center gap-2 pt-1">
    //       <Button
    //         onClick={() => setClicks((value) => value + 1)}
    //         size="xs"
    //         type="button"
    //         variant="secondary"
    //       >
    //         Test click ({clicks})
    //       </Button>
    //       <Button
    //         onClick={() => setHighlighted((value) => !value)}
    //         size="xs"
    //         type="button"
    //         variant="secondary"
    //       >
    //         {highlighted ? "Remove highlight" : "Highlight panel"}
    //       </Button>
    //       <Button
    //         disabled={clicks === 0 && !highlighted}
    //         onClick={() => {
    //           setClicks(0);
    //           setHighlighted(false);
    //         }}
    //         size="xs"
    //         type="button"
    //         variant="secondary"
    //       >
    //         Reset
    //       </Button>
    //     </div>
    //   </div>
    // </div>
  );
}

function Settings() {
  const [config, setConfig] = useState<OverlayConfig | null>(null);
  const [hotkeyDraft, setHotkeyDraft] = useState("");
  const [status, setStatus] = useState<OverlayStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [statusError, setStatusError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [closing, setClosing] = useState(false);

  useEffect(() => {
    let active = true;

    async function loadConfig() {
      try {
        const loaded = await invoke<OverlayConfig>("get_overlay_config");
        if (!active) {
          return;
        }
        setConfig(loaded);
        setHotkeyDraft(loaded.hotkey);
        setError(null);
      } catch (err) {
        if (active) {
          setError(String(err));
        }
      }
    }

    void loadConfig();
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    let active = true;

    async function pollStatus() {
      try {
        const next = await invoke<OverlayStatus>("get_overlay_status");
        if (!active) {
          return;
        }
        setStatus(next);
        setStatusError(null);
      } catch (err) {
        if (active) {
          setStatusError(String(err));
        }
      }
    }

    void pollStatus();
    const timer = window.setInterval(() => {
      void pollStatus();
    }, STATUS_POLL_MS);

    return () => {
      active = false;
      window.clearInterval(timer);
    };
  }, []);

  async function saveHotkey(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      const updated = await invoke<OverlayConfig>("set_hotkey", {
        hotkey: hotkeyDraft,
      });
      setConfig(updated);
      setHotkeyDraft(updated.hotkey);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  }

  const closeSettings = useCallback(async () => {
    if (closing) {
      return;
    }
    setClosing(true);
    setError(null);
    try {
      await invoke("close_settings");
    } catch (err) {
      setError(String(err));
    } finally {
      setClosing(false);
    }
  }, [closing]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        event.preventDefault();
        void closeSettings();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [closeSettings]);

  return (
    <div className="flex h-full w-full flex-col overflow-hidden rounded-xl border border-border bg-background text-foreground">
      <header className="flex items-start justify-between gap-3 border-b px-5 py-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Zanzarah Overlay</h1>
          <p className="text-xs text-muted-foreground">
            Global hotkey HUD overlay.
          </p>
        </div>
        <Button
          disabled={closing}
          onClick={() => void closeSettings()}
          size="sm"
          type="button"
          variant="outline"
        >
          {closing ? "Closing..." : "Close"}
        </Button>
      </header>

      <div className="flex flex-1 flex-col gap-4 overflow-y-auto p-5">
        <section className="rounded-lg border p-4">
          <h2 className="text-sm font-semibold">Overlay hotkey</h2>
          <p className="mt-1 text-xs text-muted-foreground">
            Press the hotkey anywhere to show or hide the interactive overlay.
          </p>
          <form className="mt-3 flex gap-2" onSubmit={saveHotkey}>
            <Input
              aria-label="Overlay hotkey"
              autoFocus
              className="font-mono"
              onChange={(event) => setHotkeyDraft(event.target.value)}
              placeholder="Ctrl+Shift+O"
              spellCheck={false}
              value={hotkeyDraft}
            />
            <Button
              disabled={saving || hotkeyDraft.trim().length === 0}
              type="submit"
            >
              {saving ? "Saving..." : "Save"}
            </Button>
          </form>
          {config && (
            <p className="mt-2 text-xs text-muted-foreground">
              Active hotkey:{" "}
              <span className="font-mono text-foreground">{config.hotkey}</span>
            </p>
          )}
          {error && <p className="mt-2 text-sm text-destructive">{error}</p>}
        </section>

        <section className="rounded-lg border p-4">
          <h2 className="text-sm font-semibold">Status</h2>
          {statusError && (
            <p className="mt-2 text-sm text-destructive">
              Status unavailable: {statusError}
            </p>
          )}
          {status ? (
            <dl className="mt-3 grid grid-cols-[10rem_1fr] gap-x-3 gap-y-2 text-sm">
              <dt className="text-muted-foreground">Global hotkey</dt>
              <dd>{status.hotkeyRegistered ? "Registered" : "Not registered"}</dd>
              <dt className="text-muted-foreground">Overlay</dt>
              <dd>{status.overlayVisible ? "Visible" : "Hidden"}</dd>
            </dl>
          ) : (
            !statusError && (
              <p className="mt-2 text-sm text-muted-foreground">
                Waiting for status...
              </p>
            )
          )}
          {status?.message && (
            <p className="mt-3 rounded-md border border-amber-500/40 bg-amber-500/10 px-3 py-2 text-sm text-amber-700 dark:text-amber-300">
              {status.message}
            </p>
          )}
        </section>

        <p className="text-xs text-muted-foreground">
          Open these settings from the tray icon's right-click menu. The overlay fills
          the primary monitor and captures clicks while active.
        </p>
      </div>
    </div>
  );
}

export default App;
