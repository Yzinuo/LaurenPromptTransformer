export interface WindowBridge {
  resizeToContent(height: number): Promise<void>;
  hideWindow(): Promise<void>;
  setAlwaysOnTop(pinned: boolean): Promise<void>;
  startDragging(): Promise<void>;
  onOpenSettings?(listener: () => void): () => void;
  onFocusInput?(listener: () => void): () => void;
  onPinChanged?(listener: (pinned: boolean) => void): () => void;
}

export const noopWindowBridge: WindowBridge = {
  async resizeToContent() {},
  async hideWindow() {},
  async setAlwaysOnTop() {},
  async startDragging() {},
};

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function createTauriWindowBridge(): WindowBridge {
  if (!isTauriRuntime()) {
    return noopWindowBridge;
  }

  return {
    async resizeToContent(height: number) {
      try {
        const { invoke } = await import("@tauri-apps/api/core");
        await invoke("resize_window_height", { height: Math.round(height) });
      } catch {
        // Ignore when running outside native shell
      }
    },
    async hideWindow() {
      try {
        const { getCurrentWindow } = await import("@tauri-apps/api/window");
        await getCurrentWindow().hide();
      } catch {
        // Ignore when running outside native shell
      }
    },
    async setAlwaysOnTop(pinned: boolean) {
      try {
        const { invoke } = await import("@tauri-apps/api/core");
        await invoke("set_window_pinned", { pinned });
      } catch {
        // Ignore
      }
    },
    async startDragging() {
      try {
        const { getCurrentWindow } = await import("@tauri-apps/api/window");
        await getCurrentWindow().startDragging();
      } catch {
        // Ignore
      }
    },
    onOpenSettings(listener: () => void) {
      let unlisten: (() => void) | undefined;
      void import("@tauri-apps/api/event").then(({ listen }) => {
        void listen("tray-open-settings", () => listener()).then((fn) => {
          unlisten = fn;
        });
      });
      return () => {
        unlisten?.();
      };
    },
    onFocusInput(listener: () => void) {
      let unlisten: (() => void) | undefined;
      void import("@tauri-apps/api/event").then(({ listen }) => {
        void listen("focus-prompt-input", () => listener()).then((fn) => {
          unlisten = fn;
        });
      });
      return () => {
        unlisten?.();
      };
    },
    onPinChanged(listener: (pinned: boolean) => void) {
      let unlisten: (() => void) | undefined;
      void import("@tauri-apps/api/event").then(({ listen }) => {
        void listen<boolean>("pin-state-changed", (event) => listener(Boolean(event.payload))).then(
          (fn) => {
            unlisten = fn;
          },
        );
      });
      return () => {
        unlisten?.();
      };
    },
  };
}
