/**
 * PLAYLE Daily — Game Pool
 *
 * Only Steam AppIDs are stored here.
 * All game information is retrieved through Steam Store API.
 *
 * IMPORTANT:
 * Do not reorder or remove existing IDs after release.
 * Append new IDs to preserve daily puzzle consistency.
 */

export const DAILY_POOL_VERSION = 1;

export const DAILY_GAMES: readonly number[] = [
  // Valve
  620,       // Portal 2
  400,       // Portal
  220,       // Half-Life 2
  70,        // Half-Life
  500,       // Left 4 Dead
  550,       // Left 4 Dead 2
  730,       // Counter-Strike 2
  440,       // Team Fortress 2
  570,       // Dota 2

  // Open world / RPG
  1091500,   // Cyberpunk 2077
  1245620,   // Elden Ring
  292030,    // The Witcher 3
  1086940,   // Baldur's Gate 3
  1174180,   // Red Dead Redemption 2
  271590,    // GTA V
  2399830,   // ARK: Survival Ascended
  377160,    // Fallout 4
  489830,    // Skyrim Special Edition
  892970,    // Valheim
  1623730,   // Palworld

  // Indie / Platformers
  105600,    // Terraria
  413150,    // Stardew Valley
  367520,    // Hollow Knight
  1145360,   // Hades
  1145350,   // Hades II
  250900,    // The Binding of Isaac: Rebirth
  588650,    // Dead Cells
  1966720,   // Lethal Company
  322330,    // Don't Starve Together
  391540,    // Undertale
  504230,    // Celeste
  250320,    // The Wolf Among Us
  1151640,   // Horizon Zero Dawn
  2379780,   // Balatro

  // Survival / Sandbox
  252490,    // Rust
  346110,    // ARK: Survival Evolved
  218620,    // PAYDAY 2
  304930,    // Unturned
  294100,    // RimWorld
  255710,    // Cities: Skylines
  427520,    // Factorio
  526870,    // Satisfactory
  281990,    // Stellaris
  236850,    // Europa Universalis IV

  // Shooters / Action
  578080,    // PUBG
  359550,    // Rainbow Six Siege
  1938090,   // Call of Duty HQ
  1085660,   // Destiny 2
  252950,    // Rocket League
  440900,    // Conan Exiles
  1172470,   // Apex Legends
  730,       // Counter-Strike 2 (duplicate intentionally excluded by runtime)

  // Horror
  391720,    // Layers of Fear
  739630,    // Phasmophobia
  1091500,   // Cyberpunk 2077 (duplicate intentionally excluded by runtime)
  381210,    // Dead by Daylight
  700330,    // SCP: Secret Laboratory
  214340,    // Little Nightmares
  860510,    // Little Nightmares II

  // Strategy / Simulation
  394360,    // Hearts of Iron IV
  289070,    // Civilization VI
  1142710,   // Total War: WARHAMMER III
  365360,    // Battle Brothers
  440650,    // Niche
  703080,    // Planet Zoo
  108600,    // Project Zomboid
  646570,    // Slay the Spire

  // Racing / Sports
  1172620,   // Sea of Thieves
  690790,    // DiRT Rally 2.0
  244210,    // Assetto Corsa
  227300,    // Euro Truck Simulator 2
  1080110,   // F1 2020
  1293830,   // Forza Horizon 4
  1551360,   // Forza Horizon 5

  // More popular games
  255710,    // Cities: Skylines (duplicate intentionally excluded by runtime)
  391540,    // Undertale (duplicate intentionally excluded by runtime)
  230410,    // Warframe
  236390,    // War Thunder
  238960,    // Path of Exile
  39210,     // FINAL FANTASY XIV Online
  292030,    // The Witcher 3 (duplicate intentionally excluded by runtime)
  440,       // Team Fortress 2 (duplicate intentionally excluded by runtime)
  252490,    // Rust (duplicate intentionally excluded by runtime)
  4000,      // Garry's Mod
  242760,    // The Forest
  1326470,   // Sons Of The Forest
  70,        // Half-Life (duplicate intentionally excluded by runtime)
  255710,    // Cities: Skylines (duplicate intentionally excluded by runtime)
  108600,    // Project Zomboid (duplicate intentionally excluded by runtime)
  400,       // Portal (duplicate intentionally excluded by runtime)
  620,       // Portal 2 (duplicate intentionally excluded by runtime)
  105600,    // Terraria (duplicate intentionally excluded by runtime)
  413150,    // Stardew Valley (duplicate intentionally excluded by runtime)
  367520,    // Hollow Knight (duplicate intentionally excluded by runtime)
  1145360,   // Hades (duplicate intentionally excluded by runtime)
  294100,    // RimWorld (duplicate intentionally excluded by runtime)
  427520,    // Factorio (duplicate intentionally excluded by runtime)
  730,       // Counter-Strike 2 (duplicate intentionally excluded by runtime)
];

export function getDailyPool(): number[] {
  return [...new Set(DAILY_GAMES)];
}
