use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RegraPasta {
    pub id: String,
    pub nome: String,
    pub destino_chave: String, // "downloads", "documents", "pictures", "audio", "videos"
    pub subpasta: Option<String>,
    pub extensoes: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct RegrasOrganizador {
    pub versao: u32,
    pub regras: Vec<RegraPasta>,
}

impl Default for RegrasOrganizador {
    fn default() -> Self {
        Self::obter_padrao()
    }
}

pub const VERSAO_REGRAS_ATUAL: u32 = 2;

impl RegrasOrganizador {
    /// Gera a lista oficial padrão de regras de organização do MiiSideKick
    pub fn obter_padrao() -> Self {
        Self {
            versao: VERSAO_REGRAS_ATUAL,
            regras: vec![
                RegraPasta {
                    id: "instaladores".to_string(),
                    nome: "Instaladores & Programas".to_string(),
                    destino_chave: "downloads".to_string(),
                    subpasta: Some("Instaladores".to_string()),
                    extensoes: vec![
                        "exe".to_string(), "msi".to_string(), "bat".to_string(),
                        "cmd".to_string(), "com".to_string(), "apk".to_string(),
                        "appx".to_string(), "appxbundle".to_string(),
                        "deb".to_string(), "rpm".to_string(),
                    ],
                },
                RegraPasta {
                    id: "compactados".to_string(),
                    nome: "Arquivos Compactados & Imagens de Disco".to_string(),
                    destino_chave: "downloads".to_string(),
                    subpasta: Some("Compactados".to_string()),
                    extensoes: vec![
                        "zip".to_string(), "rar".to_string(), "7z".to_string(),
                        "tar".to_string(), "gz".to_string(), "bz2".to_string(),
                        "xz".to_string(), "bin".to_string(), "dmg".to_string(),
                        "vhd".to_string(), "vmdk".to_string(),
                    ],
                },
                RegraPasta {
                    id: "isos".to_string(),
                    nome: "Imagens ISO".to_string(),
                    destino_chave: "downloads".to_string(),
                    subpasta: Some("ISOs".to_string()),
                    extensoes: vec!["iso".to_string()],
                },
                RegraPasta {
                    id: "fontes".to_string(),
                    nome: "Tipografia & Fontes".to_string(),
                    destino_chave: "downloads".to_string(),
                    subpasta: Some("Fontes".to_string()),
                    extensoes: vec![
                        "ttf".to_string(), "otf".to_string(), "woff".to_string(),
                        "woff2".to_string(), "eot".to_string(), "fon".to_string(),
                    ],
                },
                RegraPasta {
                    id: "livros_hqs".to_string(),
                    nome: "Livros, Mangás & HQs".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Livros e HQs".to_string()),
                    extensoes: vec![
                        "epub".to_string(), "mobi".to_string(), "azw".to_string(),
                        "azw3".to_string(), "cbr".to_string(), "cbz".to_string(),
                        "fb2".to_string(),
                    ],
                },
                RegraPasta {
                    id: "codigo".to_string(),
                    nome: "Projetos & Código-Fonte".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Codigo".to_string()),
                    extensoes: vec![
                        "rs".to_string(), "py".to_string(), "js".to_string(),
                        "ts".to_string(), "html".to_string(), "css".to_string(),
                        "c".to_string(), "cpp".to_string(), "h".to_string(),
                        "hpp".to_string(), "java".to_string(), "cs".to_string(),
                        "go".to_string(), "php".to_string(), "rb".to_string(),
                        "sql".to_string(), "sh".to_string(), "json".to_string(),
                        "xml".to_string(), "yaml".to_string(), "yml".to_string(),
                        "toml".to_string(), "md".to_string(),
                    ],
                },
                // Emulação - Saves e Cheats
                RegraPasta {
                    id: "emulacao_saves".to_string(),
                    nome: "Emulação - Saves e Cheats".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/Saves e Cheats".to_string()),
                    extensoes: vec![
                        "cbs".to_string(), "max".to_string(), "psu".to_string(),
                        "xps".to_string(), "pnach".to_string(), "srm".to_string(),
                        "mcd".to_string(), "ps2".to_string(), "sav".to_string(),
                        "dsv".to_string(), "cht".to_string(), "state".to_string(),
                    ],
                },
                // Emulação - Nintendo
                RegraPasta {
                    id: "emulacao_nes".to_string(),
                    nome: "Emulação - NES".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/NES".to_string()),
                    extensoes: vec![
                        "nes".to_string(), "fds".to_string(), "unf".to_string(),
                        "unif".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_snes".to_string(),
                    nome: "Emulação - SNES".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/SNES".to_string()),
                    extensoes: vec![
                        "smc".to_string(), "sfc".to_string(), "fig".to_string(),
                        "swc".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_n64".to_string(),
                    nome: "Emulação - N64".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/N64".to_string()),
                    extensoes: vec![
                        "z64".to_string(), "n64".to_string(), "v64".to_string(),
                        "ndd".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_gamecube".to_string(),
                    nome: "Emulação - GameCube".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/GameCube".to_string()),
                    extensoes: vec!["gcm".to_string(), "gcz".to_string()],
                },
                RegraPasta {
                    id: "emulacao_wii".to_string(),
                    nome: "Emulação - Wii".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Wii".to_string()),
                    extensoes: vec![
                        "wbfs".to_string(), "rvz".to_string(), "wia".to_string(),
                        "wad".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_wiiu".to_string(),
                    nome: "Emulação - Wii U".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/WiiU".to_string()),
                    extensoes: vec![
                        "wud".to_string(), "wux".to_string(), "wua".to_string(),
                        "rpx".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_switch".to_string(),
                    nome: "Emulação - Switch".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Switch".to_string()),
                    extensoes: vec![
                        "nsp".to_string(), "xci".to_string(), "nsz".to_string(),
                        "xcz".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_gb".to_string(),
                    nome: "Emulação - Game Boy".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/GB".to_string()),
                    extensoes: vec!["gb".to_string(), "sgb".to_string()],
                },
                RegraPasta {
                    id: "emulacao_gbc".to_string(),
                    nome: "Emulação - Game Boy Color".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/GBC".to_string()),
                    extensoes: vec!["gbc".to_string()],
                },
                RegraPasta {
                    id: "emulacao_gba".to_string(),
                    nome: "Emulação - Game Boy Advance".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/GBA".to_string()),
                    extensoes: vec!["gba".to_string()],
                },
                RegraPasta {
                    id: "emulacao_nds".to_string(),
                    nome: "Emulação - Nintendo DS".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/NDS".to_string()),
                    extensoes: vec!["nds".to_string()],
                },
                RegraPasta {
                    id: "emulacao_3ds".to_string(),
                    nome: "Emulação - Nintendo 3DS".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/3DS".to_string()),
                    extensoes: vec![
                        "3ds".to_string(), "3dsx".to_string(), "cia".to_string(),
                        "cci".to_string(), "cxi".to_string(),
                    ],
                },
                RegraPasta {
                    id: "emulacao_virtualboy".to_string(),
                    nome: "Emulação - Virtual Boy".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/VirtualBoy".to_string()),
                    extensoes: vec!["vb".to_string(), "vboy".to_string()],
                },
                RegraPasta {
                    id: "emulacao_pokemonmini".to_string(),
                    nome: "Emulação - Pokémon Mini".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/PokemonMini".to_string()),
                    extensoes: vec!["min".to_string()],
                },
                // Emulação - Sony
                RegraPasta {
                    id: "emulacao_ps1".to_string(),
                    nome: "Emulação - PS1".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/PS1".to_string()),
                    extensoes: vec!["cue".to_string(), "pbp".to_string(), "ecm".to_string()],
                },
                RegraPasta {
                    id: "emulacao_ps2".to_string(),
                    nome: "Emulação - PS2".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/PS2".to_string()),
                    extensoes: vec!["img".to_string(), "chd".to_string()],
                },
                RegraPasta {
                    id: "emulacao_psp".to_string(),
                    nome: "Emulação - PSP".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/PSP".to_string()),
                    extensoes: vec!["cso".to_string()],
                },
                RegraPasta {
                    id: "emulacao_psvita".to_string(),
                    nome: "Emulação - PS Vita".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/PSVita".to_string()),
                    extensoes: vec!["vpk".to_string()],
                },
                // Emulação - Sega (NOTA: não incluir "md" em MegaDrive pois pertence a Documentos/Codigo)
                RegraPasta {
                    id: "emulacao_mastersystem".to_string(),
                    nome: "Emulação - Master System".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/MasterSystem".to_string()),
                    extensoes: vec!["sms".to_string()],
                },
                RegraPasta {
                    id: "emulacao_gamegear".to_string(),
                    nome: "Emulação - Game Gear".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/GameGear".to_string()),
                    extensoes: vec!["gg".to_string()],
                },
                RegraPasta {
                    id: "emulacao_megadrive".to_string(),
                    nome: "Emulação - Mega Drive".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/MegaDrive".to_string()),
                    extensoes: vec!["gen".to_string(), "smd".to_string(), "68k".to_string()],
                },
                RegraPasta {
                    id: "emulacao_sega32x".to_string(),
                    nome: "Emulação - Sega 32X".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Sega32X".to_string()),
                    extensoes: vec!["32x".to_string()],
                },
                RegraPasta {
                    id: "emulacao_dreamcast".to_string(),
                    nome: "Emulação - Dreamcast".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Dreamcast".to_string()),
                    extensoes: vec!["gdi".to_string(), "cdi".to_string()],
                },
                // Emulação - Outros consoles
                RegraPasta {
                    id: "emulacao_atari2600".to_string(),
                    nome: "Emulação - Atari 2600".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Atari2600".to_string()),
                    extensoes: vec!["a26".to_string()],
                },
                RegraPasta {
                    id: "emulacao_atari5200".to_string(),
                    nome: "Emulação - Atari 5200".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Atari5200".to_string()),
                    extensoes: vec!["a52".to_string()],
                },
                RegraPasta {
                    id: "emulacao_atari7800".to_string(),
                    nome: "Emulação - Atari 7800".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/Atari7800".to_string()),
                    extensoes: vec!["a78".to_string()],
                },
                RegraPasta {
                    id: "emulacao_atarilynx".to_string(),
                    nome: "Emulação - Atari Lynx".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/AtariLynx".to_string()),
                    extensoes: vec!["lnx".to_string()],
                },
                RegraPasta {
                    id: "emulacao_atarijaguar".to_string(),
                    nome: "Emulação - Atari Jaguar".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/AtariJaguar".to_string()),
                    extensoes: vec!["j64".to_string(), "jag".to_string()],
                },
                RegraPasta {
                    id: "emulacao_pcengine".to_string(),
                    nome: "Emulação - PC Engine".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/PCEngine".to_string()),
                    extensoes: vec!["pce".to_string()],
                },
                RegraPasta {
                    id: "emulacao_neogeopocket".to_string(),
                    nome: "Emulação - Neo Geo Pocket".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/NeoGeoPocket".to_string()),
                    extensoes: vec!["ngp".to_string(), "ngc".to_string(), "ngpc".to_string()],
                },
                RegraPasta {
                    id: "emulacao_wonderswan".to_string(),
                    nome: "Emulação - WonderSwan".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: Some("Emulacao/ROMs/WonderSwan".to_string()),
                    extensoes: vec!["ws".to_string(), "wsc".to_string()],
                },
                RegraPasta {
                    id: "documentos".to_string(),
                    nome: "Documentos, Textos & Planilhas".to_string(),
                    destino_chave: "documents".to_string(),
                    subpasta: None,
                    extensoes: vec![
                        "pdf".to_string(), "doc".to_string(), "docx".to_string(),
                        "odt".to_string(), "rtf".to_string(), "txt".to_string(),
                        "xlsx".to_string(), "xls".to_string(), "ods".to_string(),
                        "csv".to_string(), "tsv".to_string(), "pptx".to_string(),
                        "ppt".to_string(), "odp".to_string(), "key".to_string(),
                        "ofx".to_string(),
                    ],
                },
                RegraPasta {
                    id: "design_3d".to_string(),
                    nome: "Design Gráfico & Modelos 3D".to_string(),
                    destino_chave: "pictures".to_string(),
                    subpasta: Some("Design e 3D".to_string()),
                    extensoes: vec![
                        "psd".to_string(), "ai".to_string(), "xcf".to_string(),
                        "blend".to_string(), "obj".to_string(), "stl".to_string(),
                        "fbx".to_string(),
                    ],
                },
                RegraPasta {
                    id: "imagens".to_string(),
                    nome: "Imagens & Fotos".to_string(),
                    destino_chave: "pictures".to_string(),
                    subpasta: None,
                    extensoes: vec![
                        "jpg".to_string(), "jpeg".to_string(), "png".to_string(),
                        "gif".to_string(), "bmp".to_string(), "tiff".to_string(),
                        "webp".to_string(), "svg".to_string(), "ico".to_string(),
                        "avif".to_string(),
                    ],
                },
                RegraPasta {
                    id: "musicas".to_string(),
                    nome: "Músicas & Áudios".to_string(),
                    destino_chave: "audio".to_string(),
                    subpasta: None,
                    extensoes: vec![
                        "mp3".to_string(), "wav".to_string(), "flac".to_string(),
                        "aac".to_string(), "ogg".to_string(), "m4a".to_string(),
                        "wma".to_string(), "opus".to_string(), "mid".to_string(),
                    ],
                },
                RegraPasta {
                    id: "videos".to_string(),
                    nome: "Vídeos & Filmes".to_string(),
                    destino_chave: "videos".to_string(),
                    subpasta: None,
                    extensoes: vec![
                        "mp4".to_string(), "mkv".to_string(), "avi".to_string(),
                        "mov".to_string(), "wmv".to_string(), "flv".to_string(),
                        "webm".to_string(), "m4v".to_string(),
                    ],
                },
            ],
        }
    }
}

/// Obtém o caminho do arquivo de regras em %APPDATA%\MiiSideKick\organizador_regras.json
pub fn obter_caminho_regras() -> PathBuf {
    let dir_base = dirs::config_dir()
        .or_else(dirs::data_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let app_dir = dir_base.join("MiiSideKick");
    if !app_dir.exists() {
        let _ = fs::create_dir_all(&app_dir);
    }
    app_dir.join("organizador_regras.json")
}

fn carregar_regras_de_caminho(caminho: &Path) -> RegrasOrganizador {
    if caminho.exists() {
        if let Ok(conteudo) = fs::read_to_string(caminho) {
            if let Ok(regras) = serde_json::from_str::<RegrasOrganizador>(&conteudo) {
                if regras.versao < VERSAO_REGRAS_ATUAL {
                    let migradas = RegrasOrganizador::obter_padrao();
                    let _ = salvar_regras_em_caminho(&migradas, caminho);
                    eprintln!(
                        "[Organizador]: Migrando organizador_regras.json da versão {} para {}.",
                        regras.versao, VERSAO_REGRAS_ATUAL
                    );
                    return migradas;
                }
                return regras;
            }
            eprintln!("[Organizador]: organizador_regras.json corrompido. Restaurando fallback.");
        }
    }

    // Se o arquivo não existir ou o parse falhar, gera os padrões e salva atomicamente
    let padrao = RegrasOrganizador::obter_padrao();
    let _ = salvar_regras_em_caminho(&padrao, caminho);
    padrao
}

fn salvar_regras_em_caminho(regras: &RegrasOrganizador, caminho: &Path) -> Result<(), String> {
    let caminho_tmp = caminho.with_extension("tmp");

    let json_bytes = serde_json::to_string_pretty(regras).map_err(|e| e.to_string())?;

    fs::write(&caminho_tmp, json_bytes).map_err(|e| e.to_string())?;
    fs::rename(&caminho_tmp, caminho).map_err(|e| e.to_string())?;

    Ok(())
}

/// Carrega as regras de organização com fallback resiliente e migração automática para a versão atual
pub fn carregar_regras() -> RegrasOrganizador {
    let caminho = obter_caminho_regras();
    carregar_regras_de_caminho(&caminho)
}

/// Gravação atômica do arquivo de regras usando arquivo temporário (.tmp) e rename
pub fn salvar_regras_atomico(regras: &RegrasOrganizador) -> Result<(), String> {
    let caminho = obter_caminho_regras();
    salvar_regras_em_caminho(regras, &caminho)
}

/// Determina o diretório de destino de um arquivo com base em sua extensão e regras ativas
pub fn encontrar_destino_para_arquivo(
    arquivo: &Path,
    regras: &RegrasOrganizador,
) -> Option<PathBuf> {
    let ext = arquivo
        .extension()
        .and_then(|e| e.to_str())?
        .to_lowercase();

    for regra in &regras.regras {
        let contem_ext = regra
            .extensoes
            .iter()
            .any(|e| e.trim_start_matches('.').eq_ignore_ascii_case(&ext));

        if contem_ext {
            let base = match regra.destino_chave.as_str() {
                "downloads" => dirs::download_dir()
                    .or_else(|| dirs::home_dir().map(|h| h.join("Downloads"))),
                "documents" => dirs::document_dir()
                    .or_else(|| dirs::home_dir().map(|h| h.join("Documents"))),
                "pictures" => dirs::picture_dir()
                    .or_else(|| dirs::home_dir().map(|h| h.join("Pictures"))),
                "audio" => {
                    dirs::audio_dir().or_else(|| dirs::home_dir().map(|h| h.join("Music")))
                }
                "videos" => {
                    dirs::video_dir().or_else(|| dirs::home_dir().map(|h| h.join("Videos")))
                }
                _ => None,
            }?;

            return if let Some(ref sub) = regra.subpasta {
                Some(base.join(sub))
            } else {
                Some(base)
            };
        }
    }

    None
}

// ----------------------------------------------------------------------------
// COMANDOS TAURI (IPC)
// ----------------------------------------------------------------------------

#[tauri::command]
pub fn obter_regras_organizador() -> Result<RegrasOrganizador, String> {
    Ok(carregar_regras())
}

#[tauri::command]
pub fn salvar_regras_organizador(regras: RegrasOrganizador) -> Result<bool, String> {
    salvar_regras_atomico(&regras)?;
    Ok(true)
}

#[tauri::command]
pub fn restaurar_regras_padrao() -> Result<RegrasOrganizador, String> {
    let padrao = RegrasOrganizador::obter_padrao();
    salvar_regras_atomico(&padrao)?;
    Ok(padrao)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classificacao_extensoes_padrao() {
        let regras = RegrasOrganizador::obter_padrao();
        assert_eq!(regras.versao, 2);

        let instalador = Path::new("setup_teste.exe");
        let destino_instalador = encontrar_destino_para_arquivo(instalador, &regras)
            .expect("Deveria encontrar destino para instalador");
        assert!(destino_instalador.to_string_lossy().contains("Instaladores"));

        let iso = Path::new("ubuntu.iso");
        let destino_iso = encontrar_destino_para_arquivo(iso, &regras)
            .expect("Deveria encontrar destino para iso");
        assert!(destino_iso.ends_with("ISOs"));

        let wii_rvz = Path::new("mario_kart.rvz");
        let destino_rvz = encontrar_destino_para_arquivo(wii_rvz, &regras)
            .expect("Deveria encontrar destino para rvz");
        assert!(destino_rvz.ends_with(Path::new("Emulacao/ROMs/Wii")));

        let wii_wbfs = Path::new("zelda.wbfs");
        let destino_wbfs = encontrar_destino_para_arquivo(wii_wbfs, &regras)
            .expect("Deveria encontrar destino para wbfs");
        assert!(destino_wbfs.ends_with(Path::new("Emulacao/ROMs/Wii")));

        let markdown = Path::new("README.md");
        let destino_md = encontrar_destino_para_arquivo(markdown, &regras)
            .expect("Deveria encontrar destino para md");
        assert!(destino_md.ends_with("Codigo"));

        let gb = Path::new("tetris.gb");
        let destino_gb = encontrar_destino_para_arquivo(gb, &regras)
            .expect("Deveria encontrar destino para gb");
        assert!(destino_gb.ends_with(Path::new("Emulacao/ROMs/GB")));

        let gbc = Path::new("pokemon_crystal.gbc");
        let destino_gbc = encontrar_destino_para_arquivo(gbc, &regras)
            .expect("Deveria encontrar destino para gbc");
        assert!(destino_gbc.ends_with(Path::new("Emulacao/ROMs/GBC")));

        let ps2_img = Path::new("jogo.img");
        let destino_img = encontrar_destino_para_arquivo(ps2_img, &regras)
            .expect("Deveria encontrar destino para img");
        assert!(destino_img.ends_with(Path::new("Emulacao/ROMs/PS2")));

        let ps1_cue = Path::new("jogo.cue");
        let destino_cue = encontrar_destino_para_arquivo(ps1_cue, &regras)
            .expect("Deveria encontrar destino para cue");
        assert!(destino_cue.ends_with(Path::new("Emulacao/ROMs/PS1")));

        let save = Path::new("jogo.sav");
        let destino_save = encontrar_destino_para_arquivo(save, &regras)
            .expect("Deveria encontrar destino para sav");
        assert!(destino_save.ends_with(Path::new("Emulacao/Saves e Cheats")));

        let foto = Path::new("ferias.png");
        let destino_foto = encontrar_destino_para_arquivo(foto, &regras)
            .expect("Deveria encontrar destino para foto");
        assert!(!destino_foto.to_string_lossy().is_empty());

        let desconhecido = Path::new("arquivo.desconhecido123");
        assert!(encontrar_destino_para_arquivo(desconhecido, &regras).is_none());

        // Garante que nenhuma regra de emulação contenha "md" nem "iso"
        for regra in &regras.regras {
            if regra.id.starts_with("emulacao_") {
                assert!(
                    !regra.extensoes.iter().any(|e| e.eq_ignore_ascii_case("md")),
                    "Regra {} não deve conter 'md'",
                    regra.id
                );
                assert!(
                    !regra.extensoes.iter().any(|e| e.eq_ignore_ascii_case("iso")),
                    "Regra {} não deve conter 'iso'",
                    regra.id
                );
            }
        }
        // Garante que "compactados" não contém "iso", "img" ou "cue"
        let compactados = regras
            .regras
            .iter()
            .find(|r| r.id == "compactados")
            .expect("Regra compactados deve existir");
        assert!(!compactados.extensoes.iter().any(|e| e.eq_ignore_ascii_case("iso")));
        assert!(!compactados.extensoes.iter().any(|e| e.eq_ignore_ascii_case("img")));
        assert!(!compactados.extensoes.iter().any(|e| e.eq_ignore_ascii_case("cue")));
    }

    #[test]
    fn test_migracao_regras_v1_para_v2() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_dir = std::env::temp_dir().join(format!("miisidekick_regras_mig_{}", unique));
        fs::create_dir_all(&tmp_dir).unwrap();
        let caminho = tmp_dir.join("organizador_regras.json");

        let json_v1 = r#"{
  "versao": 1,
  "regras": [
    {
      "id": "emulacao",
      "nome": "Emulação & Jogos Retrô",
      "destino_chave": "documents",
      "subpasta": "Emulacao/ROMs",
      "extensoes": ["nds", "gba"]
    }
  ]
}"#;
        fs::write(&caminho, json_v1).unwrap();

        let migradas = carregar_regras_de_caminho(&caminho);
        assert_eq!(migradas.versao, 2);
        assert!(migradas.regras.iter().any(|r| r.id == "isos"));
        assert!(migradas.regras.iter().any(|r| r.id == "emulacao_wii"));
        assert!(migradas.regras.iter().any(|r| r.id == "emulacao_saves"));
        assert!(!migradas.regras.iter().any(|r| r.id == "emulacao"));

        // Confirma que o arquivo em disco foi persistido na versão 2
        let conteudo_salvo = fs::read_to_string(&caminho).unwrap();
        let relida: RegrasOrganizador = serde_json::from_str(&conteudo_salvo).unwrap();
        assert_eq!(relida.versao, 2);
        assert_eq!(relida, migradas);

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_salvar_e_carregar_atomico() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_dir = std::env::temp_dir().join(format!("miisidekick_regras_atom_{}", unique));
        fs::create_dir_all(&tmp_dir).unwrap();
        let caminho = tmp_dir.join("organizador_regras.json");

        let mut regras = RegrasOrganizador::obter_padrao();
        regras.regras[0].extensoes.push("teste_ext".to_string());

        assert!(salvar_regras_em_caminho(&regras, &caminho).is_ok());
        let carregadas = carregar_regras_de_caminho(&caminho);
        assert_eq!(carregadas.versao, 2);
        assert!(carregadas.regras[0]
            .extensoes
            .contains(&"teste_ext".to_string()));

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
