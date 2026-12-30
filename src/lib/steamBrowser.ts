
import { writable } from "svelte/store";
import { Webview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { LogicalPosition, LogicalSize } from "@tauri-apps/api/dpi";
import { invoke } from "@tauri-apps/api/core";

export const steamBrowserOpen = writable(false);

export const steamBrowserFrameBounds = writable<{
  x: number;
  y: number;
  width: number;
  height: number;
} | null>(null);


let steamWebview: Webview | null = null;
let resizeUnlisten: (() => void) | null = null;
let boundsObserver: ResizeObserver | null = null;

function getBounds() {

  const GAP = 5;
  const content = document.querySelector(".app .content");
  const toolbar = document.querySelector(".app .steam-toolbar");

  if (!content) {
    throw new Error("PLAYLE content container not found");
  }

  const contentRect = content.getBoundingClientRect();
  const toolbarRect = toolbar?.getBoundingClientRect();
  const centerX = (contentRect.left + contentRect.right) / 2;

  const left = centerX - (contentRect.width / 2) + GAP;
  const right = centerX + (contentRect.width / 2) - GAP;
  const top = Math.max(
  contentRect.top,
  toolbarRect?.bottom ?? contentRect.top
  ) + GAP;

 
  const bottom = contentRect.bottom - GAP;

  return {
    x: left,
    y: top,
    width: Math.max(1, right - left),
    height: Math.max(1, bottom - top)
  };
}


async function resizeBrowser() {
  if (!steamWebview) return;

  const frame = getBounds();
  const FRAME_SIZE = 1;

  steamBrowserFrameBounds.set(frame);

  await steamWebview.setPosition(
    new LogicalPosition(
      frame.x + FRAME_SIZE,
      frame.y + FRAME_SIZE
    )
  );

  await steamWebview.setSize(
    new LogicalSize(
      Math.max(1, frame.width - FRAME_SIZE * 2),
      Math.max(1, frame.height - FRAME_SIZE * 2)
    )
  );
}

function observeLayout() {
  boundsObserver?.disconnect();

  boundsObserver = new ResizeObserver(() => {
    void resizeBrowser();
  });

  const selectors = [
    ".app",
    ".app .sidebar",
    ".app .content",
    ".app .steam-toolbar"
  ];

  for (const selector of selectors) {
    const element = document.querySelector(selector);
    if (element) boundsObserver.observe(element);
  }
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
  steamBrowserFrameBounds.set(bounds);
  steamBrowserOpen.set(true);

  webview.once("tauri://error", () => {
    steamBrowserFrameBounds.set(null);
    steamBrowserOpen.set(false);
    steamWebview = null;
    boundsObserver?.disconnect();
    boundsObserver = null;
  });

  webview.once("tauri://created", async () => {
    observeLayout();

    await resizeBrowser();

    const win = getCurrentWindow();

    resizeUnlisten = await win.onResized(() => {
      void resizeBrowser();
    });
  });
}

export async function closeSteamBrowser() {
  boundsObserver?.disconnect();
  boundsObserver = null;

  if (resizeUnlisten) {
    resizeUnlisten();
    resizeUnlisten = null;
  }

  if (steamWebview) {
    const current = steamWebview;
    steamWebview = null;
    await current.close();
  }

  steamBrowserFrameBounds.set(null);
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
