export type DdragonSpellInfo = {
  id: number;
  name: string;
  icon: string;
};

export type DdragonRuneStyleInfo = {
  id: number;
  name: string;
  icon: string;
};

export type DdragonBundle = {
  version: string;
  items: Record<number, string>;
  spells: Record<number, DdragonSpellInfo>;
  styles: Record<number, DdragonRuneStyleInfo>;
};

const bundleCache = new Map<string, Promise<DdragonBundle>>();
let latestVersionPromise: Promise<string> | null = null;

async function resolveLatestVersion(): Promise<string> {
  if (!latestVersionPromise) {
    latestVersionPromise = fetch("https://ddragon.leagueoflegends.com/api/versions.json")
      .then((r) => (r.ok ? r.json() : []))
      .then((list: string[]) => (Array.isArray(list) && list[0] ? list[0] : "15.1.1"))
      .catch(() => "15.1.1");
  }
  return latestVersionPromise;
}

function normalizeVersion(raw?: string | null): string | null {
  const v = raw?.trim();
  if (!v) return null;
  if (/^\d+\.\d+\.\d+$/.test(v)) return v;
  if (/^\d+\.\d+$/.test(v)) return `${v}.1`;
  return null;
}

export function loadDdragonBundle(matchVersion?: string | null): Promise<DdragonBundle> {
  const key = matchVersion?.trim() || "latest";
  const cached = bundleCache.get(key);
  if (cached) return cached;

  const promise = (async (): Promise<DdragonBundle> => {
    const latest = await resolveLatestVersion();
    const candidates = Array.from(
      new Set([normalizeVersion(matchVersion), latest].filter(Boolean) as string[])
    );

    let version = latest;
    let itemJson: { data?: Record<string, { name?: string }> } | null = null;
    let spellJson: { data?: Record<string, { key?: string; name?: string }> } | null = null;

    for (const candidate of candidates) {
      const [itemsRes, spellsRes] = await Promise.all([
        fetch(`https://ddragon.leagueoflegends.com/cdn/${candidate}/data/en_US/item.json`).catch(() => null),
        fetch(`https://ddragon.leagueoflegends.com/cdn/${candidate}/data/en_US/summoner.json`).catch(() => null)
      ]);

      if (itemsRes?.ok && spellsRes?.ok) {
        version = candidate;
        itemJson = await itemsRes.json();
        spellJson = await spellsRes.json();
        break;
      }
    }

    const runesRes = await fetch(
      `https://ddragon.leagueoflegends.com/cdn/${version}/data/en_US/runesReforged.json`
    ).catch(() => null);
    const runesJson: Array<{ id: number; name: string; icon: string }> = runesRes?.ok
      ? await runesRes.json()
      : [];

    const items: Record<number, string> = {};
    for (const [id, entry] of Object.entries(itemJson?.data ?? {})) {
      if (entry?.name) items[Number(id)] = entry.name;
    }

    const spells: Record<number, DdragonSpellInfo> = {};
    for (const entry of Object.values(spellJson?.data ?? {})) {
      const numericId = Number(entry?.key);
      if (!Number.isNaN(numericId) && entry?.name) {
        // В summoner.json ключ файла лежит в поле id (например "SummonerFlash")
        const fileKey = (entry as { id?: string }).id;
        spells[numericId] = {
          id: numericId,
          name: entry.name,
          icon: fileKey
            ? `https://ddragon.leagueoflegends.com/cdn/${version}/img/spell/${fileKey}.png`
            : ""
        };
      }
    }

    const styles: Record<number, DdragonRuneStyleInfo> = {};
    for (const path of runesJson) {
      styles[path.id] = {
        id: path.id,
        name: path.name,
        icon: path.icon
          ? `https://ddragon.leagueoflegends.com/cdn/img/${path.icon}`
          : ""
      };
    }

    return { version, items, spells, styles };
  })();

  bundleCache.set(key, promise);
  return promise;
}