import { invoke } from "@tauri-apps/api/core";

export type UggPlayerLinkInput = {
  riotUserName?: string | null;
  riotTagLine?: string | null;
  region?: string | null;
  platformId?: string | null;
};

const UGG_REGION_MAP: Record<string, string> = {
  BR: "br1",
  BR1: "br1",
  EUNE: "eun1",
  EUN1: "eun1",
  EUW: "euw1",
  EUW1: "euw1",
  JP: "jp1",
  JP1: "jp1",
  KR: "kr",
  LA1: "la1",
  LA2: "la2",
  NA: "na1",
  NA1: "na1",
  OC: "oc1",
  OC1: "oc1",
  RU: "ru",
  RU1: "ru",
  TR: "tr1",
  TR1: "tr1"
};

let pendingOpenPromise: Promise<void> | null = null;

export function normalizeUggRegion(rawRegion?: string | null): string {
  const cleaned = rawRegion?.trim().toUpperCase() ?? "";
  if (!cleaned) return "euw1";
  return UGG_REGION_MAP[cleaned] ?? cleaned.toLowerCase();
}

export function buildUggPlayerUrl(
  player: UggPlayerLinkInput,
  fallbackRegion?: string | null
): string | null {
  const name = player.riotUserName?.trim();
  const tag = player.riotTagLine?.trim();
  if (!name || !tag) return null;

  const region = normalizeUggRegion(
    player.region ?? player.platformId ?? fallbackRegion
  );
  const slug = `${encodeURIComponent(name)}-${encodeURIComponent(tag)}`;

  return `https://u.gg/lol/profile/${region}/${slug}/overview`;
}

export async function openUggPlayerProfile(
  player: UggPlayerLinkInput,
  fallbackRegion?: string | null
): Promise<void> {
  const url = buildUggPlayerUrl(player, fallbackRegion);
  if (!url) return;

  if (pendingOpenPromise) {
    return pendingOpenPromise;
  }

  pendingOpenPromise = (async () => {
    const parsed = new URL(url);
    if (parsed.protocol !== "https:" && parsed.protocol !== "http:") {
      throw new Error("Only HTTP/HTTPS URLs are allowed");
    }

    try {
      const opener = await import("@tauri-apps/plugin-opener");
      await opener.openUrl(parsed.toString());
      return;
    } catch {
      // Fallback if plugin-opener is unavailable or running outside Tauri
    }

    try {
      await invoke("open_external_url", { url: parsed.toString() });
      return;
    } catch {
      // Final fallback for browser/dev environment
    }

    window.open(parsed.toString(), "_blank", "noopener,noreferrer");
  })().finally(() => {
    pendingOpenPromise = null;
  });

  return pendingOpenPromise;
}