
import { writable } from "svelte/store";
import type { PlayleConfig, WishlistEntry } from "./api";

export const APP_NAME = "Playle";

export type Language = "en" | "ru";
export type Currency = "PLN" | "EUR" | "USD" | "GBP" | "BYN";

const DEFAULT_LANGUAGE: Language = "en";
const DEFAULT_CURRENCY: Currency = "USD";

export const CURRENCY_COUNTRY_CODES: Record<Currency, string> = {
  PLN: "pl",
  EUR: "de",
  USD: "us",
  GBP: "gb",
  BYN: "by",
};

function getSavedLanguage(): Language {
  if (typeof localStorage === "undefined") return DEFAULT_LANGUAGE;

  const saved = localStorage.getItem("playle-language");

  return saved === "ru" || saved === "en"
    ? saved
    : DEFAULT_LANGUAGE;
}

function getSavedCurrency(): Currency {
  if (typeof localStorage === "undefined") return DEFAULT_CURRENCY;

  const saved = localStorage.getItem("playle-currency");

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

let _config: PlayleConfig | null = null;
let _wishlist: WishlistEntry[] = [];
let _wishlistLoaded = false;

export function initLanguage() {
  language.set(getSavedLanguage());
}

export function setLanguage(value: Language) {
  language.set(value);

  if (typeof localStorage !== "undefined") {
    localStorage.setItem("playle-language", value);
  }
}

export function initCurrency() {
  currency.set(getSavedCurrency());
}

export function setCurrency(value: Currency) {
  currency.set(value);

  if (typeof localStorage !== "undefined") {
    localStorage.setItem("playle-currency", value);
  }
}

export function getCurrencyCountryCode(value: Currency): string {
  return CURRENCY_COUNTRY_CODES[value];
}

export function getConfigState() {
  return _config;
}

export function setConfigState(c: PlayleConfig | null) {
  _config = c;
}

export function getWishlistState() {
  return _wishlist;
}

export function setWishlistState(w: WishlistEntry[]) {
  _wishlist = w;
  _wishlistLoaded = true;
}

export function isWishlistLoaded() {
  return _wishlistLoaded;
}

function lighten(hex: string, amount: number): string {
  const clean = hex.replace("#", "");

  const r = parseInt(clean.substring(0, 2), 16);
  const g = parseInt(clean.substring(2, 4), 16);
  const b = parseInt(clean.substring(4, 6), 16);

  const adjust = (value: number) =>
    Math.min(255, Math.round(value + (255 - value) * amount / 100))
      .toString(16)
      .padStart(2, "0");

  return `#${adjust(r)}${adjust(g)}${adjust(b)}`;
}

export function initAccent() {
  if (typeof localStorage === "undefined") return;

  const savedAccent = localStorage.getItem("playle-accent");

  if (!savedAccent || !/^#[0-9a-fA-F]{6}$/.test(savedAccent)) {
    return;
  }

  const root = document.documentElement;

  root.style.setProperty("--accent", savedAccent);
  root.style.setProperty("--accent-hover", lighten(savedAccent, 15));
  root.style.setProperty("--accent-soft", `${savedAccent}26`);
  root.style.setProperty("--accent-text", lighten(savedAccent, 25));
}