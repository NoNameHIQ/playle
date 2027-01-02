import { writable } from "svelte/store";
import type { PlayleConfig, WishlistEntry } from "./api";

export const APP_NAME = "Playle";

export type Language = "en" | "ru" | "pl";
export type Currency = "PLN" | "EUR" | "USD" | "GBP" | "BYN";

const DEFAULT_LANGUAGE: Language = "en";
const DEFAULT_CURRENCY: Currency = "USD";

export const CURRENCY_COUNTRY_CODES: Record<Currency, string> = {
  PLN: "pl",
  EUR: "de",
  USD: "us",
  GBP: "gb",
  BYN: "by"
};

const STORAGE_KEYS = {
  language: "playle-language",
  currency: "playle-currency",
  theme: "playle-theme",
  material: "playle-material",
  interactiveBackground: "playle-interactive-background",
  accent: "playle-accent"
} as const;

function readStorage(key: string): string | null {
  if (typeof localStorage === "undefined") return null;
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function writeStorage(key: string, value: string): void {
  if (typeof localStorage === "undefined") return;
  try {
    localStorage.setItem(key, value);
  } catch {
    // Ignore storage quota/privacy errors
  }
}

function getSavedLanguage(): Language {
  const saved = readStorage(STORAGE_KEYS.language);
  return saved === "ru" || saved === "en" || saved === "pl" ? saved : DEFAULT_LANGUAGE;
}

function getSavedCurrency(): Currency {
  const saved = readStorage(STORAGE_KEYS.currency);
  return saved === "PLN" ||
    saved === "EUR" ||
    saved === "USD" ||
    saved === "GBP" ||
    saved === "BYN"
    ? saved
    : DEFAULT_CURRENCY;
}

export const language = writable<Language>(DEFAULT_LANGUAGE);
export const currency = writable<Currency>(DEFAULT_CURRENCY);

export const configStore = writable<PlayleConfig | null>(null);
export const wishlistStore = writable<WishlistEntry[]>([]);
export const wishlistLoaded = writable<boolean>(false);

let _config: PlayleConfig | null = null;
let _wishlist: WishlistEntry[] = [];
let _wishlistLoaded = false;

export type Theme =
  | "dark"
  | "light"
  | "cherry"
  | "midnight"
  | "oled"
  | "dracula"
  | "nord"
  | "tokyo-night"
  | "catppuccin"
  | "forest"
  | "crimson"
  | "sunset"
  | "cyberpunk"
  | "rose-pine"
  | "gruvbox"
  | "deep-ocean"
  | "ember"
  | "vaporwave"
  | "solarized-dark"
  | "material-dark"
  | "slate-aurora"
  | "velvet-plum"
  | "arctic-frost"
  | "copper-dusk"
  | "jade-noir"
  | "cobalt-sand"
  | "system";

export type Material = "default" | "liquid-glass" | "acrylic" | "solid" | "glow";

const DEFAULT_THEME: Theme = "dark";
const DEFAULT_MATERIAL: Material = "default";

export const theme = writable<Theme>(DEFAULT_THEME);
export const material = writable<Material>(DEFAULT_MATERIAL);

const VALID_THEMES = new Set<Theme>([
  "dark",
  "light",
  "cherry",
  "midnight",
  "oled",
  "dracula",
  "nord",
  "tokyo-night",
  "catppuccin",
  "forest",
  "crimson",
  "sunset",
  "cyberpunk",
  "rose-pine",
  "gruvbox",
  "deep-ocean",
  "ember",
  "vaporwave",
  "solarized-dark",
  "material-dark",
  "slate-aurora",
  "velvet-plum",
  "arctic-frost",
  "copper-dusk",
  "jade-noir",
  "cobalt-sand",
  "system"
]);

const VALID_MATERIALS = new Set<Material>([
  "default",
  "liquid-glass",
  "acrylic",
  "solid",
  "glow"
]);

let systemThemeMedia: MediaQueryList | null = null;
let systemThemeListener: ((e: MediaQueryListEvent) => void) | null = null;

function detachSystemThemeListener(): void {
  if (systemThemeMedia && systemThemeListener) {
    systemThemeMedia.removeEventListener("change", systemThemeListener);
  }
  systemThemeMedia = null;
  systemThemeListener = null;
}

function applySystemTheme(): void {
  if (typeof window === "undefined" || typeof document === "undefined") return;

  detachSystemThemeListener();
  const media = window.matchMedia("(prefers-color-scheme: light)");
  const apply = (matchesLight: boolean) => {
    document.documentElement.dataset.theme = matchesLight ? "light" : "dark";
  };

  apply(media.matches);
  systemThemeMedia = media;
  systemThemeListener = (event) => apply(event.matches);
  media.addEventListener("change", systemThemeListener);
}

function applyThemeDom(value: Theme): void {
  if (typeof document === "undefined") return;
  document.documentElement.dataset.theme = value;

  if (value === "system") {
    applySystemTheme();
  } else {
    detachSystemThemeListener();
  }
}

export function initTheme(): void {
  const saved = readStorage(STORAGE_KEYS.theme) as Theme | null;
  const value = saved && VALID_THEMES.has(saved) ? saved : DEFAULT_THEME;

  theme.set(value);
  applyThemeDom(value);
}

export function setTheme(value: Theme): void {
  theme.set(value);
  writeStorage(STORAGE_KEYS.theme, value);
  applyThemeDom(value);
}

export function initMaterial(): void {
  const saved = readStorage(STORAGE_KEYS.material) as Material | null;
  const value = saved && VALID_MATERIALS.has(saved) ? saved : DEFAULT_MATERIAL;

  material.set(value);
  if (typeof document !== "undefined") {
    document.documentElement.dataset.material = value;
  }
}

export function setMaterial(value: Material): void {
  material.set(value);
  writeStorage(STORAGE_KEYS.material, value);
  if (typeof document !== "undefined") {
    document.documentElement.dataset.material = value;
  }
}

const DEFAULT_INTERACTIVE_BACKGROUND = true;

export const interactiveBackground = writable<boolean>(DEFAULT_INTERACTIVE_BACKGROUND);
export const panoramaActive = writable<boolean>(false);

export function initInteractiveBackground(): void {
  const saved = readStorage(STORAGE_KEYS.interactiveBackground);
  interactiveBackground.set(saved === null ? DEFAULT_INTERACTIVE_BACKGROUND : saved === "true");
}

export function setInteractiveBackground(value: boolean): void {
  interactiveBackground.set(value);
  writeStorage(STORAGE_KEYS.interactiveBackground, String(value));
}

export function setPanoramaMode(active: boolean): void {
  panoramaActive.set(active);
  if (typeof document !== "undefined") {
    document.documentElement.dataset.panorama = active ? "true" : "false";
  }
}

export function initLanguage(): void {
  language.set(getSavedLanguage());
}

export function setLanguage(value: Language): void {
  language.set(value);
  writeStorage(STORAGE_KEYS.language, value);
}

export function initCurrency(): void {
  currency.set(getSavedCurrency());
}

export function setCurrency(value: Currency): void {
  currency.set(value);
  writeStorage(STORAGE_KEYS.currency, value);
}

export function getCurrencyCountryCode(value: Currency): string {
  return CURRENCY_COUNTRY_CODES[value];
}

export function getConfigState(): PlayleConfig | null {
  return _config;
}

export function setConfigState(c: PlayleConfig | null): void {
  _config = c;
  configStore.set(c);
}

export function getWishlistState(): WishlistEntry[] {
  return _wishlist;
}

export function setWishlistState(w: WishlistEntry[]): void {
  _wishlist = w;
  _wishlistLoaded = true;
  wishlistStore.set(w);
  wishlistLoaded.set(true);
}

export function isWishlistLoaded(): boolean {
  return _wishlistLoaded;
}

function lighten(hex: string, amount: number): string {
  const clean = hex.replace("#", "");
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return hex;

  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);

  const adjust = (value: number) =>
    Math.min(255, Math.round(value + ((255 - value) * amount) / 100))
      .toString(16)
      .padStart(2, "0");

  return `#${adjust(r)}${adjust(g)}${adjust(b)}`;
}

function darken(hex: string, amount: number): string {
  const clean = hex.replace("#", "");
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return hex;

  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);

  const adjust = (value: number) =>
    Math.max(0, Math.round(value * (1 - amount / 100)))
      .toString(16)
      .padStart(2, "0");

  return `#${adjust(r)}${adjust(g)}${adjust(b)}`;
}

function accentContrast(hex: string): string {
  const clean = hex.replace("#", "");
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return "#ffffff";

  const [r, g, b] = [0, 2, 4].map((i) => {
    const v = parseInt(clean.slice(i, i + 2), 16) / 255;
    return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
  });
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;

  return luminance > 0.22 ? "#101014" : "#ffffff";
}

function isLightThemeDom(): boolean {
  const t = document.documentElement.dataset.theme;
  return t === "light" || t === "cherry" || t === "arctic-frost";
}

export function initAccent(): void {
  if (typeof document === "undefined") return;

  const savedAccent = readStorage(STORAGE_KEYS.accent);
  if (!savedAccent || !/^#[0-9a-fA-F]{6}$/.test(savedAccent)) return;

  const root = document.documentElement;
  root.style.setProperty("--accent", savedAccent);
  root.style.setProperty("--accent-hover", lighten(savedAccent, 15));
  root.style.setProperty("--accent-soft", `${savedAccent}26`);
  root.style.setProperty(
    "--accent-text",
    isLightThemeDom() ? darken(savedAccent, 15) : lighten(savedAccent, 25)
  );
  root.style.setProperty("--accent-contrast", accentContrast(savedAccent));
}