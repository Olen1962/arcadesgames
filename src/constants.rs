//! # constants.rs
//! Dimensões, paleta de cores 32-bit e parâmetros físicos do jogo Impact!

use eframe::egui;

// -----------------------------------------------------------------------------
// Resolução lógica do campo de jogo (pixel-perfect estilo retro, mas com cores 32-bit)
// -----------------------------------------------------------------------------
pub const LARGURA_JOGO: f32 = 760.0;
pub const ALTURA_JOGO: f32 = 520.0;
pub const MARGEM_ESQUERDA: f32 = 10.0;
pub const MARGEM_TOPO: f32 = 10.0;

// -----------------------------------------------------------------------------
// Raquete
// -----------------------------------------------------------------------------
pub const RAQUETE_ALTURA: f32 = 14.0;
pub const RAQUETE_LARGURA_BASE: f32 = 90.0;
pub const RAQUETE_Y: f32 = ALTURA_JOGO - 30.0;
pub const RAQUETE_VELOCIDADE: f32 = 560.0;

// -----------------------------------------------------------------------------
// Bola
// -----------------------------------------------------------------------------
pub const BOLA_RAIO: f32 = 6.0;
pub const BOLA_VELOCIDADE_BASE: f32 = 300.0;
pub const MAX_BOUNCE_ANGLE: f32 = std::f32::consts::PI * 0.45; // ~81 graus

// -----------------------------------------------------------------------------
// Tijolos
// -----------------------------------------------------------------------------
pub const TIJOLOS_COLUNAS: usize = 10;
pub const TIJOLOS_LINHAS: usize = 6;
pub const TIJOLOS_LARGURA: f32 = 66.0;
pub const TIJOLOS_ALTURA: f32 = 20.0;
pub const TIJOLOS_ESPACO: f32 = 6.0;

// -----------------------------------------------------------------------------
// Paleta de cores 32-bit (mais rica que as 15 cores do ZX Spectrum)
// -----------------------------------------------------------------------------
pub struct Cores {
    pub fundo: egui::Color32,
    pub campo_borda: egui::Color32,
    pub campo_moldura_externa: egui::Color32,
    pub campo_moldura_interna: egui::Color32,

    pub raquete_corpo: egui::Color32,
    pub raquete_borda: egui::Color32,
    pub raquete_sombra: egui::Color32,

    pub bola_nucleo: egui::Color32,
    pub bola_brilho: egui::Color32,

    pub tijolo_normal: egui::Color32,
    pub tijolo_duplo: egui::Color32,
    pub tijolo_obstaculo: egui::Color32,
    pub tijolo_especial: egui::Color32,
    pub tijolo_sombra: egui::Color32,

    pub powerup_raquete_larga: egui::Color32,
    pub powerup_raquete_pequena: egui::Color32,
    pub powerup_velocidade_lenta: egui::Color32,
    pub powerup_vida_extra: egui::Color32,
    pub powerup_multibola: egui::Color32,

    pub inimigo_corpo_espacial: egui::Color32,
    pub inimigo_alien: egui::Color32,
    pub inimigo_bomba: egui::Color32,

    pub texto_hud: egui::Color32,
    pub texto_titulo: egui::Color32,
    pub texto_mensagem: egui::Color32,
}

impl Cores {
    pub fn neon() -> Self {
        Self {
            fundo: egui::Color32::from_rgb(0x0A, 0x0A, 0x12),
            campo_borda: egui::Color32::from_rgb(0x33, 0x33, 0x3B),
            campo_moldura_externa: egui::Color32::from_rgb(0x35, 0x84, 0xE4),
            campo_moldura_interna: egui::Color32::from_rgb(0x78, 0xAE, 0xED),

            raquete_corpo: egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
            raquete_borda: egui::Color32::from_rgb(0x35, 0x84, 0xE4),
            raquete_sombra: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 80),

            bola_nucleo: egui::Color32::from_rgb(0xFF, 0xFF, 0xFF),
            bola_brilho: egui::Color32::from_rgb(0xFF, 0xE4, 0x5C),

            tijolo_normal: egui::Color32::from_rgb(0x35, 0x84, 0xE4),
            tijolo_duplo: egui::Color32::from_rgb(0xD5, 0x61, 0x99),
            tijolo_obstaculo: egui::Color32::from_rgb(0x6F, 0x83, 0x96),
            tijolo_especial: egui::Color32::from_rgb(0xC8, 0x88, 0x00),
            tijolo_sombra: egui::Color32::from_rgba_unmultiplied(0, 0, 0, 100),

            powerup_raquete_larga: egui::Color32::from_rgb(0x2E, 0xC2, 0x7E),
            powerup_raquete_pequena: egui::Color32::from_rgb(0xE0, 0x1B, 0x24),
            powerup_velocidade_lenta: egui::Color32::from_rgb(0x78, 0xAE, 0xED),
            powerup_vida_extra: egui::Color32::from_rgb(0xF6, 0x61, 0x51),
            powerup_multibola: egui::Color32::from_rgb(0xF9, 0x9F, 0xC9),

            inimigo_corpo_espacial: egui::Color32::from_rgb(0x91, 0x41, 0xAC),
            inimigo_alien: egui::Color32::from_rgb(0xE6, 0x2D, 0x42),
            inimigo_bomba: egui::Color32::from_rgb(0xC8, 0x88, 0x00),

            texto_hud: egui::Color32::WHITE,
            texto_titulo: egui::Color32::from_rgb(0xFF, 0xE4, 0x5C),
            texto_mensagem: egui::Color32::WHITE,
        }
    }
}

// -----------------------------------------------------------------------------
// Tipos de entidades
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum TipoTijolo {
    Normal,
    Duplo,
    Obstaculo,
    Especial,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TipoPowerUp {
    RaqueteLarga,   // A = Alargamento da raquete
    RaquetePequena, // R = Redução da raquete
    VelocidadeLenta, // S = Velocidade lenta (slow motion bola)
    VidaExtra,      // V = Vida extra
    Multibola,      // M = Multiball (3 bolas)
    BolaDestruidora, // D = Bola destruidora (passa através de tijolos)
    Canhao,         // C = Canhão (disparar projéteis)
}

#[derive(Clone, Copy, PartialEq)]
pub enum TipoInimigo {
    CorpoEspacial,
    Alien,
    Bomba,
}

// -----------------------------------------------------------------------------
// Comportamento de inimigos
// -----------------------------------------------------------------------------
pub const INIMIGO_RAIO: f32 = 10.0;
pub const INIMIGO_VELOCIDADE_BASE: f32 = 60.0;
pub const INIMIGO_DESCIDA_PERIODO: f32 = 2.0;
pub const INIMIGO_DESCIDA_DISTANCIA: f32 = 20.0;

// Bomba: tempo de atordoamento da raquete (segundos)
pub const BOMBA_TEMPO_ATORDOAMENTO: f32 = 2.5;

// -----------------------------------------------------------------------------
// HUD: posição acima da área de jogo
// -----------------------------------------------------------------------------
pub const HUD_Y: f32 = 8.0;

// -----------------------------------------------------------------------------
// Power-ups: duração, velocidade de queda e letras identificativas
// -----------------------------------------------------------------------------
pub const POWERUP_RAIO: f32 = 8.0;
pub const POWERUP_VELOCIDADE_QUEDA: f32 = 100.0;

// Duração dos power-ups temporários (segundos)
pub const POWERUP_DURACAO_PADRAO: f32 = 8.0;

// Letras identificativas dentro das cápsulas
pub const LETRA_MULTIBOLA: char = 'M';  // M = Multiball (3 bolas)
pub const LETRA_ALARGAMENTO: char = 'A'; // A = Alargamento da raquete
pub const LETRA_DESTRUIDORA: char = 'D'; // D = Bola destruidora (passa através)
pub const LETRA_CANHAO: char = 'C';      // C = Canhão (disparar projéteis)
pub const LETRA_VIDA_EXTRA: char = 'V';  // V = Vida extra
pub const LETRA_VELOCIDADE: char = 'S';  // S = Velocidade lenta (slow motion)

// Canhão: projéteis
pub const CANHAO_PROJETIL_RAIO: f32 = 3.0;
pub const CANHAO_PROJETIL_VELOCIDADE: f32 = 250.0;
pub const CANHAO_TEMPO_RECARGA: f32 = 0.4; // segundos entre disparos
