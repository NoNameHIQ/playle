import { writable } from "svelte/store";
import {
  detectEpicGames,
  type ActiveSession,
  type GameSession
} from "./api";

export type SessionGame = ActiveSession | GameSession;

export interface SessionArt {
  banner: string;
  logo: string;
}

const RIOT_COVERS: Record<string, string> = {
  "riot-league-of-legends":
    "https://cmsassets.rgpub.io/sanity/images/dsfx7636/news/565197caf987af4e4da307df6e2b235a28714736-837x469.jpg",
  "riot-valorant":
    "https://cmsassets.rgpub.io/sanity/images/dsfx7636/news_live/d0db663bf28844dcbd744935cdd8c71083e0031c-5600x3150.jpg"
};

export const epicArt = writable<Record<string, SessionArt>>({});

let epicArtPromise: Promise<void> | null = null;

/** Loads Epic banner and logo from the same local detection as the Library. */
export function loadEpicArt(): Promise<void> {
  if (epicArtPromise) return epicArtPromise;

  epicArtPromise = detectEpicGames()
    .then((games) => {
      const next: Record<string, SessionArt> = {};

      for (const game of games) {
        next[game.id] = {
          banner: game.background || game.banner || "",
          logo: game.logo || ""
        };
      }

      epicArt.set(next);
    })
    .catch(() => {
      epicArtPromise = null;
    });

  return epicArtPromise;
}

export function getSessionCover(
  session: SessionGame,
  art: Record<string, SessionArt> = {}
): string {
  if (session.platform === "riot") {
    return RIOT_COVERS[session.gameId] ?? "";
  }

  if (session.platform === "epic") {
    return art[session.gameId]?.banner ?? "";
  }

  return `https://cdn.cloudflare.steamstatic.com/steam/apps/${session.appId}/library_hero.jpg`;
}

export function getSessionThumb(
  session: SessionGame,
  art: Record<string, SessionArt> = {}
): string {
  if (session.platform === "epic") {
    return art[session.gameId]?.banner ?? "";
  }

  if (session.platform === "riot") {
    return RIOT_COVERS[session.gameId] ?? "";
  }

  return `https://cdn.cloudflare.steamstatic.com/steam/apps/${session.appId}/header.jpg`;
}

export function getSessionLogo(
  session: SessionGame,
  art: Record<string, SessionArt> = {}
): string {
  if (session.platform === "epic") {
    return art[session.gameId]?.logo ?? "";
  }

  return "";
}
