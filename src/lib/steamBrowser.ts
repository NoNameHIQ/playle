
import { writable } from "svelte/store";
import { Webview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { LogicalPosition, LogicalSize } from "@tauri-apps/api/dpi";
import { invoke } from "@tauri-apps/api/core";

export const steamBrowserOpen = writable(false);

let steamWebview: Webview | null = null;
let resizeUnlisten: (() => void) | null = null;

const TOOLBAR_HEIGHT = 56;

function getBounds() {
  const sidebar = document.querySelector(".sidebar");
  const x = sidebar?.getBoundingClientRect().width ?? 248;

  return {
    x,
    y: TOOLBAR_HEIGHT,
    width: Math.max(1, window.innerWidth - x),
    height: Math.max(1, window.innerHeight - TOOLBAR_HEIGHT)
  };
}

async function resizeBrowser() {
  if (!steamWebview) return;

  const bounds = getBounds();

  await steamWebview.setPosition(
    new LogicalPosition(bounds.x, bounds.y)
  );

  await steamWebview.setSize(
    new LogicalSize(bounds.width, bounds.height)
  );
}

export async function openSteamBrowser(url: string) {
  const parsed = new URL(url);

  if (parsed.hostname !== "store.steampowered.com") {
    throw new Error("Only Steam Store URLs are allowed");
  }

  if (steamWebview) {
    await closeSteamBrowser();
  }

  const bounds = getBounds();

  const webview = new Webview(
    getCurrentWindow(),
    "steam-store",
    {
      url,
      x: bounds.x,
      y: bounds.y,
      width: bounds.width,
      height: bounds.height,
      focus: true,
      onNewWindow: "allowDefault"
    }
  );

  steamWebview = webview;
  steamBrowserOpen.set(true);

  webview.once("tauri://error", () => {
    steamBrowserOpen.set(false);
    steamWebview = null;
  });

  webview.once("tauri://created", async () => {
    const win = getCurrentWindow();

    resizeUnlisten = await win.onResized(() => {
      void resizeBrowser();
    });
  });
}

export async function closeSteamBrowser() {
  if (resizeUnlisten) {
    resizeUnlisten();
    resizeUnlisten = null;
  }

  if (steamWebview) {
    const current = steamWebview;
    steamWebview = null;
    await current.close();
  }

  steamBrowserOpen.set(false);
}

export async function backSteamBrowser() {
  await invoke("steam_browser_back");
}

export async function forwardSteamBrowser() {
  await invoke("steam_browser_forward");
}

export async function reloadSteamBrowser() {
  await invoke("steam_browser_reload");
}
