use crate::models::ExternalGame;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const RIOT_METADATA_DIR: &str = "Riot Games/Metadata";
const RIOT_CLIENT_PATH: &str =
    r"C:\Riot Games\Riot Client\RiotClientServices.exe";

struct RiotProduct {
    id: &'static str,
    metadata_id: &'static str,
    name: &'static str,
    executable_candidates: &'static [&'static str],
    launch_product: &'static str,
    launch_patchline: &'static str,

    banner: Option<&'static str>,
    logo: Option<&'static str>,
    background: Option<&'static str>,
}

// Supported Riot products.
// Add new products here when their installation layout is confirmed.
const RIOT_PRODUCTS: &[RiotProduct] = &[
    RiotProduct {
        id: "riot-league-of-legends",
        metadata_id: "league_of_legends",
        name: "League of Legends",
        executable_candidates: &[
            "Game/League of Legends.exe",
        ],
        launch_product: "league_of_legends",
        launch_patchline: "live",

        banner: Some(
            "https://cmsassets.rgpub.io/sanity/images/dsfx7636/news/565197caf987af4e4da307df6e2b235a28714736-837x469.jpg"
        ),
        logo:Some( "https://www.riotgames.com/darkroom/original/9a50f5b3bdcfb815580ef103ec9b6ee2:d49b78b12cf185e10127cdf81b144a00/lol-logo-rendered-hi-res.png"),
        background: Some("https://ddragon.leagueoflegends.com/cdn/img/champion/splash/Ahri_0.jpg"),
    },
    RiotProduct {
        id: "riot-valorant",
        metadata_id: "valorant",
        name: "VALORANT",
        executable_candidates: &[
            "live/VALORANT.exe",
            "VALORANT.exe",
        ],
        launch_product: "valorant",
        launch_patchline: "live",

        banner: Some( "https://cmsassets.rgpub.io/sanity/images/dsfx7636/news_live/d0db663bf28844dcbd744935cdd8c71083e0031c-5600x3150.jpg"),
        logo: Some("https://upload.wikimedia.org/wikipedia/commons/4/44/Valorant_logo.svg"),
        background: Some( "https://cmsassets.rgpub.io/sanity/images/dsfx7636/news_live/d0db663bf28844dcbd744935cdd8c71083e0031c-5600x3150.jpg"),
    },
];

fn metadata_root() -> PathBuf {
    let program_data = env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));

    program_data.join(RIOT_METADATA_DIR)
}

fn read_yaml_value(path: &Path, key: &str) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;

    for line in content.lines() {
        let line = line.trim();

        let Some((found_key, value)) = line.split_once(':') else {
            continue;
        };

        if found_key.trim() != key {
            continue;
        }

        let value = value.trim();

        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| {
                value
                    .strip_prefix('\'')
                    .and_then(|v| v.strip_suffix('\''))
            })
            .unwrap_or(value);

        if !value.is_empty() {
            return Some(value.to_string());
        }
    }

    None
}

fn find_executable(
    install_path: &Path,
    candidates: &[&str],
) -> Option<PathBuf> {
    candidates
        .iter()
        .map(|candidate| install_path.join(candidate))
        .find(|path| path.is_file())
}

fn detect_product(
    metadata_dir: &Path,
    product: &RiotProduct,
) -> Option<ExternalGame> {
    let metadata_name = metadata_dir.file_name()?.to_str()?;

    let expected_metadata_name =
    format!("{}.live", product.metadata_id);

    if metadata_name != expected_metadata_name {
        return None;
    }

    let settings_path = metadata_dir.join(format!(
        "{}.product_settings.yaml",
        metadata_name
    ));

    let install_path = read_yaml_value(
        &settings_path,
        "product_install_full_path",
    )?;

    let install_path = PathBuf::from(install_path);

    if !install_path.is_dir() {
        return None;
    }

    let executable_path = find_executable(
        &install_path,
        product.executable_candidates,
    )?;

    Some(ExternalGame {
        id: product.id.to_string(),
        name: product.name.to_string(),
        platform: "riot".to_string(),
        install_path: install_path.to_string_lossy().to_string(),
        executable_path: executable_path.to_string_lossy().to_string(),
        installed: true,

        banner: product.banner.map(str::to_string),
        logo: product.logo.map(str::to_string),
        background: product.background.map(str::to_string),
    })
}

pub fn detect_riot_games() -> Vec<ExternalGame> {
    let root = metadata_root();

    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };

    let mut games = Vec::new();

    for entry in entries.flatten() {
        let metadata_dir = entry.path();

        if !metadata_dir.is_dir() {
            continue;
        }

        for product in RIOT_PRODUCTS {
            if let Some(game) = detect_product(&metadata_dir, product) {
                // Avoid duplicate entries for products sharing an ID.
                if !games.iter().any(|existing: &ExternalGame| {
                    existing.id == game.id
                }) {
                    games.push(game);
                }
            }
        }
    }

    games
}

pub fn launch_riot_game(game_id: &str) -> Result<(), String> {
    let product = RIOT_PRODUCTS
        .iter()
        .find(|product| product.id == game_id)
        .ok_or_else(|| format!("Unknown Riot game: {game_id}"))?;

    let client = Path::new(RIOT_CLIENT_PATH);

    if !client.is_file() {
        return Err("Riot Client not found".to_string());
    }

    Command::new(client)
        .args([
            &format!(
                "--launch-product={}",
                product.launch_product
            ),
            &format!(
                "--launch-patchline={}",
                product.launch_patchline
            ),
            "--allow-direct-launch"
        ])
        .spawn()
        .map(|_| ())
        .map_err(|error| {
            format!("Failed to launch {}: {error}", product.name)
        })
}
