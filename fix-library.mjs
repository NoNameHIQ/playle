import { readFileSync, writeFileSync } from 'node:fs';

const file = process.argv[2] ?? 'src/routes/library/+page.svelte';
const original = readFileSync(file, 'utf8');
let code = original;

function edit(name, re, text) {
	if (!re.test(code)) throw new Error('Не найдено место: ' + name);
	code = code.replace(re, () => text);
}

edit('плашка', /\{#if heroPanorama && !loading && filteredCount > 0\}[\s\S]*?class="panorama-hud[\s\S]*?<\/button>\s*<\/div>\s*\{\/if\}/,
`{#if heroPanorama && !loading && filteredCount > 0}
    <div class="panorama-hud glass-surface">
      <span class="panorama-badge">LAB · PANORAMA</span>
      {#key heroPanorama.title}
        <strong class="panorama-title">{heroPanorama.title}</strong>
      {/key}
      <span class="panorama-meta">
        {heroPanorama.platform}
        {#if heroPanorama.installed}
          · {t("library.installed", $language)}
        {/if}
      </span>
      <button type="button" class="panorama-exit" onclick={exitPanorama}>
        {t("library.exitPanorama", $language) || "Exit"}
      </button>
    </div>
  {/if}`);

edit('обложка', /<img\s+src=\{game\.header_image\}\s+alt=\{game\.name\}\s+loading="lazy"\s+onerror=\{hideImage\}\s*\/>/,
`<img
          src={panoramaMode
            ? \`https://cdn.cloudflare.steamstatic.com/steam/apps/\${game.app_id}/library_600x900.jpg\`
            : game.header_image}
          alt={game.name}
          loading="lazy"
          onerror={(e) => {
            const img = e.currentTarget as HTMLImageElement;
            if (img.src !== game.header_image) img.src = game.header_image!;
            else hideImage(e);
          }}
        />`);

writeFileSync(file + '.bak', original);
writeFileSync(file, code);
console.log('Готово, копия: ' + file + '.bak');